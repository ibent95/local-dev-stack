package com.example.shared;

import jakarta.servlet.http.HttpServletResponse;

import java.io.IOException;
import java.util.Map;

/**
 * Single entry point to the shared services - the Java counterpart of the
 * Laravel service boilerplate's {@code utility()} helper.
 */
public final class Utility {

    private static volatile Utility current = new Utility("info");

    private final Log log;
    private final Http http = new Http();

    private Utility(String logLevel) {
        this.log = new Log(logLevel);
    }

    /** Return the shared services configured at startup. */
    public static Utility utility() {
        return current;
    }

    /** Replace the shared services. Call it once from bootstrap. */
    public static void configure(String logLevel) {
        current = new Utility(logLevel);
    }

    /** The configured logger. */
    public Log log() {
        return log;
    }

    /** The shared HTTP client. */
    public Http http() {
        return http;
    }

    public String uuid() {
        return Common.uuid();
    }

    public String randomCode(int length) {
        return Common.randomCode(length);
    }

    public Map<String, Object> ok(Object data) {
        return Response.ok(data, "OK");
    }

    public Map<String, Object> ok(Object data, String message) {
        return Response.ok(data, message);
    }

    public Map<String, Object> created(Object data) {
        return Response.created(data, "Created");
    }

    public Map<String, Object> created(Object data, String message) {
        return Response.created(data, message);
    }

    public Map<String, Object> error(String message, int status) {
        return Response.error(message, status);
    }

    public Map<String, Object> error(int status, String message) {
        return Response.error(message, status);
    }

    public void send(HttpServletResponse response, Map<String, Object> envelope)
            throws IOException {
        Response.write(response, envelope);
    }

    public void info(String message) {
        log.info(message);
    }

    public void warn(String message) {
        log.warn(message);
    }

    public void errorLog(String message) {
        log.error(message);
    }

    public void debug(String message) {
        log.debug(message);
    }

    public String get(String url, Map<String, String> headers)
            throws IOException, InterruptedException {
        return http.get(url, headers);
    }

    public String postJson(String url, String body, Map<String, String> headers)
            throws IOException, InterruptedException {
        return http.postJson(url, body, headers);
    }
}
