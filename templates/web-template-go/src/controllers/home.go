package controllers

import (
	"html/template"
	"log"
	"net/http"
	"os"

	"app/src/shared"
)

type homeData struct {
	Host        string
	AuthEnabled bool
	SignedIn    bool
	IsAdmin     bool
	UserName    string
	LogoutToken string
}

// Home renders templates/index.html with the container hostname and the
// optional signed-in identity.
func Home(page *template.Template, keycloak *shared.KeycloakService, cache *shared.Cache) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		host, _ := os.Hostname()
		auth, err := shared.AuthContextFor(r, keycloak, cache)
		if err != nil {
			writeAuthError(w, err)
			return
		}
		nav := auth.Nav()
		if keycloak != nil {
			w.Header().Set("Cache-Control", "no-store")
		}
		w.Header().Set("Content-Type", "text/html; charset=utf-8")
		data := homeData{
			Host:        host,
			AuthEnabled: nav.AuthEnabled,
			SignedIn:    nav.SignedIn,
			IsAdmin:     nav.IsAdmin,
			UserName:    nav.UserName,
			LogoutToken: nav.LogoutToken,
		}
		if err := page.Execute(w, data); err != nil {
			log.Printf("render index: %v", err)
		}
	}
}
