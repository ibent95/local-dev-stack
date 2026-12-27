package com.example.shared;

import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/** Small HTTP client used by search, OIDC and other server-side calls. */
public final class Http {

    /** HTTP response with lowercase-insensitive headers via {@link #header(String)}. */
    public record Result(int status, Map<String, List<String>> headers, String body) {

        /** First header value by case-insensitive name, or null. */
        public String header(String name) {
            for (Map.Entry<String, List<String>> entry : headers.entrySet()) {
                if (entry.getKey() != null && entry.getKey().equalsIgnoreCase(name)
                        && !entry.getValue().isEmpty()) {
                    return entry.getValue().get(0);
                }
            }
            return null;
        }
    }

    private final HttpClient client = HttpClient.newBuilder()
            .followRedirects(HttpClient.Redirect.NEVER)
            .connectTimeout(Duration.ofSeconds(10))
            .build();

    /** Send a request and return status, headers and body without throwing on non-2xx. */
    public Result request(String method, String url, String body, Map<String, String> headers,
            Duration timeout) throws IOException, InterruptedException {
        HttpRequest.Builder builder = HttpRequest.newBuilder(URI.create(url)).timeout(timeout);
        if (headers != null) {
            headers.forEach(builder::header);
        }
        HttpRequest.BodyPublisher publisher = body == null
                ? HttpRequest.BodyPublishers.noBody()
                : HttpRequest.BodyPublishers.ofString(body, StandardCharsets.UTF_8);
        builder.method(method.toUpperCase(Locale.ROOT), publisher);
        HttpResponse<String> response = client.send(
                builder.build(), HttpResponse.BodyHandlers.ofString(StandardCharsets.UTF_8));
        return new Result(response.statusCode(), response.headers().map(), response.body());
    }

    /** Send a request with the default 10 second timeout. */
    public Result request(String method, String url, String body, Map<String, String> headers)
            throws IOException, InterruptedException {
        return request(method, url, body, headers, Duration.ofSeconds(10));
    }

    /** Send a GET request and return the response body (2xx only). */
    public String get(String url, Map<String, String> headers)
            throws IOException, InterruptedException {
        Result result = request("GET", url, null, headers);
        requireSuccess("GET", url, result);
        return result.body();
    }

    /** Send a JSON body and return the response body (2xx only). */
    public String postJson(String url, String json, Map<String, String> headers)
            throws IOException, InterruptedException {
        Map<String, String> merged = headers == null
                ? new java.util.LinkedHashMap<>()
                : new java.util.LinkedHashMap<>(headers);
        merged.putIfAbsent("Content-Type", "application/json");
        Result result = request("POST", url, json, merged);
        requireSuccess("POST", url, result);
        return result.body();
    }

    private static void requireSuccess(String method, String url, Result result)
            throws IOException {
        if (result.status() < 200 || result.status() > 299) {
            throw new IOException(
                    method + " " + url + " returned " + result.status() + ": " + result.body());
        }
    }
}
