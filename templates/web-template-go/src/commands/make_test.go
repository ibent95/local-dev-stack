package commands

import (
	"os"
	"path/filepath"
	"testing"
)

func TestMakeGeneratesFilesWithoutOverwriting(t *testing.T) {
	directory := t.TempDir()
	previous, err := os.Getwd()
	if err != nil {
		t.Fatalf("Getwd: %v", err)
	}
	if err := os.Chdir(directory); err != nil {
		t.Fatalf("Chdir: %v", err)
	}
	t.Cleanup(func() { _ = os.Chdir(previous) })

	if err := Make([]string{"controller", "reports"}); err != nil {
		t.Fatalf("make controller: %v", err)
	}
	if _, err := os.Stat(filepath.Join("src", "controllers", "reports.go")); err != nil {
		t.Fatalf("controller file missing: %v", err)
	}
	if err := Make([]string{"controller", "reports"}); err == nil {
		t.Fatal("existing file should not be overwritten")
	}
	if err := Make([]string{"module", "billing"}); err != nil {
		t.Fatalf("make module: %v", err)
	}
	for _, path := range []string{
		filepath.Join("src", "controllers", "billing.go"),
		filepath.Join("src", "services", "billing.go"),
		filepath.Join("src", "repositories", "billing.go"),
		filepath.Join("src", "models", "billing.go"),
		filepath.Join("src", "requests", "billing.go"),
		filepath.Join("src", "responses", "billing.go"),
	} {
		if _, err := os.Stat(path); err != nil {
			t.Fatalf("module file %s missing: %v", path, err)
		}
	}
	for _, name := range []string{"", "Reports", "1report", "for", "bad name"} {
		if err := Make([]string{"controller", name}); err == nil {
			t.Fatalf("name %q should be rejected", name)
		}
	}
	if err := Make([]string{"unknown", "reports"}); err == nil {
		t.Fatal("unknown generator should fail")
	}
}
