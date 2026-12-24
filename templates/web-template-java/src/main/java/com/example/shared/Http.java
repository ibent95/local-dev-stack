package com.example.shared;

import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.util.Map;

/** A small JSON-friendly HTTP client. */
public final class Http {

    private final HttpClient client = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(10))
            .build();

    /** Send a GET request and return the response body. */
    public String get(String url, Map<String, String> headers)
            throws IOException, InterruptedException {
        return send("GET", url, null, headers);
    }

    /** Send a JSON body and return the response body. */
    public String postJson(String url, String json, Map<String, String> headers)
            throws IOException, InterruptedException {
        return send("POST", url, json, headers);
    }

    private String send(String method, String url, String body, Map<String, String> headers)
            throws IOException, InterruptedException {
        HttpRequest.Builder builder = HttpRequest.newBuilder(URI.create(url))
                .timeout(Duration.ofSeconds(10));
        if (headers != null) {
            headers.forEach(builder::header);
        }
        if (body == null) {
            builder.method(method, HttpRequest.BodyPublishers.noBody());
        } else {
            builder.header("Content-Type", "application/json")
                    .method(method, HttpRequest.BodyPublishers.ofString(body));
        }
        HttpResponse<String> response = client.send(
                builder.build(), HttpResponse.BodyHandlers.ofString());
        if (response.statusCode() < 200 || response.statusCode() > 299) {
            throw new IOException(
                    method + " " + url + " returned " + response.statusCode() + ": "
                            + response.body());
        }
        return response.body();
    }
}
