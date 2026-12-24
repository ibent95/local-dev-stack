package migrations

import (
	"context"
	"database/sql"
	"testing"
	"testing/fstest"

	_ "modernc.org/sqlite"
)

func TestRunFSAppliesOnceInOrder(t *testing.T) {
	db, err := sql.Open("sqlite", ":memory:")
	if err != nil {
		t.Fatalf("open sqlite: %v", err)
	}
	defer db.Close()
	files := fstest.MapFS{
		"README.md":      {Data: []byte("not a migration")},
		"001_create.sql": {Data: []byte("CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT)")},
		"002_seed.sql":   {Data: []byte("INSERT INTO notes (title) VALUES ('first')")},
	}
	ctx := context.Background()
	if err := RunFS(ctx, db, files); err != nil {
		t.Fatalf("first run: %v", err)
	}
	if err := RunFS(ctx, db, files); err != nil {
		t.Fatalf("second run: %v", err)
	}
	var count int
	if err := db.QueryRowContext(ctx, "SELECT COUNT(*) FROM notes").Scan(&count); err != nil {
		t.Fatalf("count notes: %v", err)
	}
	if count != 1 {
		t.Fatalf("migration should run once, got %d rows", count)
	}
	var versions int
	if err := db.QueryRowContext(ctx, "SELECT COUNT(*) FROM schema_migrations").Scan(&versions); err != nil {
		t.Fatalf("count migrations: %v", err)
	}
	if versions != 2 {
		t.Fatalf("expected 2 recorded migrations, got %d", versions)
	}
}

func TestRunFSRejectsBadVersion(t *testing.T) {
	db, err := sql.Open("sqlite", ":memory:")
	if err != nil {
		t.Fatalf("open sqlite: %v", err)
	}
	defer db.Close()
	files := fstest.MapFS{
		"bad name.sql": {Data: []byte("CREATE TABLE notes (id INTEGER PRIMARY KEY)")},
	}
	if err := RunFS(context.Background(), db, files); err == nil {
		t.Fatal("expected invalid version to fail")
	}
}
