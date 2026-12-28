package com.example.quarkus;

import io.quarkus.qute.Template;
import io.quarkus.qute.TemplateInstance;
import jakarta.inject.Inject;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.Produces;

import java.net.InetAddress;
import java.net.UnknownHostException;

@Path("/")
public class GreetingResource {

    @Inject
    Template hello;

    @GET
    @Produces("text/html")
    public TemplateInstance index() {
        String host = "unknown";
        try {
            host = InetAddress.getLocalHost().getHostName();
        } catch (UnknownHostException ignored) {
            // keep the fallback
        }
        return hello.data("host", host);
    }

    @GET
    @Path("/health")
    @Produces("text/plain")
    public String health() {
        return "ok";
    }
}