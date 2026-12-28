package com.example.shared;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.net.URI;
import java.net.URLDecoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.SSLSocketFactory;

/**
 * Minimal Redis client over a socket using the RESP protocol (no dependency).
 * Supports redis:// and rediss:// URLs (TLS verifies the server certificate).
 */
public final class RedisService implements AutoCloseable {

    private static final String DELETE_IF_VALUE_LUA =
            "if redis.call('GET', KEYS[1]) == ARGV[1] then "
                    + "return redis.call('DEL', KEYS[1]) else return 0 end";

    private final Socket socket;
    private final InputStream input;
    private final OutputStream output;

    /** Connect, authenticate, select the database and ping; throws RedisException. */
    public RedisService(String url) {
        URI uri;
        try {
            uri = new URI(url);
        } catch (Exception error) {
            throw new RedisException("REDIS_URL must be a redis:// or rediss:// URL");
        }
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase();
        if ((!scheme.equals("redis") && !scheme.equals("rediss")) || uri.getHost() == null) {
            throw new RedisException("REDIS_URL must be a redis:// or rediss:// URL");
        }
        String host = uri.getHost();
        int port = uri.getPort() == -1 ? 6379 : uri.getPort();
        String path = uri.getPath() == null ? "" : uri.getPath().replace("/", "");
        int database = 0;
        if (!path.isEmpty()) {
            if (!path.matches("\\d+")) {
                throw new RedisException("Redis database must be a non-negative integer");
            }
            database = Integer.parseInt(path);
        }
        String username = "";
        String password = null;
        if (uri.getRawUserInfo() != null) {
            String info = uri.getRawUserInfo();
            int colon = info.indexOf(':');
            if (colon >= 0) {
                username = URLDecoder.decode(info.substring(0, colon), StandardCharsets.UTF_8);
                password = URLDecoder.decode(info.substring(colon + 1), StandardCharsets.UTF_8);
            } else {
                throw new RedisException("REDIS_URL requires a password with its username");
            }
        }
        Socket raw = null;
        try {
            raw = new Socket();
            raw.connect(new InetSocketAddress(host, port), 5000);
            raw.setSoTimeout(5000);
            if (scheme.equals("rediss")) {
                SSLSocketFactory factory = (SSLSocketFactory) SSLSocketFactory.getDefault();
                SSLSocket ssl = (SSLSocket) factory.createSocket(raw, host, port, true);
                SSLParameters parameters = ssl.getSSLParameters();
                parameters.setEndpointIdentificationAlgorithm("HTTPS");
                ssl.setSSLParameters(parameters);
                ssl.startHandshake();
                raw = ssl;
            }
            this.socket = raw;
            this.input = new BufferedInputStream(raw.getInputStream());
            this.output = raw.getOutputStream();
            if (password != null) {
                Object reply = username.isEmpty()
                        ? command("AUTH", password)
                        : command("AUTH", username, password);
                if (!"OK".equals(reply)) {
                    throw new RedisException("Redis authentication failed");
                }
            }
            if (database > 0) {
                Object reply = command("SELECT", String.valueOf(database));
                if (!"OK".equals(reply)) {
                    throw new RedisException("Redis database selection failed");
                }
            }
            if (!"PONG".equals(command("PING"))) {
                throw new RedisException("Redis ping failed");
            }
        } catch (RedisException error) {
            closeQuietly(raw);
            throw error;
        } catch (IOException error) {
            closeQuietly(raw);
            throw new RedisException("Redis connection failed: " + error.getMessage(), error);
        }
    }

    private static void closeQuietly(Socket socket) {
        if (socket != null) {
            try {
                socket.close();
            } catch (IOException ignored) {
                // ignore
            }
        }
    }

    private static byte[] toBytes(Object value) {
        if (value instanceof byte[] bytes) {
            return bytes;
        }
        if (value instanceof String text) {
            return text.getBytes(StandardCharsets.UTF_8);
        }
        return String.valueOf(value).getBytes(StandardCharsets.UTF_8);
    }

    /**
     * Send one Redis command and return its decoded reply
     * (String, byte[], Long, null or List for arrays). Throws RedisException on error replies.
     */
    public synchronized Object command(Object... args) {
        try {
            StringBuilder header = new StringBuilder();
            header.append('*').append(args.length).append("\r\n");
            output.write(header.toString().getBytes(StandardCharsets.UTF_8));
            for (Object arg : args) {
                byte[] bytes = toBytes(arg);
                output.write(("$" + bytes.length + "\r\n").getBytes(StandardCharsets.UTF_8));
                output.write(bytes);
                output.write("\r\n".getBytes(StandardCharsets.UTF_8));
            }
            output.flush();
            return readReply();
        } catch (IOException error) {
            throw new RedisException("Redis command failed: " + error.getMessage(), error);
        }
    }

    private String readLine() throws IOException {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        while (true) {
            int next = input.read();
            if (next == -1) {
                throw new EOFException("unexpected end of Redis stream");
            }
            if (next == '\r') {
                int newline = input.read();
                if (newline == '\n') {
                    return buffer.toString(StandardCharsets.UTF_8);
                }
                buffer.write(next);
                if (newline != -1) {
                    buffer.write(newline);
                }
                continue;
            }
            buffer.write(next);
        }
    }

    private Object readReply() throws IOException {
        int type = input.read();
        if (type == -1) {
            throw new EOFException("unexpected end of Redis stream");
        }
        switch (type) {
            case '+' -> {
                return readLine();
            }
            case '-' -> throw new RedisException("Redis error: " + readLine());
            case ':' -> {
                return Long.parseLong(readLine());
            }
            case '$' -> {
                int length = Integer.parseInt(readLine());
                if (length == -1) {
                    return null;
                }
                byte[] data = input.readNBytes(length);
                if (data.length != length) {
                    throw new EOFException("short Redis bulk reply");
                }
                readLine();
                return data;
            }
            case '*' -> {
                int count = Integer.parseInt(readLine());
                if (count == -1) {
                    return null;
                }
                List<Object> items = new ArrayList<>(count);
                for (int i = 0; i < count; i++) {
                    items.add(readReply());
                }
                return items;
            }
            default -> throw new RedisException("unexpected Redis reply type: " + (char) type);
        }
    }

    /** Return the stored bytes, or null when the key is missing. */
    public synchronized byte[] get(String key) {
        Object reply = command("GET", key);
        if (reply == null) {
            return null;
        }
        if (reply instanceof byte[] bytes) {
            return bytes;
        }
        if (reply instanceof String text) {
            return text.getBytes(StandardCharsets.UTF_8);
        }
        throw new RedisException("Redis GET returned an unexpected reply");
    }

    /** Store bytes with an optional TTL in seconds. */
    public synchronized void set(String key, byte[] value, Integer ttlSeconds) {
        if (ttlSeconds != null && ttlSeconds <= 0) {
            throw new IllegalArgumentException("ttl must be positive");
        }
        Object reply = ttlSeconds == null
                ? command("SET", key, value)
                : command("SET", key, value, "EX", String.valueOf(ttlSeconds));
        if (!"OK".equals(reply)) {
            throw new RedisException("Redis SET was not acknowledged");
        }
    }

    /** Delete a key. */
    public synchronized void delete(String key) {
        command("DEL", key);
    }

    /** Delete key only when its stored value equals value (atomic Lua script). */
    public synchronized boolean deleteIfValue(String key, byte[] value) {
        Object reply = command("EVAL", DELETE_IF_VALUE_LUA, "1", key, value);
        return reply instanceof Number number && number.longValue() > 0;
    }

    @Override
    public void close() {
        closeQuietly(socket);
    }
}
