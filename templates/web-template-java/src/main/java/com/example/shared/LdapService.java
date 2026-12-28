package com.example.shared;

import com.unboundid.ldap.sdk.ExtendedResult;
import com.unboundid.ldap.sdk.LDAPConnection;
import com.unboundid.ldap.sdk.LDAPConnectionOptions;
import com.unboundid.ldap.sdk.LDAPException;
import com.unboundid.ldap.sdk.ResultCode;
import com.unboundid.ldap.sdk.SimpleBindRequest;
import com.unboundid.ldap.sdk.extensions.StartTLSExtendedRequest;
import com.unboundid.util.ssl.SSLUtil;

import java.net.URI;

/** LDAP connect + bind helper over the UnboundID LDAP SDK. */
public final class LdapService {

    private final com.example.config.Ldap config;

    public LdapService(com.example.config.Ldap config) {
        this.config = config;
    }

    /**
     * Connect, optionally upgrade to StartTLS and bind.
     * Bind errors never include the configured password.
     */
    public LDAPConnection connect() {
        URI uri = URI.create(config.url());
        String scheme = uri.getScheme() == null ? "ldap" : uri.getScheme().toLowerCase();
        String host = uri.getHost();
        int port = uri.getPort() == -1 ? (scheme.equals("ldaps") ? 636 : 389) : uri.getPort();
        long timeoutMillis = config.timeoutSeconds() * 1000L;
        LDAPConnectionOptions options = new LDAPConnectionOptions();
        options.setConnectTimeoutMillis((int) Math.min(Integer.MAX_VALUE, timeoutMillis));
        options.setResponseTimeoutMillis(timeoutMillis);
        SSLUtil sslUtil = new SSLUtil();
        LDAPConnection connection = null;
        try {
            if (scheme.equals("ldaps")) {
                connection = new LDAPConnection(
                        sslUtil.createSSLSocketFactory(), options, host, port);
            } else {
                connection = new LDAPConnection(options);
                connection.connect(host, port);
                if (config.starttls()) {
                    ExtendedResult result = connection.processExtendedOperation(
                            new StartTLSExtendedRequest(sslUtil.createSSLContext()));
                    if (result.getResultCode() != ResultCode.SUCCESS) {
                        throw new LdapException("LDAP StartTLS failed: "
                                + result.getDiagnosticMessage());
                    }
                }
            }
            if (config.bindDn() != null) {
                connection.bind(config.bindDn(), config.bindPassword());
            } else {
                connection.bind(new SimpleBindRequest());
            }
            return connection;
        } catch (LdapException error) {
            closeQuietly(connection);
            throw error;
        } catch (LDAPException error) {
            closeQuietly(connection);
            throw new LdapException("LDAP bind failed: " + error.getMessage());
        } catch (Exception error) {
            closeQuietly(connection);
            throw new LdapException("LDAP connection failed: " + error.getMessage());
        }
    }

    /** Connect, bind and release the connection. */
    public void probe() {
        LDAPConnection connection = connect();
        closeQuietly(connection);
    }

    private static void closeQuietly(LDAPConnection connection) {
        if (connection != null) {
            try {
                connection.close();
            } catch (Exception ignored) {
                // ignore
            }
        }
    }
}
