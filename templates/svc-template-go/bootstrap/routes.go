// Package bootstrap turns validated settings into a running server: Routes
// builds the handler table, Serve binds and serves it.
package bootstrap

import (
	"net/http"

	"app/config"
	"app/src/controllers"
	"app/src/middlewares"
	"app/src/shared"
)

// Routes registers the static file server, /health, /metrics and the API
// controllers. The optional Meilisearch client is passed to handlers that need
// it.
func Routes(app config.App, search *shared.SearchService, throttle config.RateLimit) http.Handler {
	mux := http.NewServeMux()
	mux.Handle("/static/", http.StripPrefix("/static/", http.FileServer(http.Dir("static"))))
	mux.HandleFunc("/health", controllers.Health)
	mux.HandleFunc("/metrics", controllers.Metrics)
	mux.HandleFunc("/", controllers.Index(search))

	limiter := shared.NewRateLimiter(throttle.Requests, throttle.Window, throttle.TrustedHops)
	var handler http.Handler = mux
	handler = middlewares.RateLimit(limiter)(handler)
	// Outermost so rate-limited and error responses are counted too.
	handler = middlewares.Metrics(handler)
	return handler
}
