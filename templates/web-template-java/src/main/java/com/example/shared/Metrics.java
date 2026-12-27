package com.example.shared;

import java.util.Map;
import java.util.TreeMap;

/** Thread-safe in-process HTTP counters rendered as Prometheus text on /metrics. */
public final class Metrics {

    private static long inFlight = 0;
    private static final Map<String, Long> REQUESTS = new TreeMap<>();

    private Metrics() {
    }

    /** Count a request as currently being handled. */
    public static synchronized void begin() {
        inFlight++;
    }

    /** Record a finished request by method and HTTP status. */
    public static synchronized void finish(String method, int status) {
        inFlight = Math.max(0, inFlight - 1);
        String key = method.toUpperCase() + "|" + status;
        REQUESTS.merge(key, 1L, Long::sum);
    }

    /** Prometheus text exposition of the current counters. */
    public static synchronized String render() {
        StringBuilder out = new StringBuilder();
        out.append("# HELP app_http_in_flight HTTP requests currently being handled.\n");
        out.append("# TYPE app_http_in_flight gauge\n");
        out.append("app_http_in_flight ").append(inFlight).append('\n');
        out.append("# HELP app_http_requests_total HTTP requests handled.\n");
        out.append("# TYPE app_http_requests_total counter\n");
        new TreeMap<>(REQUESTS).forEach((key, count) -> {
            int separator = key.indexOf('|');
            if (separator <= 0) {
                return;
            }
            String method = key.substring(0, separator);
            String status = key.substring(separator + 1);
            out.append("app_http_requests_total{method=\"")
                    .append(escape(method))
                    .append("\",status=\"")
                    .append(escape(status))
                    .append("\"} ")
                    .append(count)
                    .append('\n');
        });
        return out.toString();
    }

    private static String escape(String value) {
        return value.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n");
    }
}
