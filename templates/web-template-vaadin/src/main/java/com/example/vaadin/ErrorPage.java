package com.example.vaadin;

import jakarta.servlet.http.HttpServletResponse;
import org.springframework.http.HttpStatus;
import org.springframework.http.MediaType;
import org.springframework.http.ResponseEntity;

import java.io.IOException;
import java.nio.charset.StandardCharsets;

// Styled 400 page shared by Spring MVC (POST /greet) and the request filter.
final class ErrorPage {

    private ErrorPage() {
    }

    static ResponseEntity<String> badRequest(String message) {
        return ResponseEntity.status(HttpStatus.BAD_REQUEST)
                .contentType(new MediaType(MediaType.TEXT_HTML, StandardCharsets.UTF_8))
                .body(html(message));
    }

    static void write(HttpServletResponse response, String message) throws IOException {
        response.setStatus(HttpServletResponse.SC_BAD_REQUEST);
        response.setContentType("text/html;charset=UTF-8");
        response.setCharacterEncoding(StandardCharsets.UTF_8.name());
        response.getWriter().write(html(message));
    }

    static String html(String message) {
        return """
                <!doctype html>
                <html lang="en">
                <head>
                  <meta charset="utf-8">
                  <meta name="viewport" content="width=device-width, initial-scale=1">
                  <title>web-template-vaadin · invalid input</title>
                  <link rel="icon" href="/static/favicon.svg" type="image/svg+xml">
                  <link rel="stylesheet" href="/static/css/style.css">
                  <script>
                    try {
                      const theme = localStorage.getItem("theme");
                      if (theme === "light" || theme === "dark") {
                        document.documentElement.dataset.theme = theme;
                      }
                    } catch (_) {}
                  </script>
                </head>
                <body>
                  <a class="skip-link" href="#main">Skip to content</a>
                  <header class="site-header">
                    <div class="shell header-inner">
                      <a class="brand" href="/">
                        <span class="brand-mark" aria-hidden="true">V</span>
                        <span class="brand-name">web-template-vaadin</span>
                      </a>
                      <button class="theme-toggle" type="button" data-theme-toggle aria-label="Switch theme">
                        <span class="theme-toggle__icon" data-theme-icon aria-hidden="true">◐</span>
                        <span class="theme-toggle__label" data-theme-label>Theme</span>
                      </button>
                    </div>
                  </header>
                  <main id="main" class="shell">
                    <section class="hero" aria-labelledby="error-title">
                      <p class="eyebrow">Vaadin Flow · validation</p>
                      <h1 id="error-title">Could not greet <span class="accent">yet</span>.</h1>
                      <p class="lede">
                        The request failed validation before anything was rendered.
                      </p>
                    </section>
                    <section class="panel">
                      <p class="result result--error" role="alert">%s</p>
                      <p class="panel-copy">Go back and try a name of 60 characters or fewer.</p>
                      <a class="button" href="/">Back to home</a>
                    </section>
                  </main>
                  <script src="/static/js/app.js" defer></script>
                </body>
                </html>
                """.formatted(escapeHtml(message));
    }

    private static String escapeHtml(String value) {
        if (value == null) {
            return "";
        }
        return value
                .replace("&", "&amp;")
                .replace("<", "&lt;")
                .replace(">", "&gt;")
                .replace("\"", "&quot;")
                .replace("'", "&#39;");
    }
}
