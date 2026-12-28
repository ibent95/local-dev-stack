package com.example.shared;

import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.time.Duration;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.util.HexFormat;
import java.util.TreeMap;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

/** S3-compatible path-style object storage with AWS Signature Version 4. */
public final class S3Storage implements StorageBackend {

    private record RawResponse(int status, byte[] body) {
    }

    private final com.example.config.Storage config;
    private final URI endpoint;
    private final String endpointText;
    private final HttpClient client = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(10))
            .followRedirects(HttpClient.Redirect.NEVER)
            .build();

    public S3Storage(com.example.config.Storage config) {
        this.config = config;
        String raw = config.endpoint() == null
                ? "https://s3." + config.region() + ".amazonaws.com"
                : config.endpoint();
        while (raw.endsWith("/")) {
            raw = raw.substring(0, raw.length() - 1);
        }
        this.endpointText = raw;
        this.endpoint = URI.create(raw);
    }

    private static void validateKey(String key) {
        if (key == null || key.isEmpty()
                || key.getBytes(StandardCharsets.UTF_8).length > 1024) {
            throw new StorageException("object key must be 1 to 1024 bytes");
        }
        if (key.startsWith("/") || key.contains("\\")
                || key.chars().anyMatch(ch -> ch < 0x20 || ch == 0x7f)) {
            throw new StorageException(
                    "object key must be a relative name without control characters");
        }
        for (String segment : key.split("/", -1)) {
            if (segment.isEmpty() || segment.equals(".") || segment.equals("..")) {
                throw new StorageException("object key must not contain empty, \".\", or \"..\" segments");
            }
        }
    }

    private static String percentEncode(String value) {
        StringBuilder out = new StringBuilder();
        for (byte b : value.getBytes(StandardCharsets.UTF_8)) {
            int ch = b & 0xff;
            if ((ch >= 'A' && ch <= 'Z') || (ch >= 'a' && ch <= 'z') || (ch >= '0' && ch <= '9')
                    || ch == '-' || ch == '_' || ch == '.' || ch == '~') {
                out.append((char) ch);
            } else {
                out.append('%').append(String.format("%02X", ch));
            }
        }
        return out.toString();
    }

    private static String encodeKey(String key) {
        String[] segments = key.split("/", -1);
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < segments.length; i++) {
            if (i > 0) {
                out.append('/');
            }
            out.append(percentEncode(segments[i]));
        }
        return out.toString();
    }

    private static byte[] sha256(byte[] data) {
        try {
            return MessageDigest.getInstance("SHA-256").digest(data);
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException("SHA-256 is not available", error);
        }
    }

    private static String hex(byte[] data) {
        return HexFormat.of().formatHex(data);
    }

    private static byte[] hmacSha256(byte[] key, String data) {
        try {
            Mac mac = Mac.getInstance("HmacSHA256");
            mac.init(new SecretKeySpec(key, "HmacSHA256"));
            return mac.doFinal(data.getBytes(StandardCharsets.UTF_8));
        } catch (Exception error) {
            throw new IllegalStateException("HMAC-SHA256 is not available", error);
        }
    }

    private static byte[] signingKey(String secret, String date, String region) {
        byte[] kDate = hmacSha256(("AWS4" + secret).getBytes(StandardCharsets.UTF_8), date);
        byte[] kRegion = hmacSha256(kDate, region);
        byte[] kService = hmacSha256(kRegion, "s3");
        return hmacSha256(kService, "aws4_request");
    }

    private RawResponse request(String method, String key, byte[] body, String contentType) {
        validateKey(key);
        String authority = endpoint.getRawAuthority();
        String prefix = endpoint.getRawPath() == null ? "" : endpoint.getRawPath();
        while (prefix.endsWith("/")) {
            prefix = prefix.substring(0, prefix.length() - 1);
        }
        String canonicalUri = prefix + "/" + percentEncode(config.bucket()) + "/" + encodeKey(key);
        String schemeAndAuthority = endpoint.getScheme() + "://" + authority;
        URI target = URI.create(schemeAndAuthority + canonicalUri);

        ZonedDateTime now = ZonedDateTime.now(ZoneOffset.UTC);
        String amzDate = now.format(DateTimeFormatter.ofPattern("yyyyMMdd'T'HHmmss'Z'"));
        String date = amzDate.substring(0, 8);
        byte[] payload = body == null ? new byte[0] : body;
        String payloadHash = hex(sha256(payload));
        String region = config.region();

        TreeMap<String, String> headers = new TreeMap<>();
        headers.put("host", authority);
        headers.put("x-amz-content-sha256", payloadHash);
        headers.put("x-amz-date", amzDate);
        if (config.token() != null && !config.token().isEmpty()) {
            headers.put("x-amz-security-token", config.token());
        }
        if (body != null) {
            headers.put("content-type", contentType == null || contentType.isEmpty()
                    ? "application/octet-stream"
                    : contentType);
        }
        StringBuilder canonicalHeaders = new StringBuilder();
        headers.forEach((name, value) -> canonicalHeaders
                .append(name).append(':').append(value.trim()).append('\n'));
        String signedHeaders = String.join(";", headers.keySet());
        String canonicalRequest = method + "\n" + canonicalUri + "\n\n" + canonicalHeaders
                + "\n" + signedHeaders + "\n" + payloadHash;
        String scope = date + "/" + region + "/s3/aws4_request";
        String stringToSign = "AWS4-HMAC-SHA256\n" + amzDate + "\n" + scope + "\n"
                + hex(sha256(canonicalRequest.getBytes(StandardCharsets.UTF_8)));
        String signature = hex(hmacSha256(
                signingKey(config.secretKey(), date, region), stringToSign));
        String authorization = "AWS4-HMAC-SHA256 Credential=" + config.accessKey() + "/"
                + scope + ", SignedHeaders=" + signedHeaders + ", Signature=" + signature;

        HttpRequest.Builder builder = HttpRequest.newBuilder(target)
                .timeout(Duration.ofSeconds(30));
        headers.forEach((name, value) -> {
            if (name.equals("host")) {
                if (value.equals(authority)) {
                    // HttpClient sets Host from the URI authority; signing uses the same value.
                    return;
                }
            }
            builder.header(name, value);
        });
        builder.header("Authorization", authorization);
        if (body == null) {
            builder.method(method, HttpRequest.BodyPublishers.noBody());
        } else {
            builder.method(method, HttpRequest.BodyPublishers.ofByteArray(body));
        }
        try {
            HttpResponse<byte[]> response = client.send(builder.build(),
                    HttpResponse.BodyHandlers.ofByteArray());
            return new RawResponse(response.statusCode(), response.body());
        } catch (IOException error) {
            throw new StorageException("S3 request failed: " + error.getMessage(), error);
        } catch (InterruptedException error) {
            Thread.currentThread().interrupt();
            throw new StorageException("S3 request interrupted", error);
        }
    }

    private static StorageException fail(String action, String key, RawResponse response) {
        String body = new String(response.body(), StandardCharsets.UTF_8).trim();
        if (body.length() > 300) {
            body = body.substring(0, 300);
        }
        return new StorageException("S3 " + action + " " + key + " returned "
                + response.status() + (body.isEmpty() ? "" : ": " + body));
    }

    @Override
    public void put(String key, byte[] content, String contentType) {
        RawResponse response = request("PUT", key, content, contentType);
        if (response.status() < 200 || response.status() >= 300) {
            throw fail("put", key, response);
        }
    }

    @Override
    public byte[] get(String key) {
        RawResponse response = request("GET", key, null, null);
        if (response.status() != 200) {
            throw fail("get", key, response);
        }
        return response.body();
    }

    @Override
    public void delete(String key) {
        RawResponse response = request("DELETE", key, null, null);
        if ((response.status() < 200 || response.status() >= 300) && response.status() != 404) {
            throw fail("delete", key, response);
        }
    }
}
