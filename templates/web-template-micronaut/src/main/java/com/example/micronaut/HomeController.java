package com.example.micronaut;

import io.micronaut.http.HttpHeaders;
import io.micronaut.http.HttpRequest;
import io.micronaut.http.HttpResponse;
import io.micronaut.http.HttpStatus;
import io.micronaut.http.MediaType;
import io.micronaut.http.annotation.Body;
import io.micronaut.http.annotation.Controller;
import io.micronaut.http.annotation.Get;
import io.micronaut.http.annotation.Post;
import io.micronaut.http.annotation.Produces;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.UnsupportedEncodingException;
import java.net.InetAddress;
import java.net.URLEncoder;
import java.net.UnknownHostException;
import java.nio.charset.StandardCharsets;
import java.util.Map;

@Controller("/")
public class HomeController {

    private static final String PAGE = loadPage();

    @Get("/health")
    @Produces(MediaType.TEXT_PLAIN)
    public HttpResponse<String> health() {
        return HttpResponse.ok("ok");
    }

    @Get("/")
    @Produces(MediaType.TEXT_HTML)
    public HttpResponse<String> index(HttpRequest<?> request) {
        String rawName = request.getParameters().get("name");
        String name = "";
        String error = null;
        if (rawName != null && !rawName.trim().isEmpty()) {
            try {
                name = validateName(rawName);
            } catch (IllegalArgumentException ex) {
                error = ex.getMessage();
            }
        }
        return renderPage(name, error, error == null ? HttpStatus.OK : HttpStatus.BAD_REQUEST);
    }

    // Minimal form handler: validate the input, then redirect back to `GET /`
    // with the name in the query string (Post/Redirect/Get).
    @Post(value = "/greet", consumes = MediaType.APPLICATION_FORM_URLENCODED)
    public HttpResponse<?> greet(@Body Map<String, String> form) {
        String rawName = form == null ? null : form.get("name");
        try {
            String name = validateName(rawName);
            String location = "/?name=" + encodeQuery(name);
            return HttpResponse.status(HttpStatus.SEE_OTHER)
                    .header(HttpHeaders.LOCATION, location);
        } catch (IllegalArgumentException ex) {
            return renderPage("", ex.getMessage(), HttpStatus.BAD_REQUEST);
        }
    }

    private static HttpResponse<String> renderPage(String name, String error, HttpStatus status) {
        String displayName = name.isEmpty() ? "world" : name;
        String html = PAGE
                .replace("{{host}}", escapeHtml(hostname()))
                .replace("{{display_name}}", escapeHtml(displayName))
                .replace("{{name}}", escapeHtml(name))
                .replace("{{result_block}}", resultBlock(name))
                .replace("{{error_block}}", errorBlock(error));
        return HttpResponse.<String>status(status)
                .contentType(MediaType.TEXT_HTML_TYPE)
                .body(html);
    }

    private static String resultBlock(String name) {
        if (name.isEmpty()) {
            return "";
        }
        return "<p class=\"result\" role=\"status\">\n"
                + "        The controller received <strong>" + escapeHtml(name) + "</strong> and redirected back\n"
                + "        here with the query string, so a refresh repeats it safely.\n"
                + "      </p>";
    }

    private static String errorBlock(String error) {
        if (error == null) {
            return "";
        }
        return "<p class=\"result result--error\" role=\"alert\">" + escapeHtml(error) + "</p>";
    }

    private static String validateName(String rawName) {
        String name = rawName == null ? "" : rawName.trim();
        if (name.isEmpty()) {
            throw new IllegalArgumentException("Please enter a name.");
        }
        if (name.codePointCount(0, name.length()) > 60) {
            throw new IllegalArgumentException("Please use 60 characters or fewer.");
        }
        return name;
    }

    private static String encodeQuery(String value) {
        try {
            return URLEncoder.encode(value, StandardCharsets.UTF_8.name()).replace("+", "%20");
        } catch (UnsupportedEncodingException error) {
            throw new IllegalStateException("UTF-8 is not supported", error);
        }
    }

    private static String hostname() {
        try {
            return InetAddress.getLocalHost().getHostName();
        } catch (UnknownHostException ignored) {
            return "unknown";
        }
    }

    private static String escapeHtml(String value) {
        return value.replace("&", "&amp;")
                .replace("<", "&lt;")
                .replace(">", "&gt;")
                .replace("\"", "&quot;")
                .replace("'", "&#x27;");
    }

    private static String loadPage() {
        try (InputStream stream = HomeController.class.getResourceAsStream("/templates/index.html")) {
            if (stream == null) {
                throw new IllegalStateException("page template missing: /templates/index.html");
            }
            ByteArrayOutputStream buffer = new ByteArrayOutputStream();
            byte[] chunk = new byte[4096];
            int read;
            while ((read = stream.read(chunk)) != -1) {
                buffer.write(chunk, 0, read);
            }
            return new String(buffer.toByteArray(), StandardCharsets.UTF_8);
        } catch (IOException error) {
            throw new IllegalStateException("cannot read page template", error);
        }
    }
}
