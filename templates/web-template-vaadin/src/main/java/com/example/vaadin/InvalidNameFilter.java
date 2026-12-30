package com.example.vaadin;

import jakarta.servlet.FilterChain;
import jakarta.servlet.ServletException;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import org.springframework.core.Ordered;
import org.springframework.core.annotation.Order;
import org.springframework.stereotype.Component;
import org.springframework.web.filter.OncePerRequestFilter;

import java.io.IOException;

// Flow renders the root page on the client, so the initial HTML request is a
// bootstrap page that always answers 200. Validate the query string here first
// so an invalid "?name=" on GET / still gets a real HTTP 400.
@Component
@Order(Ordered.HIGHEST_PRECEDENCE)
public class InvalidNameFilter extends OncePerRequestFilter {

    @Override
    protected void doFilterInternal(HttpServletRequest request, HttpServletResponse response,
            FilterChain chain) throws ServletException, IOException {
        if (!"GET".equalsIgnoreCase(request.getMethod()) || !isRootPath(request)) {
            chain.doFilter(request, response);
            return;
        }

        String[] names = request.getParameterValues("name");
        if (names != null && names.length > 1) {
            ErrorPage.write(response, "Please provide a single name.");
            return;
        }
        if (names != null && names.length == 1 && !names[0].isBlank()) {
            try {
                NameValidator.validate(names[0]);
            } catch (IllegalArgumentException ex) {
                ErrorPage.write(response, ex.getMessage());
                return;
            }
        }
        chain.doFilter(request, response);
    }

    private static boolean isRootPath(HttpServletRequest request) {
        String path = request.getRequestURI();
        String contextPath = request.getContextPath();
        if (contextPath != null && !contextPath.isEmpty() && path.startsWith(contextPath)) {
            path = path.substring(contextPath.length());
        }
        return "/".equals(path);
    }
}
