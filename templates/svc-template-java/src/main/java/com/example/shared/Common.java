package com.example.shared;

import java.security.SecureRandom;
import java.util.HexFormat;
import java.util.UUID;

/** Small helpers shared by every servlet. */
public final class Common {

    private static final SecureRandom RANDOM = new SecureRandom();

    private Common() {
    }

    /** Return a random version 4 UUID. */
    public static String uuid() {
        return UUID.randomUUID().toString();
    }

    /** Return {@code length} random hexadecimal characters. */
    public static String randomCode(int length) {
        if (length < 1) {
            throw new IllegalArgumentException("length must be at least 1");
        }
        byte[] bytes = new byte[(length + 1) / 2];
        RANDOM.nextBytes(bytes);
        return HexFormat.of().formatHex(bytes).substring(0, length);
    }
}
