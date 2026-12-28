package commands

import (
	"context"
	"time"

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
	db, err := shared.OpenDatabase(target)
	if err != nil {
		return err
	}
	defer db.Close()
	ctx, cancel := context.WithTimeout(context.Background(), 60*time.Second)
	defer cancel()
	if err := migrations.Run(ctx, db.DB()); err != nil {
		return err
	}
	shared.Utility().Info("migrations applied")
	return nil
}
