package config

import (
	"net/url"
	"strconv"
	"strings"
	"time"
)

// Keycloak holds a validated OIDC client configuration.
type Keycloak struct {
	Issuer                string
	InternalIssuer        string
	ClientID              string
	ClientSecret          string
	RedirectURI           string
	PostLogoutRedirectURI string
	AllowInsecureHTTP     bool
	SessionTTL            time.Duration
	Timeout               time.Duration
}

// LoadKeycloak reads and validates KEYCLOAK_* for AUTH_DRIVER=keycloak.
func LoadKeycloak() (Keycloak, error) {
	allowHTTP, err := Bool("KEYCLOAK_ALLOW_INSECURE_HTTP", false)
	if err != nil {
		return Keycloak{}, err
	}
	issuerRaw := Setting("KEYCLOAK_ISSUER")
	if issuerRaw == "" {
		return Keycloak{}, invalid("KEYCLOAK_ISSUER is required for AUTH_DRIVER=keycloak")
	}
	issuer, err := keycloakEndpoint(issuerRaw, "KEYCLOAK_ISSUER", allowHTTP)
	if err != nil {
		return Keycloak{}, err
	}
	internal := issuer
	if value := Setting("KEYCLOAK_INTERNAL_ISSUER"); value != "" {
		internal, err = keycloakEndpoint(value, "KEYCLOAK_INTERNAL_ISSUER", allowHTTP)
		if err != nil {
			return Keycloak{}, err
		}
	}
	for name, value := range map[string]string{"KEYCLOAK_ISSUER": issuer, "KEYCLOAK_INTERNAL_ISSUER": internal} {
		parsed, _ := url.Parse(value)
		if parsed.Path == "/" || strings.HasSuffix(parsed.Path, "/") {
			return Keycloak{}, invalid("%s must be a realm issuer without a trailing slash", name)
		}
	}
	clientID := Setting("KEYCLOAK_CLIENT_ID")
	if clientID == "" {
		return Keycloak{}, invalid("KEYCLOAK_CLIENT_ID is required for AUTH_DRIVER=keycloak")
	}
	if len(clientID) > 256 {
		return Keycloak{}, invalid("KEYCLOAK_CLIENT_ID must be nonempty and at most 256 bytes")
	}
	clientSecret := Setting("KEYCLOAK_CLIENT_SECRET")
	redirectRaw := Setting("KEYCLOAK_REDIRECT_URI")
	if redirectRaw == "" {
		return Keycloak{}, invalid("KEYCLOAK_REDIRECT_URI is required for AUTH_DRIVER=keycloak")
	}
	redirectURI, err := keycloakEndpoint(redirectRaw, "KEYCLOAK_REDIRECT_URI", allowHTTP)
	if err != nil {
		return Keycloak{}, err
	}
	redirect, _ := url.Parse(redirectURI)
	if redirect.Path != "/auth/callback" {
		return Keycloak{}, invalid("KEYCLOAK_REDIRECT_URI must end in /auth/callback")
	}
	postLogout := redirect.Scheme + "://" + redirect.Host + "/"
	if value := Setting("KEYCLOAK_POST_LOGOUT_REDIRECT_URI"); value != "" {
		postLogout, err = keycloakEndpoint(value, "KEYCLOAK_POST_LOGOUT_REDIRECT_URI", allowHTTP)
		if err != nil {
			return Keycloak{}, err
		}
	}
	logout, _ := url.Parse(postLogout)
	if logout.Scheme != redirect.Scheme || logout.Host != redirect.Host {
		return Keycloak{}, invalid("KEYCLOAK_POST_LOGOUT_REDIRECT_URI must have the callback's origin")
	}
	sessionTTL, err := keycloakSeconds("KEYCLOAK_SESSION_TTL_SECONDS", 3600, 60, 86400)
	if err != nil {
		return Keycloak{}, err
	}
	timeout, err := keycloakSeconds("KEYCLOAK_TIMEOUT_SECONDS", 10, 1, 60)
	if err != nil {
		return Keycloak{}, err
	}
	return Keycloak{
		Issuer:                issuer,
		InternalIssuer:        internal,
		ClientID:              clientID,
		ClientSecret:          clientSecret,
		RedirectURI:           redirectURI,
		PostLogoutRedirectURI: postLogout,
		AllowInsecureHTTP:     allowHTTP,
		SessionTTL:            sessionTTL,
		Timeout:               timeout,
	}, nil
}

func keycloakEndpoint(value, name string, allowHTTP bool) (string, error) {
	parsed, err := url.Parse(value)
	if err != nil || parsed.Host == "" || (parsed.Scheme != "https" && parsed.Scheme != "http") ||
		parsed.User != nil || parsed.RawQuery != "" || parsed.Fragment != "" || parsed.Port() == "0" {
		return "", invalid("%s must be a URL without credentials, query, or fragment", name)
	}
	if parsed.Scheme == "http" && !allowHTTP {
		return "", invalid("Keycloak HTTP requires KEYCLOAK_ALLOW_INSECURE_HTTP=true for development")
	}
	return value, nil
}

func keycloakSeconds(name string, fallback, min, max int) (time.Duration, error) {
	value := Setting(name)
	if value == "" {
		return time.Duration(fallback) * time.Second, nil
	}
	seconds, err := strconv.Atoi(value)
	if err != nil || seconds < min || seconds > max {
		return 0, invalid("%s must be from %d to %d", name, min, max)
	}
	return time.Duration(seconds) * time.Second, nil
}
