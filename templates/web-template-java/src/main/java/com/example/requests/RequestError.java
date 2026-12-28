package com.example.requests;

/** Invalid client input; controllers map it to an HTTP error response. */
public final class RequestError extends RuntimeException {

    private final int status;

    public RequestError(String message) {
        this(message, 400);
    }

    public RequestError(String message, int status) {
        super(message);
        this.status = status;
    }

    public int status() {
        return status;
    }
}
