package shared

import (
	"path/filepath"
	"testing"
	"time"

	"app/config"
)

func TestDatabaseCacheRoundTrip(t *testing.T) {
	database, err := OpenDatabase(config.Target{Driver: "sqlite", DSN: filepath.Join(t.TempDir(), "cache.db")})
	if err != nil {
		t.Fatalf("OpenDatabase: %v", err)
	}
	defer database.Close()
	cache, err := NewDatabaseCache(database, "test")
	if err != nil {
		t.Fatalf("NewDatabaseCache: %v", err)
	}
	if err := cache.Set("key", []byte("value"), time.Minute); err != nil {
		t.Fatalf("Set: %v", err)
	}
	value, err := cache.Get("key")
	if err != nil || string(value) != "value" {
		t.Fatalf("Get: %q %v", value, err)
	}
	if deleted, err := cache.DeleteIfValue("key", []byte("wrong")); err != nil || deleted {
		t.Fatalf("wrong value should not delete: %v %v", deleted, err)
	}
	if deleted, err := cache.DeleteIfValue("key", []byte("value")); err != nil || !deleted {
		t.Fatalf("matching value should delete: %v %v", deleted, err)
	}
	if value, err := cache.Get("key"); err != nil || value != nil {
		t.Fatalf("deleted entry should be gone: %q %v", value, err)
	}
}
