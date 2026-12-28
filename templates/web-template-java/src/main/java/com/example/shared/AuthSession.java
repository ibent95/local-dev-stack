package com.example.shared;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Authentication helpers for handlers and page chrome.
 *
 * Handlers use these helpers instead of reading the session cookie themselves.
 * Existing page and health routes stay public: protect application routes
 * explicitly with requireSession or requireRole.
 */
public final class AuthSession {

    private AuthSession() {
    }

    /** Return the signed-in session, or null when anonymous or auth is disabled. */
    public static Map<String, Object> optional(String cookieValue, KeycloakService keycloak,
            CacheBackend cache) {
        if (keycloak == null) {
            return null;
        }
        return keycloak.session(cache, cookieValue);
    }

    /** Return the session or throw KeycloakError (404 disabled, 401 anonymous). */
    public static Map<String, Object> requireSession(String cookieValue,
            KeycloakService keycloak, CacheBackend cache) {
        if (keycloak == null) {
            throw new KeycloakError("not_found", "auth is disabled");
        }
        Map<String, Object> session = keycloak.session(cache, cookieValue);
        if (session == null) {
            throw new KeycloakError("rejected", "login required");
        }
        return session;
    }

    /** Return the session when it holds role or throw KeycloakError (403). */
    public static Map<String, Object> requireRole(String cookieValue, KeycloakService keycloak,
            CacheBackend cache, String role) {
        Map<String, Object> session = requireSession(cookieValue, keycloak, cache);
        Object roles = session.get("roles");
        boolean hasRole = false;
        if (roles instanceof List<?> list) {
            for (Object item : list) {
                if (role.equals(item)) {
                    hasRole = true;
                    break;
                }
            }
        }
        if (!hasRole) {
            throw new KeycloakError("forbidden", "role required");
        }
        return session;
    }

    /** Page chrome values: auth enabled, signed-in name and logout CSRF token. */
    public static Map<String, Object> context(String cookieValue, KeycloakService keycloak,
            CacheBackend cache) {
        Map<String, Object> result = new LinkedHashMap<>();
        if (keycloak == null) {
            result.put("auth_enabled", false);
            result.put("signed_in", false);
            result.put("user_name", "");
            result.put("logout_token", "");
            return result;
        }
        result.put("auth_enabled", true);
        Map<String, Object> session = keycloak.session(cache, cookieValue);
        if (session == null) {
            result.put("signed_in", false);
            result.put("user_name", "");
            result.put("logout_token", "");
            return result;
        }
        result.put("signed_in", true);
        result.put("user_name", session.get("name") == null ? "" : String.valueOf(session.get("name")));
        result.put("logout_token",
                session.get("logout_token") == null ? "" : String.valueOf(session.get("logout_token")));
        return result;
    }
}
