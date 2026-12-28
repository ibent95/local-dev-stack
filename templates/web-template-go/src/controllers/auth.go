package controllers

import (
	"encoding/json"
	"net/http"

	"app/src/shared"
)

// Auth holds the handlers for the optional Keycloak login flow.
type Auth struct {
	Keycloak *shared.KeycloakService
	Cache    *shared.Cache
}

type identity struct {
	Subject string   `json:"subject"`
	Name    string   `json:"name"`
	Roles   []string `json:"roles,omitempty"`
}

// Login redirects to Keycloak with PKCE and stores a short-lived flow cookie.
func (a Auth) Login(w http.ResponseWriter, r *http.Request) {
	redirect, err := a.Keycloak.Begin(a.Cache)
	if err != nil {
		writeAuthError(w, err)
		return
	}
	w.Header().Set("Cache-Control", "no-store")
	w.Header().Set("Referrer-Policy", "no-referrer")
	http.SetCookie(w, redirect.Cookie)
	http.Redirect(w, r, redirect.URL, http.StatusFound)
}

// Callback verifies state and PKCE, exchanges the code and starts a session.
func (a Auth) Callback(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Cache-Control", "no-store")
	w.Header().Set("Referrer-Policy", "no-referrer")
	query := r.URL.Query()
	if query.Get("error") != "" {
		writeAuthError(w, shared.ErrKeycloakRejected)
		return
	}
	if issuer := query.Get("iss"); issuer != "" && !a.Keycloak.MatchesIssuer(issuer) {
		writeAuthError(w, shared.ErrKeycloakFlow)
		return
	}
	if len(query["state"]) > 1 || len(query["code"]) > 1 {
		writeAuthError(w, shared.ErrKeycloakFlow)
		return
	}
	flowID := ""
	if flow, err := r.Cookie(a.Keycloak.FlowCookieName()); err == nil {
		flowID = flow.Value
	}
	previous := ""
	if cookie, err := r.Cookie(a.Keycloak.SessionCookieName()); err == nil {
		previous = cookie.Value
	}
	sessionCookie, err := a.Keycloak.Complete(a.Cache, flowID, query.Get("state"), query.Get("code"), previous)
	if err != nil {
		writeAuthError(w, err)
		return
	}
	http.SetCookie(w, sessionCookie)
	http.SetCookie(w, a.Keycloak.ClearFlowCookie())
	http.Redirect(w, r, "/", http.StatusSeeOther)
}

// Me returns the approved identity fields of the signed-in session.
func (a Auth) Me(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Cache-Control", "no-store")
	session, err := shared.OptionalSession(r, a.Keycloak, a.Cache)
	if err != nil {
		writeAuthError(w, err)
		return
	}
	if session == nil {
		w.WriteHeader(http.StatusUnauthorized)
		return
	}
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	_ = json.NewEncoder(w).Encode(identity{
		Subject: session.Subject,
		Name:    session.Name,
		Roles:   session.Roles,
	})
}

// Logout deletes the local session and redirects to the provider logout URL.
func (a Auth) Logout(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Cache-Control", "no-store")
	w.Header().Set("Referrer-Policy", "no-referrer")
	if err := r.ParseForm(); err != nil {
		http.Error(w, http.StatusText(http.StatusBadRequest), http.StatusBadRequest)
		return
	}
	cookie, err := r.Cookie(a.Keycloak.SessionCookieName())
	if err != nil {
		w.WriteHeader(http.StatusUnauthorized)
		return
	}
	logoutURL, err := a.Keycloak.Logout(a.Cache, cookie.Value, r.PostFormValue("token"))
	if err != nil {
		writeAuthError(w, err)
		return
	}
	if logoutURL == nil {
		w.WriteHeader(http.StatusForbidden)
		return
	}
	http.SetCookie(w, a.Keycloak.ClearSessionCookie())
	http.Redirect(w, r, logoutURL.String(), http.StatusSeeOther)
}

func writeAuthError(w http.ResponseWriter, err error) {
	status := shared.AuthStatus(err)
	if status >= 500 {
		shared.Utility().LogError("auth error: %v", err)
	}
	w.Header().Set("Cache-Control", "no-store")
	http.Error(w, http.StatusText(status), status)
}
