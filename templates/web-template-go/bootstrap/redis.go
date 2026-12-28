package bootstrap

import (
	"app/config"
	"app/src/shared"
)

// ConfigureRedis connects the optional Redis client. It returns nil when
// Redis is disabled and the cache backend is not redis.
func ConfigureRedis(cfg *config.Redis) (*shared.Redis, error) {
	if cfg == nil {
		return nil, nil
	}
	return shared.ConnectRedis(cfg.URL)
}
