package com.example.shared;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.google.gson.reflect.TypeToken;

import java.io.IOException;
import java.lang.reflect.Type;
import java.math.BigInteger;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.security.KeyFactory;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.security.Signature;
import java.security.spec.RSAPublicKeySpec;
import java.time.Duration;
import java.util.ArrayList;
import java.util.Base64;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Keycloak OIDC login (authorization code + PKCE) and opaque sessions.
 *
 * The login transaction and the session live in the configured cache. Tokens
 * are never persisted: only the subject, display name, realm roles and a CSRF
 * token for logout are stored with the opaque session id.
 */
public final class KeycloakService {

    public static final String FLOW_COOKIE = "kc_flow";
    public static final String SESSION_COOKIE = "kc_session";

    private static final SecureRandom RANDOM = new SecureRandom();
    private static final Gson GSON = new Gson();
    private static final Type SESSION_MAP = new TypeToken<Map<String, Object>>() {
    }.getType();

    private final com.example.config.Keycloak config;
    private final Http http;
    private final Duration timeout;
    private final long timeoutMillis;
    private String authorizationEndpoint;
    private String tokenEndpoint;
    private String endSessionEndpoint;
    private String jwksUri;
    private JsonArray jwks;

    public KeycloakService(com.example.config.Keycloak config, Http http) {
        this.config = config;
        this.http = http;
        this.timeoutMillis = config.timeoutSeconds() * 1000L;
        this.timeout = Duration.ofSeconds(config.timeoutSeconds());
        discover();
    }

    private static byte[] sha256(byte[] data) {
        try {
            return MessageDigest.getInstance("SHA-256").digest(data);
        } catch (Exception error) {
            throw new IllegalStateException("SHA-256 is not available", error);
        }
    }

    private static String base64Url(byte[] data) {
        return Base64.getUrlEncoder().withoutPadding().encodeToString(data);
    }

    private static byte[] base64UrlDecode(String value) {
        try {
            int remainder = value.length() % 4;
            if (remainder == 1) {
                return null;
            }
            String padded = value + "=".repeat((4 - remainder) % 4);
            return Base64.getUrlDecoder().decode(padded);
        } catch (IllegalArgumentException error) {
            return null;
        }
    }

    private static String token(int bytes) {
        byte[] buffer = new byte[bytes];
        RANDOM.nextBytes(buffer);
        return base64Url(buffer);
    }

    private static JsonObject parseObject(String json) {
        try {
            JsonElement element = JsonParser.parseString(json);
            return element.isJsonObject() ? element.getAsJsonObject() : null;
        } catch (RuntimeException error) {
            return null;
        }
    }

    private static String stringField(JsonObject object, String name) {
        if (object == null) {
            return null;
        }
        JsonElement value = object.get(name);
        if (value == null || value.isJsonNull() || !value.isJsonPrimitive()) {
            return null;
        }
        return value.getAsString();
    }

    private static boolean same(String left, String right) {
        if (left == null || right == null) {
            return false;
        }
        return MessageDigest.isEqual(
                left.getBytes(StandardCharsets.UTF_8), right.getBytes(StandardCharsets.UTF_8));
    }

    private static String formEncode(Map<String, String> params) {
        StringBuilder out = new StringBuilder();
        for (Map.Entry<String, String> entry : params.entrySet()) {
            if (out.length() > 0) {
                out.append('&');
            }
            out.append(URLEncoder.encode(entry.getKey(), StandardCharsets.UTF_8))
                    .append('=')
                    .append(URLEncoder.encode(entry.getValue(), StandardCharsets.UTF_8));
        }
        return out.toString();
    }

    private Http.Result request(String method, String url, String body,
            Map<String, String> headers) {
        try {
            return http.request(method, url, body, headers, timeout);
        } catch (IOException error) {
            throw new KeycloakError("unavailable", "Keycloak request failed: " + error.getMessage());
        } catch (InterruptedException error) {
            Thread.currentThread().interrupt();
            throw new KeycloakError("unavailable", "Keycloak request interrupted");
        }
    }

    private void discover() {
        String url = config.internalIssuer() + "/.well-known/openid-configuration";
        Http.Result result = request("GET", url, null, Map.of());
        if (result.status() != 200) {
            throw new KeycloakError("unavailable",
                    "Keycloak discovery returned " + result.status());
        }
        JsonObject metadata = parseObject(result.body());
        String authEndpoint = stringField(metadata, "authorization_endpoint");
        String tokenUrl = stringField(metadata, "token_endpoint");
        String endSession = stringField(metadata, "end_session_endpoint");
        String keysUri = stringField(metadata, "jwks_uri");
        if (metadata == null || authEndpoint == null || tokenUrl == null
                || endSession == null || keysUri == null) {
            throw new KeycloakError("unavailable", "Keycloak discovery metadata is incomplete");
        }
        this.authorizationEndpoint = publicUrl(authEndpoint);
        this.tokenEndpoint = tokenUrl;
        this.endSessionEndpoint = publicUrl(endSession);
        this.jwksUri = keysUri;
    }

    private String publicUrl(String url) {
        if (url.startsWith(config.internalIssuer())) {
            return config.issuer() + url.substring(config.internalIssuer().length());
        }
        return url;
    }

    public boolean matchesIssuer(String value) {
        return value != null
                && (value.equals(config.issuer()) || value.equals(config.internalIssuer()));
    }

    private boolean secure() {
        return config.redirectUri().startsWith("https://");
    }

    private String cookie(String name, String value, String path, int maxAge) {
        String cookie = name + "=" + value + "; Path=" + path
                + "; HttpOnly; SameSite=Lax; Max-Age=" + maxAge;
        if (secure()) {
            cookie += "; Secure";
        }
        return cookie;
    }

    public String clearFlowCookie() {
        return cookie(FLOW_COOKIE, "", "/auth", 0);
    }

    public String clearSessionCookie() {
        return cookie(SESSION_COOKIE, "", "/", 0);
    }

    /** Result of {@link #begin}: authorization URL and the flow cookie. */
    public record LoginStart(String url, String cookie) {
    }

    /** Create a login transaction and return the redirect URL and flow cookie. */
    public LoginStart begin(CacheBackend cache) {
        String state = token(32);
        String nonce = token(32);
        String verifier = token(64);
        String challenge = base64Url(sha256(verifier.getBytes(StandardCharsets.US_ASCII)));
        String flowId = token(32);
        JsonObject transaction = new JsonObject();
        transaction.addProperty("state", state);
        transaction.addProperty("nonce", nonce);
        transaction.addProperty("verifier", verifier);
        try {
            cache.set("keycloak:flow:" + flowId,
                    transaction.toString().getBytes(StandardCharsets.UTF_8), 600);
        } catch (RuntimeException error) {
            throw new KeycloakError("unavailable", "cache write failed: " + error.getMessage());
        }
        Map<String, String> params = new LinkedHashMap<>();
        params.put("response_type", "code");
        params.put("client_id", config.clientId());
        params.put("redirect_uri", config.redirectUri());
        params.put("scope", "openid profile");
        params.put("state", state);
        params.put("nonce", nonce);
        params.put("code_challenge", challenge);
        params.put("code_challenge_method", "S256");
        String separator = authorizationEndpoint.contains("?") ? "&" : "?";
        String url = authorizationEndpoint + separator + formEncode(params);
        return new LoginStart(url, cookie(FLOW_COOKIE, flowId, "/auth", 600));
    }

    /** Verify the callback, exchange the code and return the session cookie. */
    public String complete(CacheBackend cache, String flowId, String state, String code,
            String previousSession) {
        if (flowId == null || flowId.isEmpty() || state == null || state.isEmpty()
                || code == null || code.isEmpty()) {
            throw new KeycloakError("flow", "invalid or expired login");
        }
        String flowKey = "keycloak:flow:" + flowId;
        byte[] raw;
        try {
            raw = cache.get(flowKey).orElse(null);
            if (raw == null) {
                throw new KeycloakError("flow", "invalid or expired login");
            }
            cache.delete(flowKey);
        } catch (KeycloakError error) {
            throw error;
        } catch (RuntimeException error) {
            throw new KeycloakError("unavailable", "cache read failed: " + error.getMessage());
        }
        JsonObject transaction = parseObject(new String(raw, StandardCharsets.UTF_8));
        if (transaction == null) {
            throw new KeycloakError("flow", "invalid or expired login");
        }
        if (!same(stringField(transaction, "state"), state)) {
            throw new KeycloakError("flow", "invalid or expired login");
        }
        Map<String, String> form = new LinkedHashMap<>();
        form.put("grant_type", "authorization_code");
        form.put("code", code);
        form.put("redirect_uri", config.redirectUri());
        form.put("client_id", config.clientId());
        String verifier = stringField(transaction, "verifier");
        form.put("code_verifier", verifier == null ? "" : verifier);
        if (config.clientSecret() != null && !config.clientSecret().isEmpty()) {
            form.put("client_secret", config.clientSecret());
        }
        Map<String, String> headers = new LinkedHashMap<>();
        headers.put("Content-Type", "application/x-www-form-urlencoded");
        Http.Result result = request("POST", tokenEndpoint, formEncode(form), headers);
        if (result.status() != 200) {
            throw new KeycloakError("rejected",
                    "Keycloak token exchange returned " + result.status());
        }
        JsonObject tokens = parseObject(result.body());
        if (tokens == null) {
            throw new KeycloakError("unavailable",
                    "Keycloak token endpoint returned invalid JSON");
        }
        String idToken = stringField(tokens, "id_token");
        if (idToken == null || idToken.isEmpty()) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        String nonce = stringField(transaction, "nonce");
        JsonObject claims = verifyIdToken(idToken, nonce == null ? "" : nonce);
        List<String> roles = new ArrayList<>();
        String accessToken = stringField(tokens, "access_token");
        if (accessToken != null && !accessToken.isEmpty()) {
            String[] parts = accessToken.split("\\.", -1);
            if (parts.length == 3) {
                byte[] payload = base64UrlDecode(parts[1]);
                JsonObject accessClaims = payload == null
                        ? null
                        : parseObject(new String(payload, StandardCharsets.UTF_8));
                JsonObject realm = accessClaims != null && accessClaims.has("realm_access")
                        && accessClaims.get("realm_access").isJsonObject()
                        ? accessClaims.getAsJsonObject("realm_access")
                        : null;
                JsonElement rawRoles = realm == null ? null : realm.get("roles");
                if (rawRoles != null && rawRoles.isJsonArray()) {
                    for (JsonElement role : rawRoles.getAsJsonArray()) {
                        if (role.isJsonPrimitive() && role.getAsJsonPrimitive().isString()) {
                            String name = role.getAsString();
                            if (!roles.contains(name)) {
                                roles.add(name);
                            }
                            if (roles.size() >= 100) {
                                break;
                            }
                        }
                    }
                }
            }
        }
        String name = firstNonEmpty(
                stringField(claims, "name"),
                stringField(claims, "preferred_username"),
                stringField(claims, "email"),
                stringField(claims, "sub"),
                "");
        String subject = stringField(claims, "sub");
        JsonObject session = new JsonObject();
        session.addProperty("subject", subject == null ? "" : subject);
        session.addProperty("name", name);
        JsonArray rolesArray = new JsonArray();
        for (String role : roles) {
            rolesArray.add(role);
        }
        session.add("roles", rolesArray);
        session.addProperty("logout_token", token(32));
        String sessionId = token(32);
        try {
            cache.set("keycloak:session:" + sessionId,
                    session.toString().getBytes(StandardCharsets.UTF_8), config.sessionTtl());
            if (previousSession != null && !previousSession.isEmpty()) {
                cache.delete("keycloak:session:" + previousSession);
            }
        } catch (RuntimeException error) {
            throw new KeycloakError("unavailable", "cache write failed: " + error.getMessage());
        }
        return cookie(SESSION_COOKIE, sessionId, "/", config.sessionTtl());
    }

    private static String firstNonEmpty(String... values) {
        for (String value : values) {
            if (value != null && !value.isEmpty()) {
                return value;
            }
        }
        return "";
    }

    /** Return the stored session for the opaque cookie, or null. */
    public Map<String, Object> session(CacheBackend cache, String sessionId) {
        if (sessionId == null || sessionId.isEmpty()) {
            return null;
        }
        byte[] raw;
        try {
            raw = cache.get("keycloak:session:" + sessionId).orElse(null);
        } catch (RuntimeException error) {
            throw new KeycloakError("unavailable", "cache read failed: " + error.getMessage());
        }
        if (raw == null) {
            return null;
        }
        try {
            Map<String, Object> session = GSON.fromJson(
                    new String(raw, StandardCharsets.UTF_8), SESSION_MAP);
            return session;
        } catch (RuntimeException error) {
            return null;
        }
    }

    /** Delete the local session and return the provider logout URL, or null. */
    public String logout(CacheBackend cache, String sessionId, String token) {
        Map<String, Object> session = session(cache, sessionId);
        if (session == null || sessionId == null || sessionId.isEmpty()) {
            return null;
        }
        Object expected = session.get("logout_token");
        if (token == null || token.isEmpty() || !(expected instanceof String expectedToken)
                || !same(expectedToken, token)) {
            return null;
        }
        try {
            cache.delete("keycloak:session:" + sessionId);
        } catch (RuntimeException error) {
            throw new KeycloakError("unavailable", "cache delete failed: " + error.getMessage());
        }
        Map<String, String> params = new LinkedHashMap<>();
        params.put("client_id", config.clientId());
        params.put("post_logout_redirect_uri", config.postLogoutRedirectUri());
        String separator = endSessionEndpoint.contains("?") ? "&" : "?";
        return endSessionEndpoint + separator + formEncode(params);
    }

    private JsonArray loadJwks(boolean force) {
        if (jwks != null && !force) {
            return jwks;
        }
        Http.Result result = request("GET", jwksUri, null, Map.of());
        if (result.status() != 200) {
            throw new KeycloakError("unavailable", "JWKS endpoint returned " + result.status());
        }
        JsonObject root = parseObject(result.body());
        if (root == null || !root.has("keys") || !root.get("keys").isJsonArray()) {
            throw new KeycloakError("unavailable", "JWKS endpoint returned invalid JSON");
        }
        jwks = root.getAsJsonArray("keys");
        return jwks;
    }

    private JsonObject findKey(String kid) {
        for (boolean force : new boolean[] {false, true}) {
            for (JsonElement element : loadJwks(force)) {
                if (!element.isJsonObject()) {
                    continue;
                }
                JsonObject key = element.getAsJsonObject();
                String keyType = stringField(key, "kty");
                String keyId = stringField(key, "kid");
                if ("RSA".equals(keyType) && (kid == null || kid.equals(keyId))) {
                    return key;
                }
            }
        }
        throw new KeycloakError("rejected", "authentication failed");
    }

    private static boolean verifySignature(byte[] signingInput, byte[] signature, JsonObject key) {
        try {
            String n = stringField(key, "n");
            String e = stringField(key, "e");
            if (n == null || e == null) {
                return false;
            }
            byte[] modulusBytes = base64UrlDecode(n);
            byte[] exponentBytes = base64UrlDecode(e);
            if (modulusBytes == null || exponentBytes == null) {
                return false;
            }
            BigInteger modulus = new BigInteger(1, modulusBytes);
            BigInteger exponent = new BigInteger(1, exponentBytes);
            RSAPublicKeySpec spec = new RSAPublicKeySpec(modulus, exponent);
            Signature verifier = Signature.getInstance("SHA256withRSA");
            verifier.initVerify(KeyFactory.getInstance("RSA").generatePublic(spec));
            verifier.update(signingInput);
            return verifier.verify(signature);
        } catch (Exception error) {
            return false;
        }
    }

    private JsonObject verifyIdToken(String token, String nonce) {
        String[] parts = token.split("\\.", -1);
        if (parts.length != 3) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        byte[] headerBytes = base64UrlDecode(parts[0]);
        byte[] claimBytes = base64UrlDecode(parts[1]);
        byte[] signature = base64UrlDecode(parts[2]);
        JsonObject header = headerBytes == null
                ? null
                : parseObject(new String(headerBytes, StandardCharsets.UTF_8));
        JsonObject claims = claimBytes == null
                ? null
                : parseObject(new String(claimBytes, StandardCharsets.UTF_8));
        if (header == null || claims == null || signature == null) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        if (!"RS256".equals(stringField(header, "alg"))) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        JsonObject key = findKey(stringField(header, "kid"));
        byte[] signingInput = (parts[0] + "." + parts[1]).getBytes(StandardCharsets.US_ASCII);
        if (!verifySignature(signingInput, signature, key)) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        String issuer = stringField(claims, "iss");
        if (!matchesIssuer(issuer)) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        JsonElement audience = claims.get("aud");
        boolean audienceOk = false;
        if (audience != null) {
            if (audience.isJsonPrimitive() && audience.getAsJsonPrimitive().isString()) {
                audienceOk = config.clientId().equals(audience.getAsString());
            } else if (audience.isJsonArray()) {
                for (JsonElement item : audience.getAsJsonArray()) {
                    if (item.isJsonPrimitive() && item.getAsJsonPrimitive().isString()
                            && config.clientId().equals(item.getAsString())) {
                        audienceOk = true;
                        break;
                    }
                }
            }
        }
        if (!audienceOk) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        JsonElement exp = claims.get("exp");
        if (exp == null || !exp.isJsonPrimitive() || !exp.getAsJsonPrimitive().isNumber()) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        long now = System.currentTimeMillis() / 1000L;
        if (exp.getAsDouble() <= now) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        if (!same(stringField(claims, "nonce"), nonce)) {
            throw new KeycloakError("rejected", "authentication failed");
        }
        return claims;
    }
}
