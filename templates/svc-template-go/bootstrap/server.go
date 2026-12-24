package bootstrap

import (
	"net/http"

	"app/config"
	"app/src/shared"
)

// Serve configures the shared services, binds the validated address and serves
// the routes.
func Serve(app config.App, search *shared.SearchService) error {
	shared.Configure(shared.NewServices(app.LogLevel))
	shared.Utility().Info("listening on " + app.Address() + " (log level " + app.LogLevel + ")")
	shared.Utility().Info("Meilisearch: " + enabled(search != nil))
	return http.ListenAndServe(app.Address(), Routes(app, search))
}

func enabled(value bool) string {
	if value {
		return "enabled"
	}
	return "disabled"
}
