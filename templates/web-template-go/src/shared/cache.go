package shared

import (
	"bytes"
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"sync"
	"time"
)

// Cache is the small file-backed cache used by the Keycloak session store.
// Keys are hashed with the configured prefix before they reach the disk.
type Cache struct {
	root   string
	prefix string
	mu     sync.Mutex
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
	return &Cache{root: root, prefix: prefix}, nil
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
	path, err := c.path(key)
	if err != nil {
		return nil, err
	}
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

// Set stores value. A ttl of zero keeps the value until it is overwritten.
func (c *Cache) Set(key string, value []byte, ttl time.Duration) error {
	if ttl > 0 && ttl < time.Millisecond {
		return errors.New("cache TTL must be at least one millisecond")
	}
	path, err := c.path(key)
	if err != nil {
		return err
	}
	var expiry int64
	if ttl > 0 {
		expiry = time.Now().Add(ttl).UnixMilli()
	}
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

// Delete removes a key. Missing keys are not an error.
func (c *Cache) Delete(key string) error {
	path, err := c.path(key)
	if err != nil {
		return err
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	if err := os.Remove(path); err != nil && !os.IsNotExist(err) {
		return fmt.Errorf("cache delete: %w", err)
	}
	return nil
}

// DeleteIfValue removes the key only while it still holds value. It returns
// true when this call removed the entry.
func (c *Cache) DeleteIfValue(key string, value []byte) (bool, error) {
	path, err := c.path(key)
	if err != nil {
		return false, err
	}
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
