package com.example.config;

import java.net.URI;
import java.net.URISyntaxException;
import java.util.Locale;

/** KEYCLOAK_* settings: validate the OIDC client configuration. */
public record Keycloak(String issuer, String internalIssuer, String clientId, String clientSecret,
        String redirectUri, String postLogoutRedirectUri, boolean allowInsecureHttp, int sessionTtl,
        int timeoutSeconds) {

    private static String required(String value, String name) {
        if (value == null) {
            throw new Env.ConfigException(name + " is required for AUTH_DRIVER=keycloak");
        }
        return value;
    }

    private static URI parseEndpoint(String value, String name, boolean allowHttp) {
        URI uri;
        try {
            uri = new URI(value);
        } catch (URISyntaxException error) {
            throw new Env.ConfigException(
                    name + " must be a URL without credentials, query, or fragment");
        }
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(Locale.ROOT);
        if ((!scheme.equals("http") && !scheme.equals("https"))
                || uri.getHost() == null
                || uri.getRawUserInfo() != null
                || uri.getRawQuery() != null
                || uri.getRawFragment() != null
                || uri.getPort() == 0) {
            throw new Env.ConfigException(
                    name + " must be a URL without credentials, query, or fragment");
        }
        if (scheme.equals("http") && !allowHttp) {
            throw new Env.ConfigException(
                    "Keycloak HTTP requires KEYCLOAK_ALLOW_INSECURE_HTTP=true for development");
        }
        return uri;
    }

    private static int seconds(String name, int fallback, int minimum, int maximum) {
        String value = Env.setting(name);
        if (value == null) {
            return fallback;
        }
        if (!value.matches("\\d+")) {
            throw new Env.ConfigException(
                    name + " must be from " + minimum + " to " + maximum);
        }
        int parsed = Integer.parseInt(value);
        if (parsed < minimum || parsed > maximum) {
            throw new Env.ConfigException(
                    name + " must be from " + minimum + " to " + maximum);
        }
        return parsed;
    }

    private static String origin(URI uri) {
        String scheme = uri.getScheme().toLowerCase(Locale.ROOT);
        String authority = uri.getRawAuthority();
        return scheme + "://" + authority;
    }

    /** Read and validate KEYCLOAK_* for AUTH_DRIVER=keycloak. */
    public static Keycloak fromEnvironment() {
        boolean allowHttp = Env.booleanValue("KEYCLOAK_ALLOW_INSECURE_HTTP", false);
        String issuer = required(Env.setting("KEYCLOAK_ISSUER"), "KEYCLOAK_ISSUER");
        URI issuerUri = parseEndpoint(issuer, "KEYCLOAK_ISSUER", allowHttp);
        String internalRaw = Env.setting("KEYCLOAK_INTERNAL_ISSUER");
        String internal = internalRaw == null ? issuer : internalRaw;
        URI internalUri = parseEndpoint(internal, "KEYCLOAK_INTERNAL_ISSUER", allowHttp);
        for (URI uri : new URI[] {issuerUri, internalUri}) {
            String path = uri.getRawPath() == null ? "" : uri.getRawPath();
            if (path.isEmpty() || path.endsWith("/")) {
                throw new Env.ConfigException(
                        "KEYCLOAK_ISSUER must be a realm issuer without a trailing slash");
            }
        }
        String clientId = required(Env.setting("KEYCLOAK_CLIENT_ID"), "KEYCLOAK_CLIENT_ID");
        if (clientId.isEmpty() || clientId.getBytes(java.nio.charset.StandardCharsets.UTF_8).length > 256) {
            throw new Env.ConfigException(
                    "KEYCLOAK_CLIENT_ID must be nonempty and at most 256 bytes");
        }
        String clientSecret = Env.setting("KEYCLOAK_CLIENT_SECRET");
        if (clientSecret != null && clientSecret.trim().isEmpty()) {
            throw new Env.ConfigException("KEYCLOAK_CLIENT_SECRET must not be blank");
        }
        String redirectUri = required(
                Env.setting("KEYCLOAK_REDIRECT_URI"), "KEYCLOAK_REDIRECT_URI");
        URI redirect = parseEndpoint(redirectUri, "KEYCLOAK_REDIRECT_URI", allowHttp);
        if (!"/auth/callback".equals(redirect.getRawPath())) {
            throw new Env.ConfigException("KEYCLOAK_REDIRECT_URI must end in /auth/callback");
        }
        String logoutRaw = Env.setting("KEYCLOAK_POST_LOGOUT_REDIRECT_URI");
        String postLogout = logoutRaw == null ? origin(redirect) + "/" : logoutRaw;
        URI logout = parseEndpoint(
                postLogout, "KEYCLOAK_POST_LOGOUT_REDIRECT_URI", allowHttp);
        if (!origin(logout).equals(origin(redirect))) {
            throw new Env.ConfigException(
                    "KEYCLOAK_POST_LOGOUT_REDIRECT_URI must have the callback's origin");
        }
        return new Keycloak(
                issuer,
                internal,
                clientId,
                clientSecret,
                redirectUri,
                postLogout,
                allowHttp,
                seconds("KEYCLOAK_SESSION_TTL_SECONDS", 3600, 60, 86400),
                seconds("KEYCLOAK_TIMEOUT_SECONDS", 10, 1, 60));
    }
}
