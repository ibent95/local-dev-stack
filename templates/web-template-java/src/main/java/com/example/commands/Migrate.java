package com.example.commands;

import com.example.config.Database;
import com.example.shared.Utility;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.PreparedStatement;
import java.sql.Statement;
import java.time.Instant;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.stream.Stream;

/** Apply migrations/*.sql once each through the configured SQL driver. */
public final class Migrate {

    private Migrate() {
    }

    public static void run() {
        Utility.configure("info");
        com.example.shared.Database database =
                new com.example.shared.Database(Database.fromEnvironment());
        database.ping();
        database.execute("CREATE TABLE IF NOT EXISTS schema_migrations ("
                + "version VARCHAR(255) PRIMARY KEY, "
                + "applied_at VARCHAR(64) NOT NULL)");
        Set<String> applied = new HashSet<>();
        for (Map<String, Object> row : database.query("SELECT version FROM schema_migrations")) {
            applied.add(String.valueOf(row.get("version")));
        }
        Path directory = Path.of("migrations");
        List<Path> files;
        if (Files.isDirectory(directory)) {
            try (Stream<Path> stream = Files.list(directory)) {
                files = stream
                        .filter(path -> Files.isRegularFile(path)
                                && path.getFileName().toString().endsWith(".sql"))
                        .sorted((left, right) -> left.getFileName().toString()
                                .compareTo(right.getFileName().toString()))
                        .toList();
            } catch (IOException error) {
                throw new IllegalStateException("cannot list migrations: " + error.getMessage(), error);
            }
        } else {
            files = List.of();
        }
        int count = 0;
        for (Path file : files) {
            String version = file.getFileName().toString();
            if (applied.contains(version)) {
                continue;
            }
            String script;
            try {
                script = Files.readString(file, StandardCharsets.UTF_8);
            } catch (IOException error) {
                throw new IllegalStateException("cannot read migration: " + file, error);
            }
            List<String> statements = com.example.shared.Database.statements(script);
            database.inTransaction(connection -> {
                try (Statement statement = connection.createStatement()) {
                    for (String sql : statements) {
                        statement.execute(sql);
                    }
                }
                try (PreparedStatement insert = connection.prepareStatement(
                        "INSERT INTO schema_migrations (version, applied_at) VALUES (?, ?)")) {
                    insert.setString(1, version);
                    insert.setString(2, Instant.now().toString());
                    insert.executeUpdate();
                }
            });
            count++;
        }
        System.out.println("migrations applied (" + count + " new)");
    }
}
