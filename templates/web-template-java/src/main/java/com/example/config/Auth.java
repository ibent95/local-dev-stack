package com.example.config;

import java.util.Locale;

/** AUTH_*: choose the optional authentication driver. */
public record Auth(boolean enabled, String driver) {

    /** Read AUTH_ENABLED and AUTH_DRIVER. Authentication is off by default. */
    public static Auth fromEnvironment() {
        if (!Env.booleanValue("AUTH_ENABLED", false)) {
            return new Auth(false, "");
        }
        String driver = Env.setting("AUTH_DRIVER");
        driver = driver == null ? "keycloak" : driver.toLowerCase(Locale.ROOT);
        if (!driver.equals("keycloak")) {
            throw new Env.ConfigException("AUTH_DRIVER must be keycloak, got \"" + driver + "\"");
        }
        return new Auth(true, "keycloak");
    }
}
