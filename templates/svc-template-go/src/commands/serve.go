// Package commands is the composition root: read config, then hand it to
// bootstrap.
package commands

import (
	"app/bootstrap"
	"app/config"
)

// Serve validates the settings and serves the API.
func Serve() error {
	app, err := config.LoadApp()
	if err != nil {
		return err
	}
	if _, err := config.LoadDatabase(); err != nil {
		return err
	}
	throttle, err := config.LoadRateLimit()
	if err != nil {
		return err
	}
	search, err := bootstrap.ConfigureSearch()
	if err != nil {
		return err
	}
	return bootstrap.Serve(app, search, throttle)
}
