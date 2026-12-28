package com.example.shared;

/** A login failure mapped to an HTTP status by the auth controller. */
public final class KeycloakError extends RuntimeException {

    private final String kind;

    public KeycloakError(String kind, String message) {
        super(message);
        this.kind = kind;
    }

    public String kind() {
        return kind;
    }

    /** HTTP status for the failure kind. */
    public int status() {
        return switch (kind) {
            case "not_found" -> 404;
            case "flow" -> 400;
            case "rejected" -> 401;
            case "forbidden" -> 403;
            case "unavailable" -> 503;
            default -> 500;
        };
    }
}
