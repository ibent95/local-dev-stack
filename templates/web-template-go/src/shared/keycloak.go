package shared

import (
	"context"
	"crypto"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math/big"
	"net/http"
	"net/url"
	"strings"
	"time"

	"app/config"
)

const (
	flowCookieName    = "lds_keycloak_flow"
	sessionCookieName = "lds_keycloak_session"
	flowTTL           = 300 * time.Second
	maxProviderBody   = 1 << 20
)

// Keycloak errors mirror the Rust template's KeycloakError variants.
var (
	ErrKeycloakFlow           = errors.New("invalid or expired Keycloak login transaction")
	ErrKeycloakRejected       = errors.New("Keycloak authentication was rejected")
	ErrKeycloakUnavailable    = errors.New("Keycloak is unavailable or its OIDC configuration is invalid")
	ErrKeycloakInvalidSession = errors.New("invalid Keycloak session data")
)

// UserSession is the opaque server-side session saved in the cache.
type UserSession struct {
	Subject     string   `json:"subject"`
	Name        string   `json:"name"`
	LogoutToken string   `json:"logout_token"`
	Roles       []string `json:"roles,omitempty"`
}

// HasRole reports whether the session carries one realm role.
func (s *UserSession) HasRole(role string) bool {
	for _, value := range s.Roles {
		if value == role {
			return true
		}
	}
	return false
}

// LoginRedirect is the provider URL plus the short-lived flow cookie.
type LoginRedirect struct {
	URL    string
	Cookie *http.Cookie
}

type loginFlow struct {
	State    string `json:"state"`
	Nonce    string `json:"nonce"`
	Verifier string `json:"verifier"`
}

type oidcMetadata struct {
	Issuer                string   `json:"issuer"`
	AuthorizationEndpoint string   `json:"authorization_endpoint"`
	TokenEndpoint         string   `json:"token_endpoint"`
	JWKSURI               string   `json:"jwks_uri"`
	IDTokenAlgs           []string `json:"id_token_signing_alg_values_supported"`
}

type idTokenClaims struct {
	Issuer            string          `json:"iss"`
	Subject           string          `json:"sub"`
	Audience          json.RawMessage `json:"aud"`
	Expiry            int64           `json:"exp"`
	IssuedAt          int64           `json:"iat"`
	Nonce             string          `json:"nonce"`
	AuthorizedParty   string          `json:"azp"`
	PreferredUsername string          `json:"preferred_username"`
}

// KeycloakService runs the OIDC authorization-code + PKCE flow against
// Keycloak. Backchannel calls use the optional internal issuer while tokens
// keep the public issuer.
type KeycloakService struct {
	cfg            config.Keycloak
	http           *http.Client
	issuer         string
	internalIssuer string
	authEndpoint   string
	tokenEndpoint  string
	jwksEndpoint   string
}

// NewKeycloak discovers the provider metadata. Discovery or key lookup
// failures stop startup.
func NewKeycloak(cfg config.Keycloak) (*KeycloakService, error) {
	client := &http.Client{
		Timeout: cfg.Timeout,
		CheckRedirect: func(*http.Request, []*http.Request) error {
			return http.ErrUseLastResponse
		},
		Transport: &http.Transport{Proxy: nil},
	}
	service := &KeycloakService{
		cfg:            cfg,
		http:           client,
		issuer:         strings.TrimRight(cfg.Issuer, "/"),
		internalIssuer: strings.TrimRight(cfg.InternalIssuer, "/"),
	}
	if err := service.discover(); err != nil {
		return nil, err
	}
	return service, nil
}

func (s *KeycloakService) discover() error {
	metaURL := s.internalIssuer + "/.well-known/openid-configuration"
	status, body, err := s.fetch(metaURL, http.MethodGet, nil, "")
	if err != nil || status != http.StatusOK {
		Utility().LogError("Keycloak discovery failed: %v (status %d)", err, status)
		return ErrKeycloakUnavailable
	}
	var meta oidcMetadata
	if err := json.Unmarshal(body, &meta); err != nil {
		Utility().LogError("Keycloak discovery returned invalid JSON: %v", err)
		return ErrKeycloakUnavailable
	}
	if meta.Issuer != s.issuer ||
		meta.AuthorizationEndpoint != s.issuer+"/protocol/openid-connect/auth" ||
		meta.TokenEndpoint != s.issuer+"/protocol/openid-connect/token" ||
		meta.JWKSURI != s.issuer+"/protocol/openid-connect/certs" ||
		!containsString(meta.IDTokenAlgs, "RS256") {
		Utility().LogError("Keycloak discovery returned unexpected endpoints or does not support RS256")
		return ErrKeycloakUnavailable
	}
	s.authEndpoint = meta.AuthorizationEndpoint
	s.tokenEndpoint = meta.TokenEndpoint
	s.jwksEndpoint = meta.JWKSURI
	return nil
}

func (s *KeycloakService) fetch(target, method string, form url.Values, basicUser string) (int, []byte, error) {
	var body io.Reader
	if form != nil {
		body = strings.NewReader(form.Encode())
	}
	request, err := http.NewRequestWithContext(context.Background(), method, target, body)
	if err != nil {
		return 0, nil, err
	}
	if form != nil {
		request.Header.Set("Content-Type", "application/x-www-form-urlencoded")
	}
	if basicUser != "" {
		request.SetBasicAuth(basicUser, s.cfg.ClientSecret)
	}
	response, err := s.http.Do(request)
	if err != nil {
		return 0, nil, err
	}
	defer response.Body.Close()
	data, err := io.ReadAll(io.LimitReader(response.Body, maxProviderBody+1))
	if err != nil {
		return 0, nil, err
	}
	if len(data) > maxProviderBody {
		return 0, nil, errors.New("Keycloak response exceeds the size limit")
	}
	return response.StatusCode, data, nil
}

func (s *KeycloakService) internal(endpoint string) (string, error) {
	if !strings.HasPrefix(endpoint, s.issuer+"/") {
		return "", ErrKeycloakUnavailable
	}
	return s.internalIssuer + strings.TrimPrefix(endpoint, s.issuer), nil
}

func (s *KeycloakService) key(kind, id string) string {
	return fmt.Sprintf("keycloak:%s:%s:%s:%s", s.issuer, s.cfg.ClientID, kind, id)
}

// Begin creates a login transaction in the cache and returns the provider
// redirect URL and its flow cookie.
func (s *KeycloakService) Begin(cache *Cache) (*LoginRedirect, error) {
	state := randomToken()
	nonce := randomToken()
	verifier := randomToken()
	sum := sha256.Sum256([]byte(verifier))
	challenge := base64.RawURLEncoding.EncodeToString(sum[:])
	query := url.Values{
		"response_type":         {"code"},
		"client_id":             {s.cfg.ClientID},
		"redirect_uri":          {s.cfg.RedirectURI},
		"scope":                 {"openid profile"},
		"state":                 {state},
		"nonce":                 {nonce},
		"code_challenge":        {challenge},
		"code_challenge_method": {"S256"},
	}
	flowID := randomToken()
	data, err := json.Marshal(loginFlow{State: state, Nonce: nonce, Verifier: verifier})
	if err != nil {
		return nil, ErrKeycloakInvalidSession
	}
	if err := cache.Set(s.key("flow", flowID), data, flowTTL); err != nil {
		return nil, err
	}
	return &LoginRedirect{
		URL:    s.authEndpoint + "?" + query.Encode(),
		Cookie: s.cookie(flowCookieName, flowID, "/auth/callback", flowTTL),
	}, nil
}

// Complete verifies the callback, exchanges the code, validates the ID token
// and stores a new opaque session. It returns the session cookie.
func (s *KeycloakService) Complete(cache *Cache, flowID, state, code, previousSession string) (*http.Cookie, error) {
	if !validID(flowID) || state == "" || len(state) > 512 || code == "" || len(code) > 4096 {
		return nil, ErrKeycloakFlow
	}
	key := s.key("flow", flowID)
	data, err := cache.Get(key)
	if err != nil {
		return nil, err
	}
	if data == nil {
		return nil, ErrKeycloakFlow
	}
	var flow loginFlow
	if err := json.Unmarshal(data, &flow); err != nil {
		return nil, ErrKeycloakInvalidSession
	}
	if subtle.ConstantTimeCompare([]byte(flow.State), []byte(state)) != 1 {
		return nil, ErrKeycloakFlow
	}
	deleted, err := cache.DeleteIfValue(key, data)
	if err != nil {
		return nil, err
	}
	if !deleted {
		return nil, ErrKeycloakFlow
	}
	tokenURL, err := s.internal(s.tokenEndpoint)
	if err != nil {
		return nil, err
	}
	form := url.Values{
		"grant_type":    {"authorization_code"},
		"code":          {code},
		"redirect_uri":  {s.cfg.RedirectURI},
		"code_verifier": {flow.Verifier},
	}
	basicUser := ""
	if s.cfg.ClientSecret != "" {
		basicUser = s.cfg.ClientID
	} else {
		form.Set("client_id", s.cfg.ClientID)
	}
	status, body, err := s.fetch(tokenURL, http.MethodPost, form, basicUser)
	if err != nil {
		if status == 0 {
			return nil, ErrKeycloakUnavailable
		}
		return nil, ErrKeycloakRejected
	}
	if status < 200 || status > 299 {
		return nil, ErrKeycloakRejected
	}
	var token struct {
		AccessToken string `json:"access_token"`
		IDToken     string `json:"id_token"`
		Error       string `json:"error"`
	}
	if err := json.Unmarshal(body, &token); err != nil {
		return nil, ErrKeycloakRejected
	}
	if token.Error != "" || token.IDToken == "" {
		return nil, ErrKeycloakRejected
	}
	claims, err := s.verifyIDToken(token.IDToken, flow.Nonce)
	if err != nil {
		return nil, err
	}
	subject := claims.Subject
	name := claims.PreferredUsername
	if name == "" {
		name = subject
	}
	if subject == "" || len(subject) > 256 || name == "" || len(name) > 256 {
		return nil, ErrKeycloakRejected
	}
	session := UserSession{
		Subject:     subject,
		Name:        name,
		LogoutToken: randomToken(),
		Roles:       realmRoles(token.AccessToken),
	}
	if validID(previousSession) {
		if err := cache.Delete(s.key("session", previousSession)); err != nil {
			return nil, err
		}
	}
	sessionID := randomToken()
	sessionData, err := json.Marshal(session)
	if err != nil {
		return nil, ErrKeycloakInvalidSession
	}
	if err := cache.Set(s.key("session", sessionID), sessionData, s.cfg.SessionTTL); err != nil {
		return nil, err
	}
	return s.cookie(sessionCookieName, sessionID, "/", s.cfg.SessionTTL), nil
}

func (s *KeycloakService) verifyIDToken(token, nonce string) (*idTokenClaims, error) {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return nil, ErrKeycloakRejected
	}
	headerData, err := base64.RawURLEncoding.DecodeString(parts[0])
	if err != nil {
		return nil, ErrKeycloakRejected
	}
	var header struct {
		Alg string `json:"alg"`
		Kid string `json:"kid"`
	}
	if err := json.Unmarshal(headerData, &header); err != nil || header.Alg != "RS256" {
		return nil, ErrKeycloakRejected
	}
	payload, err := base64.RawURLEncoding.DecodeString(parts[1])
	if err != nil {
		return nil, ErrKeycloakRejected
	}
	signature, err := base64.RawURLEncoding.DecodeString(parts[2])
	if err != nil {
		return nil, ErrKeycloakRejected
	}
	keys, err := s.jwks()
	if err != nil {
		return nil, err
	}
	digest := sha256.Sum256([]byte(parts[0] + "." + parts[1]))
	verified := false
	for _, key := range keys {
		if header.Kid != "" && key.Kid != header.Kid {
			continue
		}
		if rsa.VerifyPKCS1v15(key.PublicKey, crypto.SHA256, digest[:], signature) == nil {
			verified = true
			break
		}
	}
	if !verified {
		return nil, ErrKeycloakRejected
	}
	var claims idTokenClaims
	if err := json.Unmarshal(payload, &claims); err != nil {
		return nil, ErrKeycloakRejected
	}
	now := time.Now().Unix()
	if claims.Issuer != s.issuer ||
		!audienceContains(claims.Audience, s.cfg.ClientID) ||
		claims.Expiry <= now ||
		(claims.IssuedAt > 0 && claims.IssuedAt > now+60) ||
		(claims.AuthorizedParty != "" && claims.AuthorizedParty != s.cfg.ClientID) ||
		subtle.ConstantTimeCompare([]byte(claims.Nonce), []byte(nonce)) != 1 {
		return nil, ErrKeycloakRejected
	}
	return &claims, nil
}

type verificationKey struct {
	Kid       string
	PublicKey *rsa.PublicKey
}

func (s *KeycloakService) jwks() ([]verificationKey, error) {
	// Fetch keys for every callback so signing-key rotation is honored.
	endpoint, err := s.internal(s.jwksEndpoint)
	if err != nil {
		return nil, err
	}
	status, body, err := s.fetch(endpoint, http.MethodGet, nil, "")
	if err != nil || status != http.StatusOK {
		Utility().LogError("Keycloak signing-key lookup failed: %v (status %d)", err, status)
		return nil, ErrKeycloakUnavailable
	}
	var set struct {
		Keys []struct {
			Kty string `json:"kty"`
			Kid string `json:"kid"`
			Alg string `json:"alg"`
			Use string `json:"use"`
			N   string `json:"n"`
			E   string `json:"e"`
		} `json:"keys"`
	}
	if err := json.Unmarshal(body, &set); err != nil {
		return nil, ErrKeycloakUnavailable
	}
	var keys []verificationKey
	for _, item := range set.Keys {
		if item.Kty != "RSA" || (item.Use != "" && item.Use != "sig") || (item.Alg != "" && item.Alg != "RS256") {
			continue
		}
		modulus, err := base64.RawURLEncoding.DecodeString(item.N)
		if err != nil {
			continue
		}
		exponent, err := base64.RawURLEncoding.DecodeString(item.E)
		if err != nil {
			continue
		}
		e := new(big.Int).SetBytes(exponent)
		if !e.IsInt64() || e.Int64() <= 1 || e.Int64() > 1<<31 {
			continue
		}
		keys = append(keys, verificationKey{
			Kid:       item.Kid,
			PublicKey: &rsa.PublicKey{N: new(big.Int).SetBytes(modulus), E: int(e.Int64())},
		})
	}
	if len(keys) == 0 {
		return nil, ErrKeycloakUnavailable
	}
	return keys, nil
}

// Session loads a stored session by its cookie value.
func (s *KeycloakService) Session(cache *Cache, id string) (*UserSession, error) {
	if !validID(id) {
		return nil, nil
	}
	data, err := cache.Get(s.key("session", id))
	if err != nil {
		return nil, err
	}
	if data == nil {
		return nil, nil
	}
	var session UserSession
	if err := json.Unmarshal(data, &session); err != nil {
		return nil, ErrKeycloakInvalidSession
	}
	return &session, nil
}

// Logout deletes the local session when token matches the session logout
// token and returns the provider logout URL. A nil URL means the session or
// token was not valid.
func (s *KeycloakService) Logout(cache *Cache, id, token string) (*url.URL, error) {
	session, err := s.Session(cache, id)
	if err != nil {
		return nil, err
	}
	if session == nil || subtle.ConstantTimeCompare([]byte(session.LogoutToken), []byte(token)) != 1 {
		return nil, nil
	}
	if err := cache.Delete(s.key("session", id)); err != nil {
		return nil, err
	}
	logout, err := url.Parse(s.issuer + "/protocol/openid-connect/logout")
	if err != nil {
		return nil, ErrKeycloakUnavailable
	}
	query := logout.Query()
	query.Set("client_id", s.cfg.ClientID)
	query.Set("post_logout_redirect_uri", s.cfg.PostLogoutRedirectURI)
	logout.RawQuery = query.Encode()
	return logout, nil
}

// FlowCookieName is the login-transaction cookie name.
func (s *KeycloakService) FlowCookieName() string { return flowCookieName }

// SessionCookieName is the session cookie name.
func (s *KeycloakService) SessionCookieName() string { return sessionCookieName }

// MatchesIssuer checks the callback `iss` parameter against the issuer.
func (s *KeycloakService) MatchesIssuer(issuer string) bool {
	return issuer == s.issuer
}

// ClearFlowCookie expires the login-transaction cookie.
func (s *KeycloakService) ClearFlowCookie() *http.Cookie {
	return s.clearCookie(flowCookieName, "/auth/callback")
}

// ClearSessionCookie expires the session cookie.
func (s *KeycloakService) ClearSessionCookie() *http.Cookie {
	return s.clearCookie(sessionCookieName, "/")
}

func (s *KeycloakService) clearCookie(name, path string) *http.Cookie {
	cookie := s.cookie(name, "", path, 0)
	cookie.MaxAge = -1
	return cookie
}

func (s *KeycloakService) cookie(name, value, path string, ttl time.Duration) *http.Cookie {
	return &http.Cookie{
		Name:     name,
		Value:    value,
		Path:     path,
		HttpOnly: true,
		Secure:   strings.HasPrefix(s.cfg.RedirectURI, "https://"),
		SameSite: http.SameSiteLaxMode,
		MaxAge:   int(ttl / time.Second),
	}
}

func randomToken() string {
	bytes := make([]byte, 32)
	if _, err := rand.Read(bytes); err != nil {
		panic("crypto/rand failed: " + err.Error())
	}
	return base64.RawURLEncoding.EncodeToString(bytes)
}

// realmRoles reads realm_access.roles from the access token returned by the
// token endpoint. The token comes from the authenticated backchannel.
func realmRoles(accessToken string) []string {
	parts := strings.Split(accessToken, ".")
	if len(parts) < 2 {
		return nil
	}
	payload, err := base64.RawURLEncoding.DecodeString(parts[1])
	if err != nil {
		return nil
	}
	var claims struct {
		RealmAccess struct {
			Roles []any `json:"roles"`
		} `json:"realm_access"`
	}
	if err := json.Unmarshal(payload, &claims); err != nil {
		return nil
	}
	var roles []string
	for _, value := range claims.RealmAccess.Roles {
		role, ok := value.(string)
		if !ok || role == "" || len(role) > 64 || len(roles) >= 50 {
			continue
		}
		duplicate := false
		for _, existing := range roles {
			if existing == role {
				duplicate = true
				break
			}
		}
		if !duplicate {
			roles = append(roles, role)
		}
	}
	return roles
}

func validID(id string) bool {
	if len(id) < 22 || len(id) > 128 {
		return false
	}
	for _, char := range id {
		letter := (char >= 'a' && char <= 'z') || (char >= 'A' && char <= 'Z') ||
			(char >= '0' && char <= '9') || char == '-' || char == '_'
		if !letter {
			return false
		}
	}
	return true
}

func audienceContains(raw json.RawMessage, clientID string) bool {
	if len(raw) == 0 {
		return false
	}
	var single string
	if err := json.Unmarshal(raw, &single); err == nil {
		return single == clientID
	}
	var many []string
	if err := json.Unmarshal(raw, &many); err != nil {
		return false
	}
	for _, value := range many {
		if value == clientID {
			return true
		}
	}
	return false
}

func containsString(values []string, wanted string) bool {
	for _, value := range values {
		if value == wanted {
			return true
		}
	}
	return false
}
