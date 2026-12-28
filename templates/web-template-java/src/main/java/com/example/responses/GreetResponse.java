package com.example.responses;

import java.util.Map;

/** The complete set of values exposed to the landing page. */
public record GreetResponse(String hostname, String name, String greeting, boolean keycloakEnabled,
        String authName, String logoutToken) {

    private static String escapeHtml(String value) {
        if (value == null) {
            return "";
        }
        return value.replace("&", "&amp;")
                .replace("<", "&lt;")
                .replace(">", "&gt;")
                .replace("\"", "&quot;")
                .replace("'", "&#x27;");
    }

    private static String text(Map<String, Object> map, String key) {
        Object value = map.get(key);
        return value == null ? "" : String.valueOf(value);
    }

    private static boolean flag(Map<String, Object> map, String key) {
        Object value = map.get(key);
        return value instanceof Boolean bool ? bool : Boolean.parseBoolean(String.valueOf(value));
    }

    /** Build the page view model from the optional name and auth chrome. */
    public static GreetResponse build(String hostname, String name, Map<String, Object> auth) {
        boolean signedIn = auth != null && flag(auth, "signed_in");
        return new GreetResponse(
                hostname,
                name == null ? "" : name,
                name,
                auth != null && flag(auth, "auth_enabled"),
                signedIn ? text(auth, "user_name") : null,
                signedIn ? text(auth, "logout_token") : "");
    }

    private String authBlock() {
        if (!keycloakEnabled) {
            return "";
        }
        if (authName != null && !authName.isEmpty()) {
            String name = escapeHtml(authName);
            String token = escapeHtml(logoutToken);
            return "<p class=\"signed-in\">Signed in as <strong>" + name + "</strong>.</p>\n"
                    + "      <div class=\"hero-actions\">\n"
                    + "        <a class=\"button button--ghost\" href=\"/auth/me\">View identity</a>\n"
                    + "        <form method=\"post\" action=\"/auth/logout\">\n"
                    + "          <input type=\"hidden\" name=\"token\" value=\"" + token + "\">\n"
                    + "          <button class=\"button button--ghost\" type=\"submit\">Sign out</button>\n"
                    + "        </form>\n"
                    + "      </div>";
        }
        return "<div class=\"hero-actions\">\n"
                + "        <a class=\"button button--ghost\" href=\"/auth/login\">Sign in with Keycloak</a>\n"
                + "      </div>";
    }

    private String resultBlock() {
        if (greeting == null || greeting.isEmpty()) {
            return "";
        }
        String name = escapeHtml(greeting);
        return "<p class=\"result\" role=\"status\">\n"
                + "        The controller received <strong>" + name + "</strong> and redirected back\n"
                + "        here with the query string, so a refresh repeats it safely.\n"
                + "      </p>";
    }

    /** Replace the template placeholders with escaped values. */
    public String render(String template) {
        String display = name.isEmpty() ? "world" : escapeHtml(name);
        return template
                .replace("{{host}}", escapeHtml(hostname))
                .replace("{{display_name}}", display)
                .replace("{{name}}", escapeHtml(name))
                .replace("{{auth_block}}", authBlock())
                .replace("{{result_block}}", resultBlock());
    }
}
