package config

import (
	"net/url"
	"testing"
	"time"
)

func TestLoadRedis(t *testing.T) {
	t.Setenv("REDIS_ENABLED", "")
	t.Setenv("REDIS_URL", "")
	t.Setenv("REDIS_HOST", "")
	t.Setenv("REDIS_PORT", "")
	t.Setenv("REDIS_DATABASE", "")
	t.Setenv("REDIS_USERNAME", "")
	t.Setenv("REDIS_PASSWORD", "")
	if redis, err := LoadRedis(false); err != nil || redis != nil {
		t.Fatalf("disabled Redis should be nil: %+v %v", redis, err)
	}
	redis, err := LoadRedis(true)
	if err != nil || redis == nil || redis.URL != "redis://redis:6379/0" {
		t.Fatalf("required Redis should default to redis:6379: %+v %v", redis, err)
	}

	t.Setenv("REDIS_ENABLED", "true")
	t.Setenv("REDIS_PASSWORD", "p@ss:/?#")
	t.Setenv("REDIS_DATABASE", "2")
	redis, err = LoadRedis(false)
	if err != nil {
		t.Fatalf("valid Redis settings rejected: %v", err)
	}
	parsed, err := url.Parse(redis.URL)
	if err != nil || parsed.Host != "redis:6379" || parsed.Path != "/2" {
		t.Fatalf("unexpected Redis URL: %s", redis.URL)
	}

	t.Setenv("REDIS_URL", "rediss://cache:6380/2")
	redis, err = LoadRedis(false)
	if err != nil || redis.URL != "rediss://cache:6380/2" {
		t.Fatalf("REDIS_URL should win: %+v %v", redis, err)
	}
	t.Setenv("REDIS_URL", "redis://acl-user@redis:6379/0")
	if _, err := LoadRedis(false); err == nil {
		t.Fatal("username without password should fail")
	}
	t.Setenv("REDIS_URL", "")
	t.Setenv("REDIS_USERNAME", "acl-user")
	t.Setenv("REDIS_PASSWORD", "")
	if _, err := LoadRedis(true); err == nil {
		t.Fatal("username without password should fail")
	}
	t.Setenv("REDIS_ENABLED", "perhaps")
	if _, err := LoadRedis(false); err == nil {
		t.Fatal("invalid REDIS_ENABLED should fail")
	}
}

func TestLoadLdap(t *testing.T) {
	clear := func(t *testing.T) {
		for _, name := range []string{
			"LDAP_ENABLED", "LDAP_URL", "LDAP_STARTTLS", "LDAP_ALLOW_INSECURE",
			"LDAP_BIND_DN", "LDAP_BIND_PASSWORD", "LDAP_TIMEOUT_SECONDS",
		} {
			t.Setenv(name, "")
		}
	}
	clear(t)
	if ldap, err := LoadLdap(); err != nil || ldap != nil {
		t.Fatalf("disabled LDAP should be nil: %+v %v", ldap, err)
	}
	t.Setenv("LDAP_ENABLED", "true")
	if _, err := LoadLdap(); err == nil {
		t.Fatal("enabled LDAP without URL should fail")
	}
	t.Setenv("LDAP_URL", "ldaps://ldap.example.test:636")
	if _, err := LoadLdap(); err != nil {
		t.Fatalf("ldaps should pass: %v", err)
	}
	t.Setenv("LDAP_URL", "ldap://ldap.example.test:389")
	if _, err := LoadLdap(); err == nil {
		t.Fatal("plain ldap without opt-in should fail")
	}
	t.Setenv("LDAP_STARTTLS", "true")
	if _, err := LoadLdap(); err != nil {
		t.Fatalf("starttls should pass: %v", err)
	}
	t.Setenv("LDAP_URL", "ldaps://ldap.example.test")
	if _, err := LoadLdap(); err == nil {
		t.Fatal("starttls with ldaps should fail")
	}
	clear(t)
	t.Setenv("LDAP_ENABLED", "true")
	t.Setenv("LDAP_URL", "ldaps://ldap.example.test")
	t.Setenv("LDAP_BIND_DN", "cn=service")
	if _, err := LoadLdap(); err == nil {
		t.Fatal("bind DN without password should fail")
	}
	t.Setenv("LDAP_BIND_PASSWORD", "secret")
	t.Setenv("LDAP_TIMEOUT_SECONDS", "3601")
	if _, err := LoadLdap(); err == nil {
		t.Fatal("timeout out of range should fail")
	}
}

func TestLoadStorage(t *testing.T) {
	for _, name := range []string{
		"STORAGE_DRIVER", "STORAGE_DISK", "STORAGE_ROOT", "AWS_BUCKET",
		"AWS_DEFAULT_REGION", "AWS_ENDPOINT_URL", "AWS_ACCESS_KEY_ID",
		"AWS_SECRET_ACCESS_KEY", "AWS_SESSION_TOKEN",
	} {
		t.Setenv(name, "")
	}
	storage, err := LoadStorage()
	if err != nil || storage.Driver != "local" || storage.Root != "data/storage" {
		t.Fatalf("unexpected local default: %+v %v", storage, err)
	}
	t.Setenv("STORAGE_DISK", "s3")
	if _, err := LoadStorage(); err == nil {
		t.Fatal("legacy STORAGE_DISK alone should fail")
	}
	t.Setenv("STORAGE_DRIVER", "local")
	if _, err := LoadStorage(); err == nil {
		t.Fatal("disagreeing legacy value should fail")
	}
	t.Setenv("STORAGE_DRIVER", "s3")
	t.Setenv("STORAGE_DISK", "")
	if _, err := LoadStorage(); err == nil {
		t.Fatal("S3 without credentials should fail")
	}
	t.Setenv("AWS_BUCKET", "bucket")
	t.Setenv("AWS_ACCESS_KEY_ID", "key")
	t.Setenv("AWS_SECRET_ACCESS_KEY", "secret")
	t.Setenv("AWS_ENDPOINT_URL", "http://rustfs:9000")
	storage, err = LoadStorage()
	if err != nil || storage.Driver != "s3" || storage.Region != "us-east-1" {
		t.Fatalf("unexpected S3 settings: %+v %v", storage, err)
	}
	t.Setenv("AWS_ENDPOINT_URL", "http://user:secret@host")
	if _, err := LoadStorage(); err == nil {
		t.Fatal("endpoint with credentials should fail")
	}
	t.Setenv("STORAGE_DRIVER", "unknown")
	if _, err := LoadStorage(); err == nil {
		t.Fatal("unknown driver should fail")
	}
}

func TestLoadRateLimit(t *testing.T) {
	t.Setenv("RATE_LIMIT_REQUESTS", "")
	t.Setenv("RATE_LIMIT_WINDOW_SECONDS", "")
	t.Setenv("RATE_LIMIT_TRUSTED_HOPS", "")
	limit, err := LoadRateLimit()
	if err != nil || limit.Requests != 60 || limit.Window != time.Minute || limit.TrustedHops != 0 {
		t.Fatalf("unexpected defaults: %+v %v", limit, err)
	}
	t.Setenv("RATE_LIMIT_REQUESTS", "10")
	t.Setenv("RATE_LIMIT_WINDOW_SECONDS", "15")
	t.Setenv("RATE_LIMIT_TRUSTED_HOPS", "1")
	limit, err = LoadRateLimit()
	if err != nil || limit.Requests != 10 || limit.Window != 15*time.Second || limit.TrustedHops != 1 {
		t.Fatalf("unexpected explicit values: %+v %v", limit, err)
	}
	for _, bad := range []string{"0", "soon", "-1"} {
		t.Setenv("RATE_LIMIT_REQUESTS", bad)
		if _, err := LoadRateLimit(); err == nil {
			t.Fatalf("RATE_LIMIT_REQUESTS=%q should fail", bad)
		}
	}
}
