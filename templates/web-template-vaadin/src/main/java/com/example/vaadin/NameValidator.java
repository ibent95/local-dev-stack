package com.example.vaadin;

final class NameValidator {

    static final int MAX_NAME_LENGTH = 60;

    private NameValidator() {
    }

    static String validate(String rawName) {
        String name = rawName == null ? "" : rawName.strip();
        if (name.isEmpty()) {
            throw new IllegalArgumentException("Please enter a name.");
        }
        if (name.codePointCount(0, name.length()) > MAX_NAME_LENGTH) {
            throw new IllegalArgumentException("Please use 60 characters or fewer.");
        }
        return name;
    }
}
