package com.example.demo;

import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.ResponseBody;
import org.springframework.web.servlet.ModelAndView;

import java.net.InetAddress;
import java.net.URI;
import java.net.UnknownHostException;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;

// Server-rendered web counterpart of svc-template-springboot (which returns JSON).
@Controller
public class HomeController {

    @GetMapping("/health")
    @ResponseBody
    public String health() {
        return "ok";
    }

    // Renders templates/index.html via Thymeleaf.
    @GetMapping("/")
    public ModelAndView index(@RequestParam(name = "name", required = false) String rawName) {
        String name = "";
        String error = null;
        if (rawName != null && !rawName.isBlank()) {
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
    @PostMapping("/greet")
    public Object greet(@RequestParam(name = "name", required = false) String rawName) {
        try {
            String name = validateName(rawName);
            String location = "/?name="
                    + URLEncoder.encode(name, StandardCharsets.UTF_8).replace("+", "%20");
            return ResponseEntity.status(HttpStatus.SEE_OTHER)
                    .location(URI.create(location))
                    .build();
        } catch (IllegalArgumentException ex) {
            return renderPage("", ex.getMessage(), HttpStatus.BAD_REQUEST);
        }
    }

    private static ModelAndView renderPage(String name, String error, HttpStatus status) {
        ModelAndView view = new ModelAndView("index");
        view.setStatus(status);
        view.addObject("host", hostname());
        view.addObject("name", name);
        view.addObject("displayName", name.isEmpty() ? "world" : name);
        view.addObject("error", error);
        return view;
    }

    private static String validateName(String rawName) {
        String name = rawName == null ? "" : rawName.strip();
        if (name.isEmpty()) {
            throw new IllegalArgumentException("Please enter a name.");
        }
        if (name.codePointCount(0, name.length()) > 60) {
            throw new IllegalArgumentException("Please use 60 characters or fewer.");
        }
        return name;
    }

    private static String hostname() {
        try {
            return InetAddress.getLocalHost().getHostName();
        } catch (UnknownHostException ignored) {
            return "unknown";
        }
    }
}
