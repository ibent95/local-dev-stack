// Package bootstrap turns validated settings into a running server: Routes
// builds the handler table, Serve binds and serves it.
package bootstrap

import (
	"net/http"

	"app/config"
	"app/src/controllers"
	"app/src/shared"
)

// Routes registers the static file server, /health and the API controllers.
// The optional Meilisearch client is passed to handlers that need it.
func Routes(app config.App, search *shared.SearchService) http.Handler {
	mux := http.NewServeMux()
	mux.Handle("/static/", http.StripPrefix("/static/", http.FileServer(http.Dir("static"))))
	mux.HandleFunc("/health", controllers.Health)
	mux.HandleFunc("/", controllers.Index(search))
	return mux
}
