// Package bootstrap turns validated settings into a running server: Routes
// builds the handler table, Serve binds and serves it.
package bootstrap

import (
	"html/template"
	"net/http"

	"app/config"
	"app/src/controllers"
	"app/src/shared"
)

// Routes registers the static file server, /health, the optional auth routes
// and the page controllers. Templates are parsed from templates/index.html at
// startup.
func Routes(app config.App, keycloak *shared.KeycloakService, cache *shared.Cache) (http.Handler, error) {
	page, err := template.ParseFiles("templates/index.html")
	if err != nil {
		return nil, err
	}

	mux := http.NewServeMux()
	mux.Handle("/static/", http.StripPrefix("/static/", http.FileServer(http.Dir("static"))))
	mux.HandleFunc("/health", controllers.Health)
	if keycloak != nil {
		auth := controllers.Auth{Keycloak: keycloak, Cache: cache}
		mux.HandleFunc("GET /auth/login", auth.Login)
		mux.HandleFunc("GET /auth/callback", auth.Callback)
		mux.HandleFunc("GET /auth/me", auth.Me)
		mux.HandleFunc("POST /auth/logout", auth.Logout)
	}
	mux.HandleFunc("/", controllers.Home(page, keycloak, cache))
	return mux, nil
}
