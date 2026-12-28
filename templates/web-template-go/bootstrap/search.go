package bootstrap

import (
	"context"
	"fmt"

	"app/config"
	"app/src/shared"
)

// ConfigureSearch builds the optional Meilisearch client and ensures its index
// exists. It returns nil when MEILISEARCH_* is unset.
func ConfigureSearch() (*shared.SearchService, error) {
	cfg, err := config.LoadSearch()
	if err != nil {
		return nil, err
	}
	if cfg == nil {
		return nil, nil
	}
	service := shared.NewSearch(*cfg)
	if err := service.EnsureIndex(context.Background()); err != nil {
		return nil, fmt.Errorf("Meilisearch setup failed: %w", err)
	}
	return service, nil
}
