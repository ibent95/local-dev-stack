// Package commands is the composition root: read config, then hand it to
// bootstrap.
package commands

import (
	"app/bootstrap"
	"app/config"
	"app/src/shared"
)

// Serve validates the settings, builds the services and serves the web app.
func Serve() error {
	app, err := config.LoadApp()
	if err != nil {
		return err
	}
	databaseCfg, err := config.LoadDatabase()
	if err != nil {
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
	redisCfg, err := config.LoadRedis(cacheCfg.Driver == "redis")
	if err != nil {
		return err
	}
	ldapCfg, err := config.LoadLdap()
	if err != nil {
		return err
	}
	storageCfg, err := config.LoadStorage()
	if err != nil {
		return err
	}
	throttle, err := config.LoadRateLimit()
	if err != nil {
		return err
	}

	shared.Configure(shared.NewServices(app.LogLevel))
	database, err := bootstrap.ConfigureDatabase(databaseCfg)
	if err != nil {
		return err
	}
	defer database.Close()
	redis, err := bootstrap.ConfigureRedis(redisCfg)
	if err != nil {
		return err
	}
	if redis != nil {
		defer redis.Close()
	}
	cache, err := bootstrap.ConfigureCache(cacheCfg, database, redis)
	if err != nil {
		return err
	}
	search, err := bootstrap.ConfigureSearch()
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
	ldap, err := bootstrap.ConfigureLdap(ldapCfg)
	if err != nil {
		return err
	}
	storage, err := bootstrap.ConfigureStorage(storageCfg)
	if err != nil {
		return err
	}
	return bootstrap.Serve(app, bootstrap.Services{
		Database:  database,
		Redis:     redis,
		Cache:     cache,
		Search:    search,
		Keycloak:  keycloak,
		Ldap:      ldap,
		Storage:   storage,
		RateLimit: throttle,
	})
}
