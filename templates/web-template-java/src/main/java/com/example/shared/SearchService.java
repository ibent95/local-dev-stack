package com.example.shared;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.google.gson.reflect.TypeToken;

import java.io.IOException;
import java.lang.reflect.Type;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Meilisearch client: index setup, document indexing and search. */
public final class SearchService {

    private static final Gson GSON = new Gson();
    private static final Type HIT_LIST = new TypeToken<List<Map<String, Object>>>() {
    }.getType();

    private final com.example.config.Search config;
    private final Http http;
    private final Duration timeout;

    public SearchService(com.example.config.Search config, Http http) {
        this.config = config;
        this.http = http;
        this.timeout = Duration.ofSeconds(10);
    }

    private String indexUrl() {
        return config.url() + "/indexes/"
                + URLEncoder.encode(config.index(), StandardCharsets.UTF_8).replace("+", "%20");
    }

    private Map<String, String> headers(boolean json) {
        Map<String, String> headers = new LinkedHashMap<>();
        headers.put("Authorization", "Bearer " + config.masterKey());
        if (json) {
            headers.put("Content-Type", "application/json");
        }
        return headers;
    }

    private Http.Result request(String method, String url, String body) {
        try {
            return http.request(method, url, body, headers(body != null), timeout);
        } catch (IOException error) {
            throw new SearchException("Meilisearch request failed: " + error.getMessage(), error);
        } catch (InterruptedException error) {
            Thread.currentThread().interrupt();
            throw new SearchException("Meilisearch request interrupted", error);
        }
    }

    /** Create the configured index with primary key id when it does not exist. */
    public void ensureIndex() {
        Http.Result lookup = request("GET", indexUrl(), null);
        if (lookup.status() == 200) {
            return;
        }
        if (lookup.status() != 404) {
            throw new SearchException("Meilisearch index lookup returned " + lookup.status());
        }
        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("uid", config.index());
        payload.put("primaryKey", "id");
        Http.Result created = request("POST", config.url() + "/indexes", Json.encode(payload));
        if (created.status() != 200 && created.status() != 201 && created.status() != 202) {
            throw new SearchException("Meilisearch index creation returned " + created.status());
        }
    }

    /** Add or replace one document. */
    public void indexDocument(Map<String, Object> document) {
        Http.Result response = request(
                "POST", indexUrl() + "/documents?primaryKey=id", Json.encode(document));
        if (response.status() != 200 && response.status() != 202) {
            throw new SearchException(
                    "Meilisearch document indexing returned " + response.status());
        }
    }

    /** Delete one document by id. */
    public void deleteDocument(String id) {
        Http.Result response = request("DELETE",
                indexUrl() + "/documents/"
                        + URLEncoder.encode(id, StandardCharsets.UTF_8).replace("+", "%20"),
                null);
        if (response.status() != 200 && response.status() != 202) {
            throw new SearchException(
                    "Meilisearch document deletion returned " + response.status());
        }
    }

    /** Search the index and return the hit documents. */
    public List<Map<String, Object>> search(String query, int limit) {
        if (limit < 1 || limit > 1000) {
            throw new IllegalArgumentException("limit must be from 1 to 1000");
        }
        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("q", query);
        payload.put("limit", limit);
        Http.Result response = request("POST", indexUrl() + "/search", Json.encode(payload));
        if (response.status() != 200) {
            throw new SearchException("Meilisearch search returned " + response.status());
        }
        try {
            JsonObject root = JsonParser.parseString(response.body()).getAsJsonObject();
            if (!root.has("hits") || !root.get("hits").isJsonArray()) {
                throw new SearchException("Meilisearch search returned invalid JSON");
            }
            List<Map<String, Object>> hits = GSON.fromJson(root.get("hits"), HIT_LIST);
            return hits == null ? List.of() : hits;
        } catch (SearchException error) {
            throw error;
        } catch (RuntimeException error) {
            throw new SearchException("Meilisearch search returned invalid JSON", error);
        }
    }
}
