package com.example.requests;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;

/** Only name is accepted from the greeting form. */
public record GreetRequest(String name) {

    /** Trim and validate a name: 1 to 60 characters. */
    public static String validateName(String value) {
        String name = value == null ? "" : value.strip();
        if (name.isEmpty()) {
            throw new RequestError("Please enter a name.");
        }
        if (name.codePointCount(0, name.length()) > 60) {
            throw new RequestError("Please use 60 characters or fewer.");
        }
        return name;
    }

    /** Validate the submitted form fields. */
    public static GreetRequest fromFields(Map<String, String> fields) {
        List<String> unknown = new ArrayList<>();
        for (String key : fields.keySet()) {
            if (!"name".equals(key)) {
                unknown.add(key);
            }
        }
        if (!unknown.isEmpty()) {
            Collections.sort(unknown);
            throw new RequestError("unknown field: " + String.join(", ", unknown));
        }
        return new GreetRequest(validateName(fields.getOrDefault("name", "")));
    }
}
