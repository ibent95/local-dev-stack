package com.example.commands;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Scaffold controllers, services, repositories, models, requests, responses,
 * middlewares, enums or a connected module under src/main/java/com/example/.
 *
 * Existing files are never overwritten: the command fails before writing
 * anything if any target already exists.
 */
public final class Make {

    private static final List<String> KINDS = List.of(
            "controller", "service", "repository", "model", "request", "response",
            "middleware", "enum", "module");

    private static final Set<String> KEYWORDS = Set.of(
            "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class",
            "const", "continue", "default", "do", "double", "else", "enum", "extends", "final",
            "finally", "float", "for", "goto", "if", "implements", "import", "instanceof", "int",
            "interface", "long", "native", "new", "package", "private", "protected", "public",
            "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this",
            "throw", "throws", "transient", "try", "void", "volatile", "while", "true", "false",
            "null", "record", "sealed", "permits", "yield", "var");

    private Make() {
    }

    private static String pascal(String name) {
        StringBuilder out = new StringBuilder();
        for (String part : name.split("_")) {
            if (!part.isEmpty()) {
                out.append(Character.toUpperCase(part.charAt(0))).append(part.substring(1));
            }
        }
        return out.toString();
    }

    private static String normalizeName(String raw) {
        String name = raw.trim().toLowerCase(Locale.ROOT).replace('-', '_');
        if (!name.matches("[a-z][a-z0-9_]*")) {
            throw new IllegalArgumentException(
                    "name must start with a lowercase letter and use lowercase letters, digits, '_' or '-'");
        }
        if (name.contains("__") || name.endsWith("_")) {
            throw new IllegalArgumentException("name must not contain empty parts");
        }
        if (KEYWORDS.contains(pascal(name).toLowerCase(Locale.ROOT))) {
            throw new IllegalArgumentException("name \"" + name + "\" is a Java keyword");
        }
        return name;
    }

    private static Map<String, String> filesFor(String kind, String name) {
        String title = pascal(name);
        String base = "src/main/java/com/example/";
        Map<String, String> files = new LinkedHashMap<>();
        switch (kind) {
            case "controller" -> files.put(base + "controllers/" + title + "Servlet.java", """
                    package com.example.controllers;

                    import jakarta.servlet.http.HttpServlet;
                    import jakarta.servlet.http.HttpServletRequest;
                    import jakarta.servlet.http.HttpServletResponse;

                    import java.io.IOException;

                    /** Generated __TITLE__ handler. Register it in bootstrap/Routes.java. */
                    public class __TITLE__Servlet extends HttpServlet {

                        @Override
                        protected void doGet(HttpServletRequest req, HttpServletResponse resp)
                                throws IOException {
                            resp.setContentType("text/html; charset=utf-8");
                            resp.getWriter().write("<h1>__TITLE__</h1>");
                        }
                    }
                    """);
            case "service" -> files.put(base + "services/" + title + "Service.java", """
                    package com.example.services;

                    /** Holds the business rules for __NAME__. */
                    public class __TITLE__Service {
                    }
                    """);
            case "repository" -> files.put(base + "repositories/" + title + "Repository.java", """
                    package com.example.repositories;

                    /** Provides data access for __NAME__. */
                    public class __TITLE__Repository {
                    }
                    """);
            case "model" -> files.put(base + "models/" + title + ".java", """
                    package com.example.models;

                    /** Data model for __NAME__. Add fields for your table. */
                    public record __TITLE__(int id, String name) {
                    }
                    """);
            case "request" -> files.put(base + "requests/" + title + "Request.java", """
                    package com.example.requests;

                    /** Accepted input fields for __NAME__. */
                    public class __TITLE__Request {

                        public String name = "";
                    }
                    """);
            case "response" -> files.put(base + "responses/" + title + "Response.java", """
                    package com.example.responses;

                    /** Approved output fields for __NAME__. */
                    public record __TITLE__Response(int id, String name) {
                    }
                    """);
            case "middleware" -> files.put(base + "middlewares/" + title + ".java", """
                    package com.example.middlewares;

                    import jakarta.servlet.Filter;
                    import jakarta.servlet.FilterChain;
                    import jakarta.servlet.ServletException;
                    import jakarta.servlet.ServletRequest;
                    import jakarta.servlet.ServletResponse;

                    import java.io.IOException;

                    /** Generated middleware for __NAME__. Register it in bootstrap/Routes.java. */
                    public class __TITLE__ implements Filter {

                        @Override
                        public void doFilter(ServletRequest request, ServletResponse response,
                                FilterChain chain) throws IOException, ServletException {
                            chain.doFilter(request, response);
                        }
                    }
                    """);
            case "enum" -> files.put(base + "enums/" + title + ".java", """
                    package com.example.enums;

                    /** __TITLE__ values. */
                    public enum __TITLE__ {
                        PENDING,
                        ACTIVE
                    }
                    """);
            case "module" -> {
                files.put(base + "models/" + title + ".java", """
                        package com.example.models;

                        /** Data model for __NAME__. Add fields for your table. */
                        public record __TITLE__(int id, String name, String internalCode) {
                        }
                        """);
                files.put(base + "requests/" + title + "Request.java", """
                        package com.example.requests;

                        /** Accepted input fields for __NAME__. */
                        public class __TITLE__Request {

                            public String name = "";
                        }
                        """);
                files.put(base + "responses/" + title + "Response.java", """
                        package com.example.responses;

                        /** Approved output fields for __NAME__. */
                        public record __TITLE__Response(int id, String name) {
                        }
                        """);
                files.put(base + "repositories/" + title + "Repository.java", """
                        package com.example.repositories;

                        import com.example.models.__TITLE__;

                        import java.util.Optional;

                        /** Provides data access for __NAME__. Replace find() with a real query. */
                        public class __TITLE__Repository {

                            public Optional<__TITLE__> find(int id) {
                                return Optional.of(new __TITLE__(id, "Example", "private"));
                            }
                        }
                        """);
                files.put(base + "services/" + title + "Service.java", """
                        package com.example.services;

                        import com.example.models.__TITLE__;
                        import com.example.repositories.__TITLE__Repository;

                        import java.util.Optional;

                        /** Holds the business rules for __NAME__. */
                        public class __TITLE__Service {

                            private final __TITLE__Repository repository = new __TITLE__Repository();

                            public Optional<__TITLE__> find(int id) {
                                return repository.find(id);
                            }
                        }
                        """);
                files.put(base + "controllers/" + title + "Servlet.java", """
                        package com.example.controllers;

                        import jakarta.servlet.http.HttpServlet;
                        import jakarta.servlet.http.HttpServletRequest;
                        import jakarta.servlet.http.HttpServletResponse;

                        import com.example.models.__TITLE__;
                        import com.example.responses.__TITLE__Response;
                        import com.example.services.__TITLE__Service;
                        import com.example.shared.Utility;

                        import java.io.IOException;
                        import java.util.Optional;

                        /** Generated __TITLE__ handler. Register GET /__NAME__ in bootstrap/Routes.java. */
                        public class __TITLE__Servlet extends HttpServlet {

                            @Override
                            protected void doGet(HttpServletRequest req, HttpServletResponse resp)
                                    throws IOException {
                                Optional<__TITLE__> found = new __TITLE__Service().find(1);
                                if (found.isEmpty()) {
                                    Utility.utility().send(resp,
                                            Utility.utility().error("record not found", 404));
                                    return;
                                }
                                __TITLE__ item = found.get();
                                Utility.utility().send(resp,
                                        Utility.utility().ok(
                                                new __TITLE__Response(item.id(), item.name()), "OK"));
                            }
                        }
                        """);
            }
            default -> throw new IllegalArgumentException("unknown generator \"" + kind + "\"");
        }
        Map<String, String> rendered = new LinkedHashMap<>();
        files.forEach((path, content) -> rendered.put(path,
                content.replace("__TITLE__", title).replace("__NAME__", name)));
        return rendered;
    }

    /** Handle `make <kind> <name>`. */
    public static void run(String[] args) {
        if (args.length != 2 || !KINDS.contains(args[0].toLowerCase(Locale.ROOT))) {
            throw new IllegalArgumentException(
                    "usage: make <" + String.join("|", KINDS) + "> <name>");
        }
        String kind = args[0].toLowerCase(Locale.ROOT);
        String name = normalizeName(args[1]);
        Map<String, String> files = filesFor(kind, name);
        for (String path : files.keySet()) {
            if (Files.exists(Path.of(path))) {
                throw new IllegalStateException(path + " already exists; nothing was generated");
            }
        }
        files.forEach((path, content) -> {
            Path target = Path.of(path);
            try {
                if (target.getParent() != null) {
                    Files.createDirectories(target.getParent());
                }
                Files.writeString(target, content, StandardCharsets.UTF_8);
            } catch (IOException error) {
                throw new IllegalStateException("cannot write " + path + ": " + error.getMessage(), error);
            }
            System.out.println("created " + path);
        });
    }
}
