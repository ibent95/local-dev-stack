package config

import "strings"

// Auth holds the optional authentication selection.
type Auth struct {
	Enabled bool
	Driver  string
}

// LoadAuth reads AUTH_ENABLED and AUTH_DRIVER. Authentication is off by
// default; the Go web template ships the keycloak driver.
func LoadAuth() (Auth, error) {
	enabled, err := Bool("AUTH_ENABLED", false)
	if err != nil {
		return Auth{}, err
	}
	if !enabled {
		return Auth{}, nil
	}
	driver := strings.ToLower(Setting("AUTH_DRIVER"))
	if driver == "" {
		driver = "keycloak"
	}
	if driver != "keycloak" {
		return Auth{}, invalid("AUTH_DRIVER must be keycloak, got %q", driver)
	}
	return Auth{Enabled: true, Driver: "keycloak"}, nil
}
