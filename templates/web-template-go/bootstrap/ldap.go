package bootstrap

import (
	"app/config"
	"app/src/shared"
)

// ConfigureLdap connects and binds the optional LDAP directory at startup. A
// failed probe stops startup.
func ConfigureLdap(cfg *config.Ldap) (*shared.Ldap, error) {
	if cfg == nil {
		return nil, nil
	}
	if cfg.Insecure {
		shared.Utility().Warn("LDAP is using an explicitly allowed plaintext connection")
	}
	service := shared.NewLdap(*cfg)
	if err := service.Probe(); err != nil {
		return nil, err
	}
	return service, nil
}
