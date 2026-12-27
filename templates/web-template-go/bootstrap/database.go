package bootstrap

import (
	"context"
	"fmt"
	"time"

	"app/config"
	"app/src/shared"
)

// ConfigureDatabase opens the SQL connection and pings it. A failed ping stops
// startup.
func ConfigureDatabase(cfg config.Database) (*shared.Database, error) {
	target, err := cfg.Target()
	if err != nil {
		return nil, err
	}
	database, err := shared.OpenDatabase(target)
	if err != nil {
		return nil, err
	}
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := database.Ping(ctx); err != nil {
		database.Close()
		return nil, fmt.Errorf("database connection failed: %w", err)
	}
	return database, nil
}
