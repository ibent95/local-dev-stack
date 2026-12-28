package com.example.controllers;

import jakarta.servlet.http.Cookie;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import com.example.bootstrap.Services;
import com.example.requests.GreetQuery;
import com.example.requests.GreetRequest;
import com.example.requests.RequestError;
import com.example.responses.GreetResponse;
import com.example.shared.AuthSession;
import com.example.shared.KeycloakError;
import com.example.shared.KeycloakService;
import com.example.shared.Response;
import com.example.shared.Utility;

import java.io.IOException;
import java.net.URLDecoder;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.Map;

/** Home page controller: GET / and the POST /greet round trip. */
public class HomeServlet extends HttpServlet {

    private Services services() {
        return (Services) getServletContext().getAttribute("services");
    }

    private static String path(HttpServletRequest req) {
        String uri = req.getRequestURI();
        String context = req.getContextPath();
        return context.isEmpty() ? uri : uri.substring(context.length());
    }

    private static String cookie(HttpServletRequest req, String name) {
        Cookie[] cookies = req.getCookies();
        if (cookies == null) {
            return null;
        }
        for (Cookie item : cookies) {
            if (item.getName().equals(name)) {
                return item.getValue();
            }
        }
        return null;
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = path(req);
        if (path.equals("/")) {
            renderPage(req, resp);
        } else if (path.equals("/greet")) {
            Response.text(resp, 405, "method not allowed");
        } else {
            Response.text(resp, 404, "not found");
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = path(req);
        if (path.equals("/greet")) {
            greet(req, resp);
        } else if (path.equals("/")) {
            Response.text(resp, 405, "method not allowed");
        } else {
            Response.text(resp, 404, "not found");
        }
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        methodNotAllowedOrNotFound(req, resp);
    }

    @Override
    protected void doDelete(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        methodNotAllowedOrNotFound(req, resp);
    }

    private static void methodNotAllowedOrNotFound(HttpServletRequest req,
            HttpServletResponse resp) throws IOException {
        String path = path(req);
        if (path.equals("/") || path.equals("/greet")) {
            Response.text(resp, 405, "method not allowed");
        } else {
            Response.text(resp, 404, "not found");
        }
    }

    private void renderPage(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Services services = services();
        try {
            String name = new GreetQuery(req.getParameter("name")).validatedName();
            String cookie = services.keycloak() != null
                    ? cookie(req, KeycloakService.SESSION_COOKIE)
                    : null;
            Map<String, Object> auth = AuthSession.context(cookie, services.keycloak(),
                    services.cache());
            GreetResponse page = GreetResponse.build(services.hostname(), name, auth);
            byte[] body = page.render(services.page()).getBytes(StandardCharsets.UTF_8);
            resp.setStatus(200);
            resp.setContentType("text/html; charset=utf-8");
            if (services.keycloak() != null) {
                resp.setHeader("Cache-Control", "no-store");
            }
            resp.setContentLength(body.length);
            resp.getOutputStream().write(body);
        } catch (KeycloakError error) {
            Utility.utility().errorLog("page auth error: " + error.getMessage());
            AuthServlet.writeError(resp, error);
        } catch (RequestError error) {
            Response.text(resp, error.status(), error.getMessage());
        }
    }

    private void greet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        try {
            String body = new String(req.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
            Map<String, String> fields = new LinkedHashMap<>();
            if (!body.isEmpty()) {
                for (String pair : body.split("&")) {
                    if (pair.isEmpty()) {
                        continue;
                    }
                    int separator = pair.indexOf('=');
                    String rawKey = separator < 0 ? pair : pair.substring(0, separator);
                    String rawValue = separator < 0 ? "" : pair.substring(separator + 1);
                    String key = URLDecoder.decode(rawKey, StandardCharsets.UTF_8);
                    String value = URLDecoder.decode(rawValue, StandardCharsets.UTF_8);
                    fields.put(key, value);
                }
            }
            GreetRequest greet = GreetRequest.fromFields(fields);
            String location = "/?name=" + URLEncoder.encode(greet.name(), StandardCharsets.UTF_8)
                    .replace("+", "%20");
            resp.setStatus(303);
            resp.setHeader("Location", location);
            resp.setContentLength(0);
        } catch (RequestError error) {
            Response.text(resp, error.status(), error.getMessage());
        } catch (IllegalArgumentException error) {
            Response.text(resp, 400, "invalid form");
        }
    }
}
