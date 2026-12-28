package com.example.shared;

import java.time.Instant;
import java.util.Locale;

/** Leveled logging that honors LOG_LEVEL. */
public final class Log {

    private static final String[] LEVELS = {"error", "warn", "info", "debug", "trace"};
    private final int threshold;

    public Log(String level) {
        int index = 2;
        for (int i = 0; i < LEVELS.length; i++) {
            if (LEVELS[i].equalsIgnoreCase(level)) {
                index = i;
                break;
            }
        }
        this.threshold = index;
    }

    public void error(String message) {
        write("error", message);
    }

    public void warn(String message) {
        write("warn", message);
    }

    public void info(String message) {
        write("info", message);
    }

    public void debug(String message) {
        write("debug", message);
    }

    private void write(String level, String message) {
        int index = 0;
        while (index < LEVELS.length && !LEVELS[index].equals(level)) {
            index++;
        }
        if (index > threshold) {
            return;
        }
        System.out.println(Instant.now() + " " + level.toUpperCase(Locale.ROOT) + " " + message);
    }
}
