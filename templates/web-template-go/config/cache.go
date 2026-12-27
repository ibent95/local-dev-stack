package config

import "strings"

// Cache holds the cache backend settings used by the Keycloak session store.
type Cache struct {
	Driver string
	Root   string
	Prefix string
}

// LoadCache reads CACHE_DRIVER (file, database or redis), CACHE_ROOT and
// CACHE_PREFIX.
func LoadCache() (Cache, error) {
	driver := strings.ToLower(Setting("CACHE_DRIVER"))
	if driver == "" {
		driver = "file"
	}
	switch driver {
	case "file", "database", "redis":
	default:
		return Cache{}, invalid("CACHE_DRIVER must be file, database or redis, got %q", driver)
	}
	root := Setting("CACHE_ROOT")
	if root == "" {
		root = "data/cache"
	}
	prefix := Setting("CACHE_PREFIX")
	if prefix == "" {
		prefix = "app"
	}
	return Cache{Driver: driver, Root: root, Prefix: prefix}, nil
}
