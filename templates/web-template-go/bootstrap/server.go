package bootstrap

import (
	"net/http"

	"app/config"
	"app/src/shared"
)

// Services holds the optional and required runtime services built by
// commands.Serve.
type Services struct {
	Database  *shared.Database
	Redis     *shared.Redis
	Cache     *shared.Cache
	Search    *shared.SearchService
	Keycloak  *shared.KeycloakService
	Ldap      *shared.Ldap
	Storage   *shared.Storage
	RateLimit config.RateLimit
}

// Serve configures the shared services, builds the routes and binds the
// validated address.
func Serve(app config.App, services Services) error {
	shared.Configure(shared.NewServices(app.LogLevel))
	shared.Utility().Info("listening on " + app.Address() + " (log level " + app.LogLevel + ")")
	shared.Utility().Info("Meilisearch: " + enabled(services.Search != nil))
	shared.Utility().Info("auth: " + enabled(services.Keycloak != nil))
	shared.Utility().Info("LDAP: " + enabled(services.Ldap != nil))
	shared.Utility().Info("Redis: " + enabled(services.Redis != nil))
	handler, err := Routes(app, services)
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
