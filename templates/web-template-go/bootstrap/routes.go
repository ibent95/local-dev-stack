// Package bootstrap turns validated settings into a running server: Routes
// builds the handler table, Serve binds and serves it.
package bootstrap

import (
	"html/template"
	"net/http"

	"app/config"
	"app/src/controllers"
	"app/src/middlewares"
	"app/src/shared"
)

// Routes registers the static file server, /health, /metrics, the optional
// auth routes and the page controllers. Templates are parsed from
// templates/index.html at startup.
func Routes(app config.App, services Services) (http.Handler, error) {
	page, err := template.ParseFiles("templates/index.html")
	if err != nil {
		return nil, err
	}

	mux := http.NewServeMux()
	mux.Handle("/static/", http.StripPrefix("/static/", http.FileServer(http.Dir("static"))))
	mux.HandleFunc("/health", controllers.Health(services.Database))
	mux.HandleFunc("/metrics", controllers.Metrics)
	if services.Keycloak != nil && services.Cache != nil {
		auth := controllers.Auth{Keycloak: services.Keycloak, Cache: services.Cache}
		mux.HandleFunc("GET /auth/login", auth.Login)
		mux.HandleFunc("GET /auth/callback", auth.Callback)
		mux.HandleFunc("GET /auth/me", auth.Me)
		mux.HandleFunc("POST /auth/logout", auth.Logout)
	}
	mux.HandleFunc("/", controllers.Home(page, services.Keycloak, services.Cache))

	limiter := shared.NewRateLimiter(services.RateLimit.Requests, services.RateLimit.Window, services.RateLimit.TrustedHops)
	var handler http.Handler = mux
	handler = middlewares.RateLimit(limiter)(handler)
	// Outermost so rate-limited and error responses are counted too.
	handler = middlewares.Metrics(handler)
	return handler, nil
}
