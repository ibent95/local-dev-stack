package config

import "strings"

// Cache holds the cache backend settings used by the Keycloak session store.
type Cache struct {
	Root   string
	Prefix string
}

// LoadCache reads CACHE_DRIVER, CACHE_ROOT and CACHE_PREFIX. The Go web
// template ships the file backend.
func LoadCache() (Cache, error) {
	driver := strings.ToLower(Setting("CACHE_DRIVER"))
	if driver == "" {
		driver = "file"
	}
	if driver != "file" {
		return Cache{}, invalid("CACHE_DRIVER must be file, got %q", driver)
	}
	root := Setting("CACHE_ROOT")
	if root == "" {
		root = "data/cache"
	}
	prefix := Setting("CACHE_PREFIX")
	if prefix == "" {
		prefix = "app"
	}
	return Cache{Root: root, Prefix: prefix}, nil
}
