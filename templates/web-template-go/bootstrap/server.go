package bootstrap

import (
	"net/http"

	"app/config"
	"app/src/shared"
)

// Serve configures the shared services, builds the routes and binds the
// validated address.
func Serve(app config.App, search *shared.SearchService, keycloak *shared.KeycloakService, cache *shared.Cache) error {
	shared.Configure(shared.NewServices(app.LogLevel))
	shared.Utility().Info("listening on " + app.Address() + " (log level " + app.LogLevel + ")")
	shared.Utility().Info("Meilisearch: " + enabled(search != nil))
	shared.Utility().Info("auth: " + enabled(keycloak != nil))
	handler, err := Routes(app, keycloak, cache)
	if err != nil {
		return err
	}
	return http.ListenAndServe(app.Address(), handler)
}

func enabled(value bool) string {
	if value {
		return "enabled"
	}
	return "disabled"
}
