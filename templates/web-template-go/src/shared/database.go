package shared

import (
	"context"
	"database/sql"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	_ "github.com/go-sql-driver/mysql"
	_ "github.com/jackc/pgx/v5/stdlib"
	_ "modernc.org/sqlite"

	"app/config"
)

// Database is the SQL connection used by the app, /health and SQL migrations.
type Database struct {
	db     *sql.DB
	driver string
}

// OpenDatabase opens the SQL database for target. SQLite parent directories
// are created automatically.
func OpenDatabase(target config.Target) (*Database, error) {
	if target.Driver == "sqlite" && target.DSN != ":memory:" && !strings.HasPrefix(target.DSN, "file:") {
		if dir := filepath.Dir(target.DSN); dir != "." && dir != "" {
			if err := os.MkdirAll(dir, 0o755); err != nil {
				return nil, fmt.Errorf("create sqlite directory: %w", err)
			}
		}
	}
	db, err := sql.Open(target.Driver, target.DSN)
	if err != nil {
		return nil, err
	}
	return &Database{db: db, driver: target.Driver}, nil
}

// Ping checks that the database answers.
func (d *Database) Ping(ctx context.Context) error {
	return d.db.PingContext(ctx)
}

// Close releases the connection pool.
func (d *Database) Close() error {
	return d.db.Close()
}

// DB exposes the underlying database/sql handle for your repositories.
func (d *Database) DB() *sql.DB {
	return d.db
}

// Driver is the database/sql driver name (sqlite, pgx or mysql).
func (d *Database) Driver() string {
	return d.driver
}

// Placeholder returns the parameter placeholder for the driver.
func (d *Database) Placeholder(index int) string {
	if d.driver == "pgx" {
		return fmt.Sprintf("$%d", index)
	}
	return "?"
}
