package com.example.quarkus;

import io.quarkus.qute.Template;
import io.quarkus.qute.TemplateInstance;
import jakarta.inject.Inject;
import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.FormParam;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.QueryParam;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;

import java.net.InetAddress;
import java.net.URI;
import java.net.URLEncoder;
import java.net.UnknownHostException;
import java.nio.charset.StandardCharsets;

@Path("/")
public class GreetingResource {

    @Inject
    Template index;

    @GET
    @Produces(MediaType.TEXT_HTML)
    public Response index(@QueryParam("name") String rawName) {
        String name = "";
        String error = null;
        if (rawName != null && !rawName.trim().isEmpty()) {
            try {
                name = validateName(rawName);
            } catch (IllegalArgumentException ex) {
                error = ex.getMessage();
            }
        }
        return renderPage(name, error,
                error == null ? Response.Status.OK : Response.Status.BAD_REQUEST);
    }

    // Minimal form handler: validate the input, then redirect back to `GET /`
    // with the name in the query string (Post/Redirect/Get).
    @POST
    @Path("/greet")
    @Consumes(MediaType.APPLICATION_FORM_URLENCODED)
    @Produces(MediaType.TEXT_HTML)
    public Response greet(@FormParam("name") String rawName) {
        try {
            String name = validateName(rawName);
            String location = "/?name="
                    + URLEncoder.encode(name, StandardCharsets.UTF_8).replace("+", "%20");
            return Response.seeOther(URI.create(location)).build();
        } catch (IllegalArgumentException ex) {
            return renderPage("", ex.getMessage(), Response.Status.BAD_REQUEST);
        }
    }

    @GET
    @Path("/health")
    @Produces(MediaType.TEXT_PLAIN)
    public String health() {
        return "ok";
    }

    private Response renderPage(String name, String error, Response.Status status) {
        TemplateInstance page = index
                .data("host", hostname())
                .data("name", name)
                .data("displayName", name.isEmpty() ? "world" : name)
                .data("hasName", !name.isEmpty())
                .data("hasError", error != null)
                .data("error", error == null ? "" : error);
        return Response.status(status)
                .type(MediaType.TEXT_HTML_TYPE.withCharset("UTF-8"))
                .entity(page.render())
                .build();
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
