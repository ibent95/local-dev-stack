package com.example.config;

/** RATE_LIMIT_*: write-request throttling for the fixed-window limiter. */
public record RateLimit(int requests, int windowSeconds, int trustedHops) {

    /** Read RATE_LIMIT_REQUESTS, RATE_LIMIT_WINDOW_SECONDS and RATE_LIMIT_TRUSTED_HOPS. */
    public static RateLimit fromEnvironment() {
        return new RateLimit(
                Env.wholeNumber("RATE_LIMIT_REQUESTS", 60, 1),
                Env.wholeNumber("RATE_LIMIT_WINDOW_SECONDS", 60, 1),
                Env.wholeNumber("RATE_LIMIT_TRUSTED_HOPS", 0, 0));
    }
}
