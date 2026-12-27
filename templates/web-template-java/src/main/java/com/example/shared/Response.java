package com.example.shared;

import jakarta.servlet.http.HttpServletResponse;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.Map;

/** Builds and writes the JSON response envelope and plain-text replies. */
public final class Response {

    private Response() {
    }

    /** Build a 200 envelope. */
    public static Map<String, Object> ok(Object data, String message) {
        return envelope(data, message, 200);
    }

    /** Build a 201 envelope. */
    public static Map<String, Object> created(Object data, String message) {
        return envelope(data, message, 201);
    }

    /** Build an envelope without data. */
    public static Map<String, Object> error(String message, int status) {
        return envelope(null, message, status);
    }

    private static Map<String, Object> envelope(Object data, String message, int status) {
        Map<String, Object> body = new LinkedHashMap<>();
        if (data != null) {
            body.put("data", data);
        }
        body.put("message", message);
        body.put("status", status);
        return body;
    }

    /** Send the envelope as JSON with its status code. */
    public static void write(HttpServletResponse response, Map<String, Object> envelope)
            throws IOException {
        byte[] body = Json.encode(envelope).getBytes(StandardCharsets.UTF_8);
        response.setStatus((Integer) envelope.get("status"));
        response.setContentType("application/json; charset=utf-8");
        response.setContentLength(body.length);
        response.getOutputStream().write(body);
    }

    /** Send a plain-text response. */
    public static void text(HttpServletResponse response, int status, String text)
            throws IOException {
        byte[] body = text.getBytes(StandardCharsets.UTF_8);
        response.setStatus(status);
        response.setContentType("text/plain; charset=utf-8");
        response.setContentLength(body.length);
        response.getOutputStream().write(body);
    }
}
