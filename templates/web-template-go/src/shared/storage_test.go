package shared

import (
	"errors"
	"testing"
)

func TestLocalStorageRoundTripAndUnsafeKeys(t *testing.T) {
	storage, err := NewLocalStorage(t.TempDir())
	if err != nil {
		t.Fatalf("NewLocalStorage: %v", err)
	}
	if err := storage.Put("reports/hello.txt", []byte("hello")); err != nil {
		t.Fatalf("Put: %v", err)
	}
	value, err := storage.Get("reports/hello.txt")
	if err != nil || string(value) != "hello" {
		t.Fatalf("Get: %q %v", value, err)
	}
	for _, key := range []string{"../outside", "/absolute", "a/../outside", "a//b", `C:\outside`, ""} {
		if err := storage.Put(key, nil); !errors.Is(err, ErrInvalidStorageKey) {
			t.Fatalf("key %q should be invalid, got %v", key, err)
		}
	}
	if err := storage.Delete("reports/hello.txt"); err != nil {
		t.Fatalf("Delete: %v", err)
	}
	if err := storage.Delete("reports/hello.txt"); err != nil {
		t.Fatalf("deleting a missing object should pass: %v", err)
	}
	if _, err := storage.Get("reports/hello.txt"); err == nil {
		t.Fatal("missing object should fail")
	}
}
