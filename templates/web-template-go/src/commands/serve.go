// Package commands is the composition root: read config, then hand it to
// bootstrap.
package commands

import (
	"app/bootstrap"
	"app/config"
	"app/src/shared"
)

// Serve validates the settings, builds the optional services and serves the
// web app.
func Serve() error {
	app, err := config.LoadApp()
	if err != nil {
		return err
	}
	if _, err := config.LoadDatabase(); err != nil {
		return err
	}
	cacheCfg, err := config.LoadCache()
	if err != nil {
		return err
	}
	authCfg, err := config.LoadAuth()
	if err != nil {
		return err
	}
	search, err := bootstrap.ConfigureSearch()
	if err != nil {
		return err
	}
	cache, err := bootstrap.ConfigureCache(cacheCfg)
	if err != nil {
		return err
	}
	var keycloak *shared.KeycloakService
	if authCfg.Enabled {
		keycloakCfg, err := config.LoadKeycloak()
		if err != nil {
			return err
		}
		keycloak, err = bootstrap.ConfigureKeycloak(keycloakCfg)
		if err != nil {
			return err
		}
	}
	return bootstrap.Serve(app, search, keycloak, cache)
}
