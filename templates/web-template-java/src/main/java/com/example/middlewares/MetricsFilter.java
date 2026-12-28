package com.example.middlewares;

import jakarta.servlet.Filter;
import jakarta.servlet.FilterChain;
import jakarta.servlet.ServletException;
import jakarta.servlet.ServletRequest;
import jakarta.servlet.ServletResponse;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import com.example.shared.Metrics;
import com.example.shared.Response;
import com.example.shared.Utility;

import java.io.IOException;

/** Counts every request around the filter chain for GET /metrics. */
public final class MetricsFilter implements Filter {

    @Override
    public void doFilter(ServletRequest request, ServletResponse response, FilterChain chain)
            throws IOException, ServletException {
        Metrics.begin();
        HttpServletRequest httpRequest = (HttpServletRequest) request;
        HttpServletResponse httpResponse = (HttpServletResponse) response;
        try {
            chain.doFilter(request, response);
        } catch (IOException | ServletException | RuntimeException | Error error) {
            Utility.utility().errorLog("unhandled error: " + error.getMessage());
            if (!httpResponse.isCommitted()) {
                try {
                    httpResponse.reset();
                } catch (IllegalStateException ignored) {
                    // response cannot be reset; still report failure
                }
                try {
                    Response.text(httpResponse, 500, "internal server error");
                } catch (IOException ignored) {
                    // client already gone
                }
            }
        } finally {
            Metrics.finish(httpRequest.getMethod(), httpResponse.getStatus());
        }
    }
}
