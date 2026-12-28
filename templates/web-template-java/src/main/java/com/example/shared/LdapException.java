package com.example.shared;

/** An LDAP operation failed. */
public final class LdapException extends RuntimeException {

    public LdapException(String message) {
        super(message);
    }

    public LdapException(String message, Throwable cause) {
        super(message, cause);
    }
}
