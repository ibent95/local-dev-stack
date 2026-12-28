package shared

import (
	"crypto"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"errors"
	"math/big"
	"net/http"
	"net/http/httptest"
	"net/url"
	"strings"
	"sync"
	"testing"
	"time"

	"app/config"
)

const testIssuer = "http://issuer.test/realms/test"

type mockProvider struct {
	server *httptest.Server
	key    *rsa.PrivateKey
	mu     sync.Mutex
	nonce  string
	chall  string
	tamper bool
}

func newMockProvider(t *testing.T) *mockProvider {
	t.Helper()
	key, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		t.Fatalf("generate key: %v", err)
	}
	provider := &mockProvider{key: key}
	mux := http.NewServeMux()
	mux.HandleFunc("/realms/test/.well-known/openid-configuration", func(w http.ResponseWriter, r *http.Request) {
		_ = json.NewEncoder(w).Encode(map[string]any{
			"issuer":                                testIssuer,
			"authorization_endpoint":                testIssuer + "/protocol/openid-connect/auth",
			"token_endpoint":                        testIssuer + "/protocol/openid-connect/token",
			"jwks_uri":                              testIssuer + "/protocol/openid-connect/certs",
			"response_types_supported":              []string{"code"},
			"subject_types_supported":               []string{"public"},
			"id_token_signing_alg_values_supported": []string{"RS256"},
		})
	})
	mux.HandleFunc("/realms/test/protocol/openid-connect/certs", func(w http.ResponseWriter, r *http.Request) {
		e := big.NewInt(int64(key.PublicKey.E)).Bytes()
		_ = json.NewEncoder(w).Encode(map[string]any{
			"keys": []map[string]string{{
				"kty": "RSA",
				"kid": "k1",
				"alg": "RS256",
				"use": "sig",
				"n":   base64.RawURLEncoding.EncodeToString(key.PublicKey.N.Bytes()),
				"e":   base64.RawURLEncoding.EncodeToString(e),
			}},
		})
	})
	mux.HandleFunc("/realms/test/protocol/openid-connect/token", func(w http.ResponseWriter, r *http.Request) {
		if err := r.ParseForm(); err != nil {
			http.Error(w, "bad form", http.StatusBadRequest)
			return
		}
		verifier := r.PostFormValue("code_verifier")
		sum := sha256.Sum256([]byte(verifier))
		challenge := base64.RawURLEncoding.EncodeToString(sum[:])
		provider.mu.Lock()
		nonce := provider.nonce
		expectedChallenge := provider.chall
		tamper := provider.tamper
		provider.mu.Unlock()
		if tamper {
			nonce = "tampered-nonce"
		}
		valid := r.PostFormValue("grant_type") == "authorization_code" &&
			r.PostFormValue("code") == "test-code" &&
			r.PostFormValue("redirect_uri") == "http://app.test/auth/callback" &&
			r.PostFormValue("client_id") == "test-web" &&
			len(verifier) >= 43 && challenge == expectedChallenge
		if !valid {
			w.Header().Set("Content-Type", "application/json")
			w.WriteHeader(http.StatusBadRequest)
			_, _ = w.Write([]byte(`{"error":"invalid_grant"}`))
			return
		}
		now := time.Now().Unix()
		idToken := signTestToken(t, key, map[string]any{"alg": "RS256", "typ": "JWT", "kid": "k1"}, map[string]any{
			"iss": testIssuer, "sub": "user-123", "aud": "test-web",
			"exp": now + 300, "iat": now, "nonce": nonce, "azp": "test-web",
			"preferred_username": "<Ada>",
		})
		accessToken := signTestToken(t, key, map[string]any{"alg": "RS256", "typ": "JWT", "kid": "k1"}, map[string]any{
			"iss": testIssuer, "sub": "user-123",
			"realm_access": map[string]any{"roles": []any{"admin", "developer", "admin", 42}},
		})
		w.Header().Set("Content-Type", "application/json")
		_ = json.NewEncoder(w).Encode(map[string]any{
			"access_token": accessToken, "id_token": idToken, "token_type": "Bearer", "expires_in": 300,
		})
	})
	provider.server = httptest.NewServer(mux)
	return provider
}

func signTestToken(t *testing.T, key *rsa.PrivateKey, header, claims map[string]any) string {
	t.Helper()
	headerJSON, _ := json.Marshal(header)
	claimsJSON, _ := json.Marshal(claims)
	input := base64.RawURLEncoding.EncodeToString(headerJSON) + "." +
		base64.RawURLEncoding.EncodeToString(claimsJSON)
	digest := sha256.Sum256([]byte(input))
	signature, err := rsa.SignPKCS1v15(rand.Reader, key, crypto.SHA256, digest[:])
	if err != nil {
		t.Fatalf("sign token: %v", err)
	}
	return input + "." + base64.RawURLEncoding.EncodeToString(signature)
}

func (p *mockProvider) expect(nonce, challenge string, tamper bool) {
	p.mu.Lock()
	defer p.mu.Unlock()
	p.nonce = nonce
	p.chall = challenge
	p.tamper = tamper
}

func (p *mockProvider) config() config.Keycloak {
	return config.Keycloak{
		Issuer:                testIssuer,
		InternalIssuer:        p.server.URL + "/realms/test",
		ClientID:              "test-web",
		RedirectURI:           "http://app.test/auth/callback",
		PostLogoutRedirectURI: "http://app.test/",
		SessionTTL:            time.Minute,
		Timeout:               5 * time.Second,
	}
}

func TestKeycloakLoginFlowAndLogout(t *testing.T) {
	provider := newMockProvider(t)
	defer provider.server.Close()
	cache, err := NewFileCache(t.TempDir(), "test")
	if err != nil {
		t.Fatalf("NewFileCache: %v", err)
	}
	keycloak, err := NewKeycloak(provider.config())
	if err != nil {
		t.Fatalf("NewKeycloak: %v", err)
	}

	login, err := keycloak.Begin(cache)
	if err != nil {
		t.Fatalf("Begin: %v", err)
	}
	parsed, err := url.Parse(login.URL)
	if err != nil || parsed.Scheme+"://"+parsed.Host+parsed.Path != testIssuer+"/protocol/openid-connect/auth" {
		t.Fatalf("unexpected login URL: %s", login.URL)
	}
	query := parsed.Query()
	if query.Get("code_challenge_method") != "S256" || query.Get("client_id") != "test-web" || query.Get("state") == "" {
		t.Fatalf("unexpected login query: %v", query)
	}
	if !login.Cookie.HttpOnly || login.Cookie.SameSite != http.SameSiteLaxMode || login.Cookie.Path != "/auth/callback" {
		t.Fatalf("unexpected flow cookie: %+v", login.Cookie)
	}
	provider.expect(query.Get("nonce"), query.Get("code_challenge"), false)

	if _, err := keycloak.Complete(cache, login.Cookie.Value, "wrong-state", "test-code", ""); !errors.Is(err, ErrKeycloakFlow) {
		t.Fatalf("wrong state should fail with flow error, got %v", err)
	}
	sessionCookie, err := keycloak.Complete(cache, login.Cookie.Value, query.Get("state"), "test-code", "")
	if err != nil {
		t.Fatalf("Complete: %v", err)
	}
	if sessionCookie.Name != sessionCookieName || !sessionCookie.HttpOnly || sessionCookie.SameSite != http.SameSiteLaxMode || sessionCookie.Path != "/" {
		t.Fatalf("unexpected session cookie: %+v", sessionCookie)
	}
	if _, err := keycloak.Complete(cache, login.Cookie.Value, query.Get("state"), "test-code", ""); !errors.Is(err, ErrKeycloakFlow) {
		t.Fatalf("reused flow should fail, got %v", err)
	}
	session, err := keycloak.Session(cache, sessionCookie.Value)
	if err != nil || session == nil {
		t.Fatalf("Session: %v", err)
	}
	if session.Subject != "user-123" || session.Name != "<Ada>" || len(session.Roles) != 2 || !session.HasRole("admin") {
		t.Fatalf("unexpected session: %+v", session)
	}

	login2, err := keycloak.Begin(cache)
	if err != nil {
		t.Fatalf("Begin second flow: %v", err)
	}
	parsed2, _ := url.Parse(login2.URL)
	query2 := parsed2.Query()
	provider.expect(query2.Get("nonce"), query2.Get("code_challenge"), true)
	if _, err := keycloak.Complete(cache, login2.Cookie.Value, query2.Get("state"), "test-code", ""); !errors.Is(err, ErrKeycloakRejected) {
		t.Fatalf("tampered nonce should be rejected, got %v", err)
	}

	if logoutURL, err := keycloak.Logout(cache, sessionCookie.Value, "wrong"); err != nil || logoutURL != nil {
		t.Fatalf("wrong logout token should return nil URL: %v %v", logoutURL, err)
	}
	logoutURL, err := keycloak.Logout(cache, sessionCookie.Value, session.LogoutToken)
	if err != nil || logoutURL == nil {
		t.Fatalf("Logout: %v %v", logoutURL, err)
	}
	if logoutURL.Path != "/realms/test/protocol/openid-connect/logout" ||
		logoutURL.Query().Get("client_id") != "test-web" ||
		logoutURL.Query().Get("post_logout_redirect_uri") != "http://app.test/" {
		t.Fatalf("unexpected logout URL: %s", logoutURL.String())
	}
	if session, _ := keycloak.Session(cache, sessionCookie.Value); session != nil {
		t.Fatal("session should be deleted after logout")
	}
}

func TestSessionHelpers(t *testing.T) {
	cache, err := NewFileCache(t.TempDir(), "test")
	if err != nil {
		t.Fatalf("NewFileCache: %v", err)
	}
	request := httptest.NewRequest(http.MethodGet, "/", nil)
	if _, err := RequireSession(request, nil, cache); AuthStatus(err) != http.StatusNotFound {
		t.Fatalf("disabled auth should be 404, got %v", err)
	}
	if _, err := RequireAdminPage(request, nil, cache); AuthStatus(err) != http.StatusNotFound {
		t.Fatalf("disabled admin page should be 404, got %v", err)
	}

	keycloak := &KeycloakService{cfg: config.Keycloak{ClientID: "web"}, issuer: testIssuer}
	store := func(id string, session UserSession) {
		data, _ := json.Marshal(session)
		if err := cache.Set(keycloak.key("session", id), data, time.Minute); err != nil {
			t.Fatalf("store session: %v", err)
		}
	}
	adminID := strings.Repeat("a", 43)
	viewerID := strings.Repeat("b", 43)
	store(adminID, UserSession{Subject: "s1", Name: "Ada", LogoutToken: "token-1", Roles: []string{"admin"}})
	store(viewerID, UserSession{Subject: "s2", Name: "Bob", LogoutToken: "token-2", Roles: []string{"viewer"}})

	adminRequest := httptest.NewRequest(http.MethodGet, "/", nil)
	adminRequest.AddCookie(&http.Cookie{Name: sessionCookieName, Value: adminID})
	viewerRequest := httptest.NewRequest(http.MethodGet, "/", nil)
	viewerRequest.AddCookie(&http.Cookie{Name: sessionCookieName, Value: viewerID})

	if _, err := RequireRole(adminRequest, keycloak, cache, "admin"); err != nil {
		t.Fatalf("admin role should pass: %v", err)
	}
	if _, err := RequireRole(viewerRequest, keycloak, cache, "admin"); AuthStatus(err) != http.StatusForbidden {
		t.Fatalf("missing role should be 403, got %v", err)
	}
	if _, err := RequireSession(request, keycloak, cache); AuthStatus(err) != http.StatusUnauthorized {
		t.Fatalf("anonymous should be 401, got %v", err)
	}

	context, err := AuthContextFor(adminRequest, keycloak, cache)
	if err != nil || !context.KeycloakEnabled || !context.IsAdmin() {
		t.Fatalf("unexpected auth context: %+v %v", context, err)
	}
	nav := context.Nav()
	if !nav.SignedIn || !nav.AuthEnabled || !nav.IsAdmin || nav.UserName != "Ada" || nav.LogoutToken != "token-1" {
		t.Fatalf("unexpected nav: %+v", nav)
	}
	anonymousContext, err := AuthContextFor(request, keycloak, cache)
	if err != nil || anonymousContext.IsAdmin() || anonymousContext.Session != nil {
		t.Fatalf("unexpected anonymous context: %+v %v", anonymousContext, err)
	}
	if nav := anonymousContext.Nav(); !nav.AuthEnabled || nav.SignedIn {
		t.Fatalf("anonymous nav should only offer login: %+v", nav)
	}

	auth, err := RequireAdminPage(adminRequest, keycloak, cache)
	if err != nil || auth.Redirect || auth.Session == nil {
		t.Fatalf("admin page should pass: %+v %v", auth, err)
	}
	auth, err = RequireAdminPage(request, keycloak, cache)
	if err != nil || !auth.Redirect || auth.Session != nil {
		t.Fatalf("anonymous page should redirect: %+v %v", auth, err)
	}
	if _, err := RequireAdminPage(viewerRequest, keycloak, cache); AuthStatus(err) != http.StatusForbidden {
		t.Fatalf("non-admin page should be 403, got %v", err)
	}
}
