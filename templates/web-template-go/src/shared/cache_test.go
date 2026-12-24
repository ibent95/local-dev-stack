package shared

import (
	"sync"
	"testing"
	"time"
)

func TestFileCacheRoundTripAndExpiry(t *testing.T) {
	cache, err := NewFileCache(t.TempDir(), "test")
	if err != nil {
		t.Fatalf("NewFileCache: %v", err)
	}
	if err := cache.Set("key", []byte("value"), time.Minute); err != nil {
		t.Fatalf("Set: %v", err)
	}
	value, err := cache.Get("key")
	if err != nil || string(value) != "value" {
		t.Fatalf("Get: %q %v", value, err)
	}
	if err := cache.Set("short", []byte("soon"), 10*time.Millisecond); err != nil {
		t.Fatalf("Set short: %v", err)
	}
	time.Sleep(25 * time.Millisecond)
	if value, err := cache.Get("short"); err != nil || value != nil {
		t.Fatalf("expired entry should be gone: %q %v", value, err)
	}
	if err := cache.Delete("key"); err != nil {
		t.Fatalf("Delete: %v", err)
	}
	if value, err := cache.Get("key"); err != nil || value != nil {
		t.Fatalf("deleted entry should be gone: %q %v", value, err)
	}
}

func TestDeleteIfValueIsAtomic(t *testing.T) {
	cache, err := NewFileCache(t.TempDir(), "test")
	if err != nil {
		t.Fatalf("NewFileCache: %v", err)
	}
	if err := cache.Set("race", []byte("value"), time.Minute); err != nil {
		t.Fatalf("Set: %v", err)
	}
	results := make([]bool, 2)
	var wait sync.WaitGroup
	for index := range results {
		wait.Add(1)
		go func(index int) {
			defer wait.Done()
			results[index], _ = cache.DeleteIfValue("race", []byte("value"))
		}(index)
	}
	wait.Wait()
	if results[0] == results[1] {
		t.Fatalf("exactly one delete should win: %v", results)
	}
}
