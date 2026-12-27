package com.example.shared;

import jakarta.servlet.http.HttpServletRequest;

import java.net.InetAddress;
import java.net.UnknownHostException;
import java.util.concurrent.ConcurrentHashMap;

/**
 * In-memory fixed-window rate limit for write requests.
 *
 * POST, PUT, PATCH and DELETE are counted per client IP in a fixed window;
 * other methods pass through. Behind a reverse proxy the client IP comes from
 * X-Forwarded-For; only trustedHops proxies on the right of that chain are trusted.
 */
public final class RateLimiter {

    private static final int MAX_KEYS = 10_000;

    private record Window(long startedNanos, int count) {
    }

    private final int limit;
    private final long windowNanos;
    private final int trustedHops;
    private final ConcurrentHashMap<String, Window> hits = new ConcurrentHashMap<>();

    public RateLimiter(int limit, int windowSeconds, int trustedHops) {
        this.limit = limit;
        this.windowNanos = windowSeconds * 1_000_000_000L;
        this.trustedHops = trustedHops;
    }

    /** True for methods the limiter counts. */
    public static boolean isWriteMethod(String method) {
        if (method == null) {
            return false;
        }
        return switch (method.toUpperCase()) {
            case "POST", "PUT", "PATCH", "DELETE" -> true;
            default -> false;
        };
    }

    private static String parseIp(String value) {
        if (value == null) {
            return null;
        }
        String trimmed = value.trim();
        if (trimmed.isEmpty()) {
            return null;
        }
        boolean looksLiteral = trimmed.indexOf(':') >= 0
                || trimmed.matches("\\d{1,3}(\\.\\d{1,3}){3}");
        if (!looksLiteral) {
            return null;
        }
        try {
            return InetAddress.getByName(trimmed).getHostAddress();
        } catch (UnknownHostException error) {
            return null;
        }
    }

    /** Client IP used as the limiter key. */
    public String clientIp(String forwardedFor, String peer) {
        String peerIp = parseIp(peer);
        String fallback = peerIp == null ? "unknown" : peerIp;
        if (trustedHops == 0) {
            return fallback;
        }
        java.util.List<String> chain = new java.util.ArrayList<>();
        if (forwardedFor != null) {
            for (String part : forwardedFor.split(",")) {
                String trimmed = part.trim();
                if (!trimmed.isEmpty()) {
                    chain.add(trimmed);
                }
            }
        }
        if (peer != null) {
            chain.add(peer);
        }
        int index = chain.size() - 1 - trustedHops;
        if (index < 0) {
            return fallback;
        }
        String parsed = parseIp(chain.get(index));
        return parsed == null ? fallback : parsed;
    }

    /** Key for an incoming request. */
    public String keyFor(HttpServletRequest request) {
        return clientIp(request.getHeader("X-Forwarded-For"), request.getRemoteAddr());
    }

    /** True when the request may proceed. */
    public boolean allow(HttpServletRequest request) {
        long now = System.nanoTime();
        String key = keyFor(request);
        // Synchronize per limiter to make the allow/deny decision unambiguous.
        synchronized (this) {
            if (hits.size() >= MAX_KEYS) {
                hits.entrySet().removeIf(
                        entry -> now - entry.getValue().startedNanos() >= windowNanos);
            }
            Window current = hits.get(key);
            if (current == null || now - current.startedNanos() >= windowNanos) {
                hits.put(key, new Window(now, 1));
                return true;
            }
            if (current.count() >= limit) {
                hits.put(key, current);
                return false;
            }
            hits.put(key, new Window(current.startedNanos(), current.count() + 1));
            return true;
        }
    }
}
