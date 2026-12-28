package controllers

import (
	"context"
	"net/http"
	"time"

	"app/src/shared"
)

// Health is the readiness probe used by the stack healthchecks. It answers 200
// only while the database answers.
func Health(db *shared.Database) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		if db != nil {
			ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
			defer cancel()
			if err := db.Ping(ctx); err != nil {
				shared.Utility().LogError("health database ping failed: %v", err)
				http.Error(w, "unavailable", http.StatusServiceUnavailable)
				return
			}
		}
		_, _ = w.Write([]byte("ok"))
	}
}
