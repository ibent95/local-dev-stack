package com.example.controllers;

import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import com.example.bootstrap.Services;
import com.example.shared.Response;
import com.example.shared.Utility;

import java.io.IOException;

/** Readiness probe: 200 only while the database answers. */
public class HealthServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Services services = (Services) getServletContext().getAttribute("services");
        try {
            services.database().ping();
        } catch (RuntimeException error) {
            Utility.utility().errorLog("health check failed: " + error.getMessage());
            Response.text(resp, 503, "unavailable");
            return;
        }
        Response.text(resp, 200, "ok");
    }
}
