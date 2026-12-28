package config

import (
	"net/url"
	"strings"
	"time"
)

// LdapBind holds the optional service-account credentials.
type LdapBind struct {
	DN       string
	Password string
}

// Ldap holds validated LDAP connection parameters.
type Ldap struct {
	URL      string
	StartTLS bool
	Timeout  time.Duration
	Bind     *LdapBind
	Insecure bool
}

// LoadLdap reads LDAP_*. It returns nil when LDAP_ENABLED is false.
func LoadLdap() (*Ldap, error) {
	enabled, err := Bool("LDAP_ENABLED", false)
	if err != nil {
		return nil, err
	}
	if !enabled {
		return nil, nil
	}
	rawURL := Setting("LDAP_URL")
	if rawURL == "" {
		return nil, invalid("LDAP_URL is required when LDAP_ENABLED is true")
	}
	parsed, err := url.Parse(rawURL)
	if err != nil || (parsed.Scheme != "ldap" && parsed.Scheme != "ldaps") || parsed.Host == "" ||
		parsed.User != nil || (parsed.Path != "" && parsed.Path != "/") ||
		parsed.RawQuery != "" || parsed.Fragment != "" || parsed.Port() == "0" {
		return nil, invalid("LDAP_URL must contain only an LDAP(S) host and optional nonzero port, without credentials")
	}
	startTLS, err := Bool("LDAP_STARTTLS", false)
	if err != nil {
		return nil, err
	}
	allowInsecure, err := Bool("LDAP_ALLOW_INSECURE", false)
	if err != nil {
		return nil, err
	}
	if parsed.Scheme == "ldaps" && startTLS {
		return nil, invalid("LDAP_STARTTLS requires an ldap:// URL, not ldaps://")
	}
	if parsed.Scheme == "ldap" && !startTLS && !allowInsecure {
		return nil, invalid("LDAP requires ldaps:// or LDAP_STARTTLS=true; set LDAP_ALLOW_INSECURE=true only for development")
	}
	dn := Setting("LDAP_BIND_DN")
	password := Setting("LDAP_BIND_PASSWORD")
	var bind *LdapBind
	if dn == "" && password == "" {
		bind = nil
	} else if dn != "" && password != "" {
		bind = &LdapBind{DN: dn, Password: password}
	} else {
		return nil, invalid("LDAP_BIND_DN and LDAP_BIND_PASSWORD must both be set or both be empty")
	}
	timeout := 10
	if value := Setting("LDAP_TIMEOUT_SECONDS"); value != "" {
		timeout, err = parsePositive(value)
		if err != nil || timeout < 1 || timeout > 3600 {
			return nil, invalid("LDAP_TIMEOUT_SECONDS must be from 1 to 3600")
		}
	}
	return &Ldap{
		URL:      rawURL,
		StartTLS: startTLS,
		Timeout:  time.Duration(timeout) * time.Second,
		Bind:     bind,
		Insecure: parsed.Scheme == "ldap" && !startTLS,
	}, nil
}

func parsePositive(value string) (int, error) {
	value = strings.TrimSpace(value)
	if value == "" {
		return 0, invalid("empty number")
	}
	result := 0
	for _, char := range value {
		if char < '0' || char > '9' {
			return 0, invalid("not a number")
		}
		result = result*10 + int(char-'0')
		if result > 1<<31 {
			return 0, invalid("out of range")
		}
	}
	return result, nil
}
