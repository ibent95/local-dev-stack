package commands

import (
	"context"
	"database/sql"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"time"

	_ "github.com/go-sql-driver/mysql"
	_ "github.com/jackc/pgx/v5/stdlib"
	_ "modernc.org/sqlite"

	"app/config"
	"app/migrations"
	"app/src/shared"
)

// Migrate applies the embedded migrations/*.sql files once each through
// database/sql. SQLite, PostgreSQL and MySQL/MariaDB are supported; MongoDB is
// rejected with a clear message.
func Migrate() error {
	database, err := config.LoadDatabase()
	if err != nil {
		return err
	}
	target, err := database.Target()
	if err != nil {
		return err
	}
	if target.Driver == "sqlite" && target.DSN != ":memory:" && !strings.HasPrefix(target.DSN, "file:") {
		if dir := filepath.Dir(target.DSN); dir != "." && dir != "" {
			if err := os.MkdirAll(dir, 0o755); err != nil {
				return fmt.Errorf("create sqlite directory: %w", err)
			}
		}
	}
	db, err := sql.Open(target.Driver, target.DSN)
	if err != nil {
		return err
	}
	defer db.Close()
	ctx, cancel := context.WithTimeout(context.Background(), 60*time.Second)
	defer cancel()
	if err := migrations.Run(ctx, db); err != nil {
		return err
	}
	shared.Utility().Info("migrations applied")
	return nil
}
