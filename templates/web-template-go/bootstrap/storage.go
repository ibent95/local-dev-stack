package bootstrap

import (
	"fmt"

	"app/config"
	"app/src/shared"
)

// ConfigureStorage builds the local or S3-compatible storage backend. Local
// storage prepares its directory; S3 validates settings without contacting the
// bucket.
func ConfigureStorage(cfg config.Storage) (*shared.Storage, error) {
	switch cfg.Driver {
	case "local":
		return shared.NewLocalStorage(cfg.Root)
	case "s3":
		return shared.NewS3Storage(cfg)
	default:
		return nil, fmt.Errorf("unsupported storage driver %q", cfg.Driver)
	}
}
