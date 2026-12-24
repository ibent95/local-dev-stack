package shared

import (
	"errors"
	"net/http"
)

// AuthError carries the HTTP status a handler should return.
type AuthError struct {
	Status  int
	Message string
}

func (e *AuthError) Error() string {
	return e.Message
}

// AuthStatus maps session and Keycloak errors to an HTTP status code.
func AuthStatus(err error) int {
	var authErr *AuthError
	if errors.As(err, &authErr) {
		return authErr.Status
	}
	switch {
	case errors.Is(err, ErrKeycloakFlow):
		return http.StatusBadRequest
	case errors.Is(err, ErrKeycloakRejected):
		return http.StatusUnauthorized
	case errors.Is(err, ErrKeycloakUnavailable):
		return http.StatusServiceUnavailable
	default:
		return http.StatusInternalServerError
	}
}

// OptionalSession loads the Keycloak session from the session cookie. Without
// Keycloak every request is anonymous.
func OptionalSession(r *http.Request, keycloak *KeycloakService, cache *Cache) (*UserSession, error) {
	if keycloak == nil {
		return nil, nil
	}
	cookie, err := r.Cookie(keycloak.SessionCookieName())
	if err != nil {
		return nil, nil
	}
	return keycloak.Session(cache, cookie.Value)
}

// RequireSession requires a signed-in session: 404 when auth is disabled, 401
// when anonymous.
func RequireSession(r *http.Request, keycloak *KeycloakService, cache *Cache) (*UserSession, error) {
	if keycloak == nil {
		return nil, &AuthError{Status: http.StatusNotFound, Message: "auth is disabled"}
	}
	session, err := OptionalSession(r, keycloak, cache)
	if err != nil {
		return nil, err
	}
	if session == nil {
		return nil, &AuthError{Status: http.StatusUnauthorized, Message: "login required"}
	}
	return session, nil
}

// RequireRole requires a session carrying the realm role: 401 when anonymous,
// 403 when the role is missing.
func RequireRole(r *http.Request, keycloak *KeycloakService, cache *Cache, role string) (*UserSession, error) {
	session, err := RequireSession(r, keycloak, cache)
	if err != nil {
		return nil, err
	}
	if !session.HasRole(role) {
		return nil, &AuthError{Status: http.StatusForbidden, Message: role + " role required"}
	}
	return session, nil
}

// NavAuth is the page chrome derived from the current session.
type NavAuth struct {
	IsAdmin     bool
	SignedIn    bool
	AuthEnabled bool
	UserName    string
	LogoutToken string
}

// NavFromSession builds NavAuth from an optional session.
func NavFromSession(session *UserSession) NavAuth {
	if session == nil {
		return NavAuth{}
	}
	return NavAuth{
		IsAdmin:     session.HasRole("admin"),
		SignedIn:    true,
		AuthEnabled: true,
		UserName:    session.Name,
		LogoutToken: session.LogoutToken,
	}
}

// AuthContext is the resolved authentication for the current request.
type AuthContext struct {
	KeycloakEnabled bool
	Session         *UserSession
}

// IsAdmin reports whether the session carries the admin realm role.
func (c AuthContext) IsAdmin() bool {
	return c.Session != nil && c.Session.HasRole("admin")
}

// Nav returns the page chrome state for the current request.
func (c AuthContext) Nav() NavAuth {
	nav := NavFromSession(c.Session)
	// Anonymous public pages still offer a login link when Keycloak is on.
	nav.AuthEnabled = c.KeycloakEnabled
	return nav
}

// AuthContextFor resolves the page chrome state for any page. Without
// Keycloak every request is anonymous.
func AuthContextFor(r *http.Request, keycloak *KeycloakService, cache *Cache) (AuthContext, error) {
	session, err := OptionalSession(r, keycloak, cache)
	if err != nil {
		return AuthContext{}, err
	}
	return AuthContext{KeycloakEnabled: keycloak != nil, Session: session}, nil
}

// AdminPageAuth is the result of guarding an admin HTML page.
type AdminPageAuth struct {
	Session  *UserSession
	Redirect bool
}

// RequireAdminPage guards an admin page: anonymous visitors redirect to the
// login route, non-admins get 403, and disabled auth stays 404.
func RequireAdminPage(r *http.Request, keycloak *KeycloakService, cache *Cache) (*AdminPageAuth, error) {
	if keycloak == nil {
		return nil, &AuthError{Status: http.StatusNotFound, Message: "auth is disabled"}
	}
	session, err := OptionalSession(r, keycloak, cache)
	if err != nil {
		return nil, err
	}
	if session == nil {
		return &AdminPageAuth{Redirect: true}, nil
	}
	if !session.HasRole("admin") {
		return nil, &AuthError{Status: http.StatusForbidden, Message: "admin role required"}
	}
	return &AdminPageAuth{Session: session}, nil
}
