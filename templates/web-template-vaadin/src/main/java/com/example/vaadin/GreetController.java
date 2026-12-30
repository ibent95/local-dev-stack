package com.example.vaadin;

import org.springframework.http.HttpStatus;
import org.springframework.http.MediaType;
import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.ResponseBody;

import java.net.URI;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.List;

// Plain HTTP endpoints alongside the Vaadin Flow route at "/".
@Controller
public class GreetController {

    @GetMapping(value = "/health", produces = MediaType.TEXT_PLAIN_VALUE)
    @ResponseBody
    public String health() {
        return "ok";
    }

    // Native form handler: validate, then redirect back to the Flow view with
    // the name in the query string (Post/Redirect/Get).
    @PostMapping("/greet")
    public ResponseEntity<String> greet(
            @RequestParam(name = "name", required = false) List<String> names) {
        if (names != null && names.size() > 1) {
            return ErrorPage.badRequest("Please provide a single name.");
        }
        try {
            String name = NameValidator.validate(names == null || names.isEmpty() ? null : names.get(0));
            String location = "/?name="
                    + URLEncoder.encode(name, StandardCharsets.UTF_8).replace("+", "%20");
            return ResponseEntity.status(HttpStatus.SEE_OTHER)
                    .location(URI.create(location))
                    .build();
        } catch (IllegalArgumentException ex) {
            return ErrorPage.badRequest(ex.getMessage());
        }
    }
}
