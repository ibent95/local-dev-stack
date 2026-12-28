package com.example.micronaut;

import io.micronaut.http.HttpResponse;
import io.micronaut.http.MediaType;
import io.micronaut.http.annotation.Controller;
import io.micronaut.http.annotation.Get;

import java.net.InetAddress;
import java.net.UnknownHostException;

@Controller("/")
public class HomeController {

    @Get("/health")
    public HttpResponse<String> health() {
        return HttpResponse.ok("ok");
    }

    @Get("/")
    public HttpResponse<String> index() {
        String host = "unknown";
        try {
            host = InetAddress.getLocalHost().getHostName();
        } catch (UnknownHostException ignored) {
            // keep the fallback
        }
        String html = "<!doctype html>"
                + "<html lang=\"en\"><head><meta charset=\"utf-8\">"
                + "<title>web-template-micronaut</title>"
                + "<style>body{font:16px/1.6 system-ui,sans-serif;max-width:40rem;margin:4rem auto;padding:0 1rem}</style>"
                + "</head><body>"
                + "<h1>web-template-micronaut</h1>"
                + "<p>Hello from a Micronaut server-rendered page.</p>"
                + "<p>Host: <code>" + host + "</code></p>"
                + "</body></html>";
        return HttpResponse.ok(html).contentType(MediaType.TEXT_HTML);
    }
}