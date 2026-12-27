package shared

import (
	"bytes"
	"context"
	"crypto/sha256"
	"database/sql"
	"encoding/base64"
	"encoding/binary"
	"encoding/hex"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"sync"
	"time"

	"github.com/redis/go-redis/v9"
)

const cacheTable = `CREATE TABLE IF NOT EXISTS lds_cache_entries (
	cache_key VARCHAR(64) PRIMARY KEY,
	cache_value TEXT NOT NULL,
	expires_at BIGINT NOT NULL
)`

var deleteIfValueScript = redis.NewScript(`
if redis.call('GET', KEYS[1]) == ARGV[1] then
	return redis.call('DEL', KEYS[1])
else
	return 0
end`)

// Cache is the byte-oriented cache used by the Keycloak session store. Keys
// are hashed with the configured prefix before they reach the backend.
type Cache struct {
	backend string
	root    string
	prefix  string
	db      *Database
	redis   *Redis
	mu      sync.Mutex
}

// NewFileCache creates the cache directory when needed.
func NewFileCache(root, prefix string) (*Cache, error) {
	if root == "" {
		root = "data/cache"
	}
	if prefix == "" {
		prefix = "app"
	}
	if err := os.MkdirAll(root, 0o755); err != nil {
		return nil, fmt.Errorf("cache directory: %w", err)
	}
	return &Cache{backend: "file", root: root, prefix: prefix}, nil
}

// NewDatabaseCache creates the reserved lds_cache_entries table when needed.
func NewDatabaseCache(db *Database, prefix string) (*Cache, error) {
	if prefix == "" {
		prefix = "app"
	}
	if _, err := db.DB().Exec(cacheTable); err != nil {
		return nil, fmt.Errorf("cache table: %w", err)
	}
	return &Cache{backend: "database", db: db, prefix: prefix}, nil
}

// NewRedisCache stores cache entries in Redis with the lds-cache: prefix.
func NewRedisCache(redis *Redis, prefix string) *Cache {
	if prefix == "" {
		prefix = "app"
	}
	return &Cache{backend: "redis", redis: redis, prefix: prefix}
}

func (c *Cache) key(key string) (string, error) {
	if key == "" {
		return "", errors.New("cache key must not be empty")
	}
	digest := sha256.New()
	var size [8]byte
	binary.BigEndian.PutUint64(size[:], uint64(len(c.prefix)))
	digest.Write(size[:])
	digest.Write([]byte(c.prefix))
	digest.Write([]byte(key))
	return hex.EncodeToString(digest.Sum(nil)), nil
}

func (c *Cache) path(key string) (string, error) {
	name, err := c.key(key)
	if err != nil {
		return "", err
	}
	return filepath.Join(c.root, name), nil
}

// Get returns the value, or nil when the key is missing or expired.
func (c *Cache) Get(key string) ([]byte, error) {
	hashed, err := c.key(key)
	if err != nil {
		return nil, err
	}
	switch c.backend {
	case "database":
		return c.sqlGet(hashed)
	case "redis":
		value, err := c.redis.Client().Get(context.Background(), "lds-cache:"+hashed).Bytes()
		if errors.Is(err, redis.Nil) {
			return nil, nil
		}
		if err != nil {
			return nil, fmt.Errorf("cache read: %w", err)
		}
		return value, nil
	default:
		path := filepath.Join(c.root, hashed)
		value, expired, err := readCacheFile(path)
		if err != nil {
			return nil, err
		}
		if expired {
			_ = os.Remove(path)
			return nil, nil
		}
		return value, nil
	}
}

// Set stores value. A ttl of zero keeps the value until it is overwritten.
func (c *Cache) Set(key string, value []byte, ttl time.Duration) error {
	if ttl > 0 && ttl < time.Millisecond {
		return errors.New("cache TTL must be at least one millisecond")
	}
	var expiry int64
	if ttl > 0 {
		expiry = time.Now().Add(ttl).UnixMilli()
	}
	hashed, err := c.key(key)
	if err != nil {
		return err
	}
	switch c.backend {
	case "database":
		tx, err := c.db.DB().Begin()
		if err != nil {
			return fmt.Errorf("cache write: %w", err)
		}
		defer tx.Rollback()
		deleteQuery := "DELETE FROM lds_cache_entries WHERE cache_key = " + c.db.Placeholder(1)
		if _, err := tx.Exec(deleteQuery, hashed); err != nil {
			return fmt.Errorf("cache write: %w", err)
		}
		insertQuery := "INSERT INTO lds_cache_entries (cache_key, cache_value, expires_at) VALUES (" +
			c.db.Placeholder(1) + ", " + c.db.Placeholder(2) + ", " + c.db.Placeholder(3) + ")"
		encoded := base64.StdEncoding.EncodeToString(value)
		if _, err := tx.Exec(insertQuery, hashed, encoded, expiry); err != nil {
			return fmt.Errorf("cache write: %w", err)
		}
		if err := tx.Commit(); err != nil {
			return fmt.Errorf("cache write: %w", err)
		}
		return nil
	case "redis":
		if err := c.redis.Client().Set(context.Background(), "lds-cache:"+hashed, value, ttl).Err(); err != nil {
			return fmt.Errorf("cache write: %w", err)
		}
		return nil
	default:
		path := filepath.Join(c.root, hashed)
		content := make([]byte, 8+len(value))
		binary.BigEndian.PutUint64(content[:8], uint64(expiry))
		copy(content[8:], value)
		c.mu.Lock()
		defer c.mu.Unlock()
		temp, err := os.CreateTemp(c.root, ".tmp-*")
		if err != nil {
			return fmt.Errorf("cache write: %w", err)
		}
		name := temp.Name()
		if _, err := temp.Write(content); err != nil {
			temp.Close()
			os.Remove(name)
			return fmt.Errorf("cache write: %w", err)
		}
		if err := temp.Close(); err != nil {
			os.Remove(name)
			return fmt.Errorf("cache write: %w", err)
		}
		if err := os.Rename(name, path); err != nil {
			os.Remove(name)
			return fmt.Errorf("cache write: %w", err)
		}
		return nil
	}
}

// Delete removes a key. Missing keys are not an error.
func (c *Cache) Delete(key string) error {
	hashed, err := c.key(key)
	if err != nil {
		return err
	}
	switch c.backend {
	case "database":
		query := "DELETE FROM lds_cache_entries WHERE cache_key = " + c.db.Placeholder(1)
		if _, err := c.db.DB().Exec(query, hashed); err != nil {
			return fmt.Errorf("cache delete: %w", err)
		}
		return nil
	case "redis":
		if err := c.redis.Client().Del(context.Background(), "lds-cache:"+hashed).Err(); err != nil {
			return fmt.Errorf("cache delete: %w", err)
		}
		return nil
	default:
		c.mu.Lock()
		defer c.mu.Unlock()
		if err := os.Remove(filepath.Join(c.root, hashed)); err != nil && !os.IsNotExist(err) {
			return fmt.Errorf("cache delete: %w", err)
		}
		return nil
	}
}

// DeleteIfValue removes the key only while it still holds value. It returns
// true when this call removed the entry.
func (c *Cache) DeleteIfValue(key string, value []byte) (bool, error) {
	hashed, err := c.key(key)
	if err != nil {
		return false, err
	}
	switch c.backend {
	case "database":
		return c.sqlDeleteIfValue(hashed, value)
	case "redis":
		deleted, err := deleteIfValueScript.Run(context.Background(), c.redis.Client(),
			[]string{"lds-cache:" + hashed}, value).Int()
		if err != nil {
			return false, fmt.Errorf("cache delete: %w", err)
		}
		return deleted == 1, nil
	default:
		path := filepath.Join(c.root, hashed)
		c.mu.Lock()
		defer c.mu.Unlock()
		current, expired, err := readCacheFile(path)
		if err != nil {
			return false, err
		}
		if current == nil {
			return false, nil
		}
		if expired || !bytes.Equal(current, value) {
			return false, nil
		}
		if err := os.Remove(path); err != nil && !os.IsNotExist(err) {
			return false, fmt.Errorf("cache delete: %w", err)
		}
		return true, nil
	}
}

func (c *Cache) sqlGet(hashed string) ([]byte, error) {
	query := "SELECT cache_value, expires_at FROM lds_cache_entries WHERE cache_key = " + c.db.Placeholder(1)
	var encoded string
	var expiry int64
	err := c.db.DB().QueryRow(query, hashed).Scan(&encoded, &expiry)
	if errors.Is(err, sql.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, fmt.Errorf("cache read: %w", err)
	}
	if expiry != 0 && time.Now().UnixMilli() >= expiry {
		_ = c.Delete(hashed)
		return nil, nil
	}
	value, err := base64.StdEncoding.DecodeString(encoded)
	if err != nil {
		return nil, errors.New("cache entry is corrupt")
	}
	return value, nil
}

func (c *Cache) sqlDeleteIfValue(hashed string, value []byte) (bool, error) {
	tx, err := c.db.DB().Begin()
	if err != nil {
		return false, fmt.Errorf("cache delete: %w", err)
	}
	defer tx.Rollback()
	query := "SELECT cache_value, expires_at FROM lds_cache_entries WHERE cache_key = " + c.db.Placeholder(1)
	var encoded string
	var expiry int64
	err = tx.QueryRow(query, hashed).Scan(&encoded, &expiry)
	if errors.Is(err, sql.ErrNoRows) {
		return false, nil
	}
	if err != nil {
		return false, fmt.Errorf("cache delete: %w", err)
	}
	current, decodeErr := base64.StdEncoding.DecodeString(encoded)
	if decodeErr != nil {
		return false, errors.New("cache entry is corrupt")
	}
	if expiry != 0 && time.Now().UnixMilli() >= expiry {
		return false, nil
	}
	if !bytes.Equal(current, value) {
		return false, nil
	}
	deleteQuery := "DELETE FROM lds_cache_entries WHERE cache_key = " + c.db.Placeholder(1) +
		" AND cache_value = " + c.db.Placeholder(2)
	result, err := tx.Exec(deleteQuery, hashed, encoded)
	if err != nil {
		return false, fmt.Errorf("cache delete: %w", err)
	}
	affected, err := result.RowsAffected()
	if err != nil {
		return false, fmt.Errorf("cache delete: %w", err)
	}
	if err := tx.Commit(); err != nil {
		return false, fmt.Errorf("cache delete: %w", err)
	}
	return affected == 1, nil
}

func readCacheFile(path string) ([]byte, bool, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		if os.IsNotExist(err) {
			return nil, false, nil
		}
		return nil, false, fmt.Errorf("cache read: %w", err)
	}
	if len(data) < 8 {
		return nil, false, errors.New("cache entry is corrupt")
	}
	expiry := int64(binary.BigEndian.Uint64(data[:8]))
	if expiry != 0 && time.Now().UnixMilli() >= expiry {
		return nil, true, nil
	}
	return append([]byte(nil), data[8:]...), false, nil
}
