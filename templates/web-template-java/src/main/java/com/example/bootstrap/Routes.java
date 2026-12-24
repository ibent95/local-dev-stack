package com.example.bootstrap;

import jakarta.servlet.ServletContext;
import jakarta.servlet.ServletContextEvent;
import jakarta.servlet.ServletContextListener;
import jakarta.servlet.annotation.WebListener;

import com.example.config.App;
import com.example.config.Database;
import com.example.controllers.HealthServlet;
import com.example.controllers.HomeServlet;
import com.example.controllers.StaticServlet;
import com.example.shared.Utility;

/**
 * Bootstrap - the composition root on this template. Tomcat calls
 * {@link #contextInitialized} once; a bad environment variable stops the
 * deployment with the failing name.
 *
 * <p>Java runs inside a container, so this class replaces the {@code
 * src/commands} entry point the other templates have.</p>
 */
@WebListener
public class Routes implements ServletContextListener {

    @Override
    public void contextInitialized(ServletContextEvent event) {
        App app = App.fromEnvironment();
        Database.fromEnvironment();
        Utility.configure(app.logLevel());

        ServletContext context = event.getServletContext();
        context.setAttribute("app", app);
        context.addServlet("health", new HealthServlet()).addMapping("/health");
        context.addServlet("static", new StaticServlet()).addMapping("/static/*");
        context.addServlet("home", new HomeServlet()).addMapping("/");
        Utility.utility().info("listening with log level " + app.logLevel());
    }
}
