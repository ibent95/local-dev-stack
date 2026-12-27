package com.example.controllers;

import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import com.example.shared.Response;

import java.io.IOException;
import java.io.InputStream;

/** Serves the files under src/main/webapp/static at /static/*. */
public class StaticServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = req.getPathInfo();
        if (path == null || path.contains("..") || path.contains("\\") || path.indexOf('\0') >= 0) {
            Response.text(resp, 404, "not found");
            return;
        }
        try (InputStream stream = getServletContext().getResourceAsStream("/static" + path)) {
            if (stream == null) {
                Response.text(resp, 404, "not found");
                return;
            }
            String type = getServletContext().getMimeType(path);
            resp.setContentType(type == null ? "application/octet-stream" : type);
            stream.transferTo(resp.getOutputStream());
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Response.text(resp, 405, "method not allowed");
    }
}
