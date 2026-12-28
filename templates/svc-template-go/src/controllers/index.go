package controllers

import (
	"net/http"
	"os"

	"app/src/shared"
)

// Index returns the service identity as JSON. The optional Meilisearch client
// is available here for handlers that need it.
func Index(search *shared.SearchService) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		host, _ := os.Hostname()
		shared.Utility().Write(w, shared.Utility().OK(map[string]string{
			"service":  "go",
			"message":  "Hello from Go (net/http)",
			"hostname": host,
		}, "OK"))
	}
}
