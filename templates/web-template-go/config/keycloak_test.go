package config

import "testing"

func clearKeycloakEnv(t *testing.T) {
	for _, name := range []string{
		"KEYCLOAK_ISSUER", "KEYCLOAK_INTERNAL_ISSUER", "KEYCLOAK_CLIENT_ID",
		"KEYCLOAK_CLIENT_SECRET", "KEYCLOAK_REDIRECT_URI",
		"KEYCLOAK_POST_LOGOUT_REDIRECT_URI", "KEYCLOAK_ALLOW_INSECURE_HTTP",
		"KEYCLOAK_SESSION_TTL_SECONDS", "KEYCLOAK_TIMEOUT_SECONDS",
	} {
		t.Setenv(name, "")
	}
}

func validKeycloakEnv(t *testing.T) {
	clearKeycloakEnv(t)
	t.Setenv("KEYCLOAK_ISSUER", "https://auth.example.test/realms/app")
	t.Setenv("KEYCLOAK_CLIENT_ID", "web")
	t.Setenv("KEYCLOAK_REDIRECT_URI", "https://app.example.test/auth/callback")
}

func TestLoadKeycloakValidation(t *testing.T) {
	validKeycloakEnv(t)
	cfg, err := LoadKeycloak()
	if err != nil {
		t.Fatalf("valid settings rejected: %v", err)
	}
	if cfg.PostLogoutRedirectURI != "https://app.example.test/" || cfg.InternalIssuer != cfg.Issuer {
		t.Fatalf("unexpected defaults: %+v", cfg)
	}

	clearKeycloakEnv(t)
	if _, err := LoadKeycloak(); err == nil {
		t.Fatal("missing settings should fail")
	}

	cases := []struct {
		name  string
		apply func(*testing.T)
	}{
		{"http without opt-in", func(t *testing.T) {
			validKeycloakEnv(t)
			t.Setenv("KEYCLOAK_ISSUER", "http://auth.example.test/realms/app")
		}},
		{"credentials in issuer", func(t *testing.T) {
			validKeycloakEnv(t)
			t.Setenv("KEYCLOAK_ISSUER", "https://user:secret@auth.example.test/realms/app")
		}},
		{"issuer trailing slash", func(t *testing.T) {
			validKeycloakEnv(t)
			t.Setenv("KEYCLOAK_ISSUER", "https://auth.example.test/realms/app/")
		}},
		{"wrong callback path", func(t *testing.T) {
			validKeycloakEnv(t)
			t.Setenv("KEYCLOAK_REDIRECT_URI", "https://app.example.test/other")
		}},
		{"logout on another origin", func(t *testing.T) {
			validKeycloakEnv(t)
			t.Setenv("KEYCLOAK_POST_LOGOUT_REDIRECT_URI", "https://other.example.test/")
		}},
		{"session ttl too small", func(t *testing.T) {
			validKeycloakEnv(t)
			t.Setenv("KEYCLOAK_SESSION_TTL_SECONDS", "0")
		}},
	}
	for _, testCase := range cases {
		t.Run(testCase.name, func(t *testing.T) {
			testCase.apply(t)
			if _, err := LoadKeycloak(); err == nil {
				t.Fatal("expected failure")
			}
		})
	}

	validKeycloakEnv(t)
	t.Setenv("KEYCLOAK_INTERNAL_ISSUER", "http://keycloak:8080/realms/app")
	t.Setenv("KEYCLOAK_ALLOW_INSECURE_HTTP", "true")
	if _, err := LoadKeycloak(); err != nil {
		t.Fatalf("insecure opt-in rejected: %v", err)
	}
}

func TestLoadAuthAndCache(t *testing.T) {
	t.Setenv("AUTH_ENABLED", "")
	t.Setenv("AUTH_DRIVER", "")
	auth, err := LoadAuth()
	if err != nil || auth.Enabled {
		t.Fatalf("auth should be off by default: %+v %v", auth, err)
	}
	t.Setenv("AUTH_ENABLED", "true")
	t.Setenv("AUTH_DRIVER", "unknown")
	if _, err := LoadAuth(); err == nil {
		t.Fatal("unknown driver should fail")
	}
	t.Setenv("AUTH_DRIVER", "keycloak")
	if auth, err := LoadAuth(); err != nil || !auth.Enabled || auth.Driver != "keycloak" {
		t.Fatalf("keycloak should be selected: %+v %v", auth, err)
	}

	t.Setenv("CACHE_DRIVER", "")
	t.Setenv("CACHE_ROOT", "")
	t.Setenv("CACHE_PREFIX", "")
	cache, err := LoadCache()
	if err != nil || cache.Driver != "file" || cache.Root != "data/cache" || cache.Prefix != "app" {
		t.Fatalf("unexpected cache defaults: %+v %v", cache, err)
	}
	for _, driver := range []string{"database", "redis"} {
		t.Setenv("CACHE_DRIVER", driver)
		if cache, err := LoadCache(); err != nil || cache.Driver != driver {
			t.Fatalf("driver %s should be accepted: %+v %v", driver, cache, err)
		}
	}
	t.Setenv("CACHE_DRIVER", "memory")
	if _, err := LoadCache(); err == nil {
		t.Fatal("unsupported cache driver should fail")
	}
}

func TestDatabaseTargets(t *testing.T) {
	t.Setenv("DATABASE_URL", "sqlite://data/app.db")
	db, err := LoadDatabase()
	if err != nil {
		t.Fatalf("sqlite URL rejected: %v", err)
	}
	target, err := db.Target()
	if err != nil || target.Driver != "sqlite" || target.DSN != "data/app.db" {
		t.Fatalf("unexpected sqlite target: %+v %v", target, err)
	}

	t.Setenv("DATABASE_URL", "postgres://app:secret@postgres:5432/app")
	db, _ = LoadDatabase()
	target, err = db.Target()
	if err != nil || target.Driver != "pgx" {
		t.Fatalf("unexpected postgres target: %+v %v", target, err)
	}

	t.Setenv("DATABASE_URL", "mysql://app:secret@mysql/app?charset=utf8mb4")
	db, _ = LoadDatabase()
	target, err = db.Target()
	if err != nil || target.Driver != "mysql" || target.DSN != "app:secret@tcp(mysql:3306)/app?charset=utf8mb4" {
		t.Fatalf("unexpected mysql target: %+v %v", target, err)
	}

	t.Setenv("DATABASE_URL", "mongodb://app:secret@mongo:27017/app")
	db, _ = LoadDatabase()
	if _, err := db.Target(); err == nil {
		t.Fatal("mongo migrations should be rejected")
	}
}
