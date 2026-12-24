package com.example.controllers;

import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import java.io.IOException;
import java.net.InetAddress;
import java.util.Map;

import com.example.shared.Utility;

/** Returns the service identity as JSON. */
public class ApiServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String host;
        try {
            host = InetAddress.getLocalHost().getHostName();
        } catch (Exception error) {
            host = "unknown";
        }

        // Backing services on lds-network: mysql:3306 postgres:5432 redis:6379 ...
        Utility.utility().send(resp, Utility.utility().ok(
                Map.<String, Object>of(
                        "service", "svc-template-java",
                        "message", "Hello from Java Servlet",
                        "hostname", host),
                "OK"));
    }
}
