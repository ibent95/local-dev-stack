package com.example.config;

import java.net.URI;
import java.net.URISyntaxException;
import java.util.Locale;

/** LDAP_* settings: validate the optional directory parameters. */
public record Ldap(String url, boolean starttls, int timeoutSeconds, String bindDn,
        String bindPassword, boolean insecure) {

    /** Read LDAP_*; null when LDAP_ENABLED is false. */
    public static Ldap fromEnvironment() {
        if (!Env.booleanValue("LDAP_ENABLED", false)) {
            return null;
        }
        String rawUrl = Env.setting("LDAP_URL");
        if (rawUrl == null) {
            throw new Env.ConfigException("LDAP_URL is required when LDAP_ENABLED is true");
        }
        URI uri;
        try {
            uri = new URI(rawUrl);
        } catch (URISyntaxException error) {
            throw new Env.ConfigException(
                    "LDAP_URL must contain only an LDAP(S) host and optional nonzero port, without credentials");
        }
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(Locale.ROOT);
        String path = uri.getRawPath() == null ? "" : uri.getRawPath();
        if ((!scheme.equals("ldap") && !scheme.equals("ldaps"))
                || uri.getHost() == null
                || uri.getRawUserInfo() != null
                || (!path.isEmpty() && !path.equals("/"))
                || uri.getRawQuery() != null
                || uri.getRawFragment() != null
                || uri.getPort() == 0) {
            throw new Env.ConfigException(
                    "LDAP_URL must contain only an LDAP(S) host and optional nonzero port, without credentials");
        }
        boolean starttls = Env.booleanValue("LDAP_STARTTLS", false);
        boolean allowInsecure = Env.booleanValue("LDAP_ALLOW_INSECURE", false);
        if (scheme.equals("ldaps") && starttls) {
            throw new Env.ConfigException("LDAP_STARTTLS requires an ldap:// URL, not ldaps://");
        }
        if (scheme.equals("ldap") && !starttls && !allowInsecure) {
            throw new Env.ConfigException(
                    "LDAP requires ldaps:// or LDAP_STARTTLS=true; set LDAP_ALLOW_INSECURE=true only for development");
        }
        String dn = Env.setting("LDAP_BIND_DN");
        String password = Env.setting("LDAP_BIND_PASSWORD");
        if ((dn == null) != (password == null)) {
            throw new Env.ConfigException(
                    "LDAP_BIND_DN and LDAP_BIND_PASSWORD must both be set or both be empty");
        }
        String timeout = Env.setting("LDAP_TIMEOUT_SECONDS");
        timeout = timeout == null ? "10" : timeout;
        if (!timeout.matches("\\d+")) {
            throw new Env.ConfigException("LDAP_TIMEOUT_SECONDS must be from 1 to 3600");
        }
        int seconds = Integer.parseInt(timeout);
        if (seconds < 1 || seconds > 3600) {
            throw new Env.ConfigException("LDAP_TIMEOUT_SECONDS must be from 1 to 3600");
        }
        return new Ldap(rawUrl, starttls, seconds, dn, password,
                scheme.equals("ldap") && !starttls);
    }
}
