package com.example.requests;

/** The redirect may omit name; an empty query is the default page. */
public record GreetQuery(String rawName) {

    /** Return the validated name, or null when absent or blank. */
    public String validatedName() {
        if (rawName == null || rawName.strip().isEmpty()) {
            return null;
        }
        return GreetRequest.validateName(rawName);
    }
}
