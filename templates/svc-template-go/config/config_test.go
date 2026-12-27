package config

import "testing"

func TestLoadAppDefaults(t *testing.T) {
	t.Setenv("BIND_ADDR", "")
	t.Setenv("PORT", "")
	t.Setenv("LOG_LEVEL", "")

	app, err := LoadApp()
	if err != nil {
		t.Fatalf("LoadApp() error: %v", err)
	}
	if app.BindAddr != "0.0.0.0" || app.Port != 8080 || app.LogLevel != LogInfo {
		t.Fatalf("unexpected defaults: %+v", app)
	}
	if app.Address() != "0.0.0.0:8080" {
		t.Fatalf("unexpected address: %s", app.Address())
	}
}

func TestLoadAppRejectsBadValues(t *testing.T) {
	t.Setenv("PORT", "0")
	if _, err := LoadApp(); err == nil {
		t.Fatal("expected PORT=0 to fail")
	}

	t.Setenv("PORT", "8080")
	t.Setenv("BIND_ADDR", "localhost")
	if _, err := LoadApp(); err == nil {
		t.Fatal("expected BIND_ADDR=localhost to fail")
	}

	t.Setenv("BIND_ADDR", "127.0.0.1")
	t.Setenv("LOG_LEVEL", "verbose")
	if _, err := LoadApp(); err == nil {
		t.Fatal("expected LOG_LEVEL=verbose to fail")
	}
}

func TestLoadDatabaseChecksScheme(t *testing.T) {
	t.Setenv("DATABASE_URL", "")
	db, err := LoadDatabase()
	if err != nil || db.URL != "sqlite://data/app.db" {
		t.Fatalf("unset DATABASE_URL should default to sqlite: %+v %v", db, err)
	}

	t.Setenv("DATABASE_URL", "postgres://app:secret@postgres:5432/app")
	if _, err := LoadDatabase(); err != nil {
		t.Fatalf("valid URL rejected: %v", err)
	}

	t.Setenv("DATABASE_URL", "ftp://example.test/app")
	if _, err := LoadDatabase(); err == nil {
		t.Fatal("expected ftp URL to fail")
	}
}
