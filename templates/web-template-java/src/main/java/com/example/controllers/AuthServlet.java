package com.example.controllers;

import jakarta.servlet.http.Cookie;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import com.example.bootstrap.Services;
import com.example.shared.AuthSession;
import com.example.shared.Json;
import com.example.shared.KeycloakError;
import com.example.shared.KeycloakService;
import com.example.shared.Response;
import com.example.shared.Utility;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Keycloak login, callback, identity and logout handlers. */
public class AuthServlet extends HttpServlet {

    private static final Map<Integer, String> MESSAGES = Map.of(
            400, "invalid or expired login",
            401, "authentication failed",
            403, "forbidden",
            404, "auth is disabled",
            503, "authentication provider unavailable");

    private Services services() {
        return (Services) getServletContext().getAttribute("services");
    }

    private static String path(HttpServletRequest req) {
        String info = req.getPathInfo();
        return "/auth" + (info == null ? "" : info);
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

    /** Write a Keycloak failure as a plain-text response with auth-safe headers. */
    public static void writeError(HttpServletResponse resp, KeycloakError error)
            throws IOException {
        int status = error.status();
        if (status >= 500) {
            Utility.utility().errorLog("auth error: " + error.getMessage());
        }
        resp.setHeader("Cache-Control", "no-store");
        if (status == 401) {
            resp.setHeader("Referrer-Policy", "no-referrer");
        }
        Response.text(resp, status, MESSAGES.getOrDefault(status, "internal server error"));
    }

    private static void empty(HttpServletResponse resp, int status,
            Map<String, String> headers) {
        resp.setStatus(status);
        if (headers != null) {
            headers.forEach(resp::setHeader);
        }
        resp.setContentLength(0);
    }

    private static void authText(HttpServletResponse resp, int status, String message)
            throws IOException {
        resp.setHeader("Cache-Control", "no-store");
        resp.setHeader("Referrer-Policy", "no-referrer");
        Response.text(resp, status, message);
    }

    private static String first(String[] values) {
        return values == null || values.length == 0 || values[0] == null ? "" : values[0];
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = path(req);
        if (path.equals("/auth/logout")) {
            Response.text(resp, 405, "method not allowed");
            return;
        }
        Services services = services();
        if (services.keycloak() == null) {
            Response.text(resp, 404, "auth is disabled");
            return;
        }
        try {
            switch (path) {
                case "/auth/login" -> login(services, resp);
                case "/auth/callback" -> callback(services, req, resp);
                case "/auth/me" -> me(services, req, resp);
                default -> Response.text(resp, 404, "not found");
            }
        } catch (KeycloakError error) {
            writeError(resp, error);
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = path(req);
        if (!path.equals("/auth/logout")) {
            Response.text(resp, 405, "method not allowed");
            return;
        }
        Services services = services();
        if (services.keycloak() == null) {
            Response.text(resp, 404, "auth is disabled");
            return;
        }
        try {
            logout(services, req, resp);
        } catch (KeycloakError error) {
            writeError(resp, error);
        }
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Response.text(resp, 405, "method not allowed");
    }

    @Override
    protected void doDelete(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Response.text(resp, 405, "method not allowed");
    }

    private static void login(Services services, HttpServletResponse resp) {
        KeycloakService.LoginStart start = services.keycloak().begin(services.cache());
        resp.setStatus(302);
        resp.setHeader("Location", start.url());
        resp.setHeader("Cache-Control", "no-store");
        resp.setHeader("Referrer-Policy", "no-referrer");
        resp.addHeader("Set-Cookie", start.cookie());
        resp.setContentLength(0);
    }

    private static void callback(Services services, HttpServletRequest req,
            HttpServletResponse resp) throws IOException {
        KeycloakService keycloak = services.keycloak();
        if (!first(req.getParameterValues("error")).isEmpty()) {
            authText(resp, 401, MESSAGES.get(401));
            return;
        }
        String issuer = first(req.getParameterValues("iss"));
        if (!issuer.isEmpty() && !keycloak.matchesIssuer(issuer)) {
            authText(resp, 400, MESSAGES.get(400));
            return;
        }
        String sessionCookie = keycloak.complete(
                services.cache(),
                cookie(req, KeycloakService.FLOW_COOKIE),
                first(req.getParameterValues("state")),
                first(req.getParameterValues("code")),
                cookie(req, KeycloakService.SESSION_COOKIE));
        resp.setStatus(303);
        resp.setHeader("Location", "/");
        resp.setHeader("Cache-Control", "no-store");
        resp.setHeader("Referrer-Policy", "no-referrer");
        resp.addHeader("Set-Cookie", sessionCookie);
        resp.addHeader("Set-Cookie", keycloak.clearFlowCookie());
        resp.setContentLength(0);
    }

    private static void me(Services services, HttpServletRequest req, HttpServletResponse resp)
            throws IOException {
        KeycloakService keycloak = services.keycloak();
        Map<String, Object> session = AuthSession.optional(
                cookie(req, KeycloakService.SESSION_COOKIE), keycloak, services.cache());
        resp.setHeader("Cache-Control", "no-store");
        if (session == null) {
            resp.setStatus(401);
            resp.setContentLength(0);
            return;
        }
        Map<String, Object> identity = new LinkedHashMap<>();
        identity.put("subject", session.get("subject") == null ? "" : String.valueOf(session.get("subject")));
        identity.put("name", session.get("name") == null ? "" : String.valueOf(session.get("name")));
        Object roles = session.get("roles");
        if (roles instanceof List<?> list && !list.isEmpty()) {
            identity.put("roles", list);
        }
        byte[] body = Json.encode(identity).getBytes(StandardCharsets.UTF_8);
        resp.setStatus(200);
        resp.setContentType("application/json; charset=utf-8");
        resp.setContentLength(body.length);
        resp.getOutputStream().write(body);
    }

    private static void logout(Services services, HttpServletRequest req, HttpServletResponse resp)
            throws IOException {
        KeycloakService keycloak = services.keycloak();
        Map<String, String> headers = new LinkedHashMap<>();
        headers.put("Cache-Control", "no-store");
        headers.put("Referrer-Policy", "no-referrer");
        String sessionCookie = cookie(req, KeycloakService.SESSION_COOKIE);
        if (sessionCookie == null || sessionCookie.isEmpty()) {
            empty(resp, 401, headers);
            return;
        }
        String token = req.getParameter("token");
        String url = keycloak.logout(services.cache(), sessionCookie, token == null ? "" : token);
        if (url == null) {
            empty(resp, 403, headers);
            return;
        }
        headers.put("Location", url);
        headers.put("Set-Cookie", keycloak.clearSessionCookie());
        empty(resp, 303, headers);
    }
}
