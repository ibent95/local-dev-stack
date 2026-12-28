package com.example.middlewares;

import jakarta.servlet.Filter;
import jakarta.servlet.FilterChain;
import jakarta.servlet.ServletException;
import jakarta.servlet.ServletRequest;
import jakarta.servlet.ServletResponse;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import com.example.shared.RateLimiter;
import com.example.shared.Response;

import java.io.IOException;

/** Throttles write requests with the configured fixed-window limiter. */
public final class RateLimitFilter implements Filter {

    private final RateLimiter limiter;

    public RateLimitFilter(RateLimiter limiter) {
        this.limiter = limiter;
    }

    @Override
    public void doFilter(ServletRequest request, ServletResponse response, FilterChain chain)
            throws IOException, ServletException {
        HttpServletRequest httpRequest = (HttpServletRequest) request;
        HttpServletResponse httpResponse = (HttpServletResponse) response;
        if (RateLimiter.isWriteMethod(httpRequest.getMethod()) && !limiter.allow(httpRequest)) {
            Response.text(httpResponse, 429, "too many requests");
            return;
        }
        chain.doFilter(request, response);
    }
}
