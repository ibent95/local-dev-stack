package com.example.config;

import java.net.URI;
import java.net.URISyntaxException;
import java.util.Locale;

/** STORAGE_* and AWS_* settings: local or S3-compatible backend. */
public record Storage(String driver, String root, String bucket, String region, String endpoint,
        String accessKey, String secretKey, String token) {

    private static void validateEndpoint(String endpoint) {
        URI uri;
        try {
            uri = new URI(endpoint);
        } catch (URISyntaxException error) {
            throw new Env.ConfigException(
                    "AWS_ENDPOINT_URL must be an HTTP(S) URL without credentials, query, or fragment");
        }
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(Locale.ROOT);
        if ((!scheme.equals("http") && !scheme.equals("https"))
                || uri.getHost() == null
                || uri.getRawUserInfo() != null
                || uri.getRawQuery() != null
                || uri.getRawFragment() != null) {
            throw new Env.ConfigException(
                    "AWS_ENDPOINT_URL must be an HTTP(S) URL without credentials, query, or fragment");
        }
    }

    /** Read STORAGE_DRIVER and the matching backend settings. */
    public static Storage fromEnvironment() {
        String driver = Env.setting("STORAGE_DRIVER");
        String legacy = Env.setting("STORAGE_DISK");
        if (driver == null && legacy != null) {
            throw new Env.ConfigException(
                    "STORAGE_DISK was renamed; set STORAGE_DRIVER to its previous value");
        }
        if (driver != null && legacy != null && !driver.equalsIgnoreCase(legacy)) {
            throw new Env.ConfigException(
                    "STORAGE_DRIVER and legacy STORAGE_DISK disagree; remove STORAGE_DISK");
        }
        driver = (driver == null ? "local" : driver).toLowerCase(Locale.ROOT);
        if (driver.equals("local")) {
            String root = Env.setting("STORAGE_ROOT");
            return new Storage("local", root == null ? "data/storage" : root,
                    null, null, null, null, null, null);
        }
        if (driver.equals("s3")) {
            String bucket = Env.setting("AWS_BUCKET");
            if (bucket == null) {
                throw new Env.ConfigException("AWS_BUCKET is required for S3 storage");
            }
            String accessKey = Env.setting("AWS_ACCESS_KEY_ID");
            if (accessKey == null) {
                throw new Env.ConfigException("AWS_ACCESS_KEY_ID is required for S3 storage");
            }
            String secretKey = Env.setting("AWS_SECRET_ACCESS_KEY");
            if (secretKey == null) {
                throw new Env.ConfigException("AWS_SECRET_ACCESS_KEY is required for S3 storage");
            }
            String endpoint = Env.setting("AWS_ENDPOINT_URL");
            if (endpoint != null) {
                validateEndpoint(endpoint);
            }
            String region = Env.setting("AWS_DEFAULT_REGION");
            return new Storage("s3", null, bucket, region == null ? "us-east-1" : region,
                    endpoint, accessKey, secretKey, Env.setting("AWS_SESSION_TOKEN"));
        }
        throw new Env.ConfigException("STORAGE_DRIVER must be local or s3");
    }
}
