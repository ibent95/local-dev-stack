package bootstrap

import (
	"app/config"
	"app/src/shared"
)

// ConfigureKeycloak discovers the provider using validated KEYCLOAK_* settings.
func ConfigureKeycloak(cfg config.Keycloak) (*shared.KeycloakService, error) {
	if cfg.AllowInsecureHTTP {
		shared.Utility().Warn("Keycloak HTTP is explicitly allowed; use it only on a trusted development network")
	}
	return shared.NewKeycloak(cfg)
}
