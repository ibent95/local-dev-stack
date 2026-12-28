package bootstrap

import (
	"fmt"

	"app/config"
	"app/src/shared"
)

// ConfigureCache builds the file, database or Redis cache.
func ConfigureCache(cfg config.Cache, database *shared.Database, redis *shared.Redis) (*shared.Cache, error) {
	switch cfg.Driver {
	case "file":
		return shared.NewFileCache(cfg.Root, cfg.Prefix)
	case "database":
		if database == nil {
			return nil, fmt.Errorf("CACHE_DRIVER=database requires a database connection")
		}
		return shared.NewDatabaseCache(database, cfg.Prefix)
	case "redis":
		if redis == nil {
			return nil, fmt.Errorf("CACHE_DRIVER=redis requires a Redis connection")
		}
		return shared.NewRedisCache(redis, cfg.Prefix), nil
	default:
		return nil, fmt.Errorf("unsupported cache driver %q", cfg.Driver)
	}
}
