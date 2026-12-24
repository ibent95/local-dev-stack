package bootstrap

import (
	"app/config"
	"app/src/shared"
)

// ConfigureCache builds the file cache used by the Keycloak session store.
func ConfigureCache(cfg config.Cache) (*shared.Cache, error) {
	return shared.NewFileCache(cfg.Root, cfg.Prefix)
}
