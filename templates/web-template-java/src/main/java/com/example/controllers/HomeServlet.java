package com.example.controllers;

import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import java.io.IOException;
import java.io.InputStream;
import java.net.InetAddress;
import java.nio.charset.StandardCharsets;

/** Renders templates/index.html with the container hostname. */
public class HomeServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String page;
        try (InputStream stream = getServletContext().getResourceAsStream("/templates/index.html")) {
            page = stream == null
                    ? "<!doctype html><title>web-template-java</title><p>template missing</p>"
                    : new String(stream.readAllBytes(), StandardCharsets.UTF_8);
        }

        String host;
        try {
            host = InetAddress.getLocalHost().getHostName();
        } catch (Exception error) {
            host = "unknown";
        }

        resp.setContentType("text/html; charset=utf-8");
        resp.getWriter().write(page.replace("{{host}}", host));
    }
}
