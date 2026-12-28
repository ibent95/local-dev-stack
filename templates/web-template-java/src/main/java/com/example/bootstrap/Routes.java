package com.example.bootstrap;

import jakarta.servlet.DispatcherType;
import jakarta.servlet.ServletContext;
import jakarta.servlet.ServletContextEvent;
import jakarta.servlet.ServletContextListener;
import jakarta.servlet.annotation.WebListener;

import com.example.config.App;
import com.example.config.Auth;
import com.example.config.Cache;
import com.example.config.Database;
import com.example.config.Keycloak;
import com.example.config.Ldap;
import com.example.config.RateLimit;
import com.example.config.Redis;
import com.example.config.Search;
import com.example.config.Storage;
import com.example.controllers.AuthServlet;
import com.example.controllers.HealthServlet;
import com.example.controllers.HomeServlet;
import com.example.controllers.MetricsServlet;
import com.example.controllers.StaticServlet;
import com.example.middlewares.MetricsFilter;
import com.example.middlewares.RateLimitFilter;
import com.example.shared.CacheBackend;
import com.example.shared.DatabaseCache;
import com.example.shared.FileCache;
import com.example.shared.Http;
import com.example.shared.KeycloakService;
import com.example.shared.LdapService;
import com.example.shared.LocalStorage;
import com.example.shared.RateLimiter;
import com.example.shared.RedisCache;
import com.example.shared.RedisService;
import com.example.shared.S3Storage;
import com.example.shared.SearchService;
import com.example.shared.StorageBackend;
import com.example.shared.Utility;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.EnumSet;

/**
 * Bootstrap - the composition root on this template. Tomcat calls
 * {@link #contextInitialized} once; a bad environment variable stops the
 * deployment with the failing name.
 *
 * <p>Java runs inside a container, so this class builds the services and
 * registers the servlets; {@code cli.php}-style commands live in
 * {@code com.example.cli.Cli} for {@code migrate} and {@code make}.</p>
 */
@WebListener
public class Routes implements ServletContextListener {

    @Override
    public void contextInitialized(ServletContextEvent event) {
        App app = App.fromEnvironment();
        Utility.configure(app.logLevel());

        DatabaseConfigHolder configs = new DatabaseConfigHolder();
        configs.database = Database.fromEnvironment();
        configs.cache = Cache.fromEnvironment();
        configs.auth = Auth.fromEnvironment();
        configs.redis = Redis.fromEnvironment(configs.cache.driver().equals("redis"));
        configs.ldap = Ldap.fromEnvironment();
        configs.storage = Storage.fromEnvironment();
        configs.throttle = RateLimit.fromEnvironment();
        configs.search = Search.fromEnvironment();
        configs.keycloak = configs.auth.enabled() ? Keycloak.fromEnvironment() : null;

        com.example.shared.Database database = new com.example.shared.Database(configs.database);
        database.ping();

        RedisService redis = configs.redis == null ? null : new RedisService(configs.redis.url());
        CacheBackend cache = switch (configs.cache.driver()) {
            case "file" -> new FileCache(configs.cache.root(), configs.cache.prefix());
            case "database" -> new DatabaseCache(database, configs.cache.prefix());
            case "redis" -> new RedisCache(
                    redis == null ? new RedisService("redis://redis:6379/0") : redis,
                    configs.cache.prefix());
            default -> throw new IllegalStateException("unsupported cache driver");
        };

        StorageBackend storage = configs.storage.driver().equals("s3")
                ? new S3Storage(configs.storage)
                : new LocalStorage(configs.storage.root());

        LdapService ldap = null;
        if (configs.ldap != null) {
            ldap = new LdapService(configs.ldap);
            ldap.probe();
        }

        Http http = Utility.utility().http();
        SearchService search = null;
        if (configs.search != null) {
            search = new SearchService(configs.search, http);
            search.ensureIndex();
        }

        KeycloakService keycloak = null;
        if (configs.keycloak != null) {
            keycloak = new KeycloakService(configs.keycloak, http);
        }

        RateLimiter limiter = new RateLimiter(
                configs.throttle.requests(),
                configs.throttle.windowSeconds(),
                configs.throttle.trustedHops());

        ServletContext context = event.getServletContext();
        String page = readPage(context);
        Services services = new Services(database, cache, redis, storage, ldap, search,
                keycloak, limiter, app.hostname(), page);
        context.setAttribute("services", services);
        context.setAttribute("app", app);

        context.addFilter("metrics", new MetricsFilter())
                .addMappingForUrlPatterns(EnumSet.of(DispatcherType.REQUEST), true, "/*");
        context.addFilter("rateLimit", new RateLimitFilter(limiter))
                .addMappingForUrlPatterns(EnumSet.of(DispatcherType.REQUEST), true, "/*");

        context.addServlet("health", new HealthServlet()).addMapping("/health");
        context.addServlet("metricsServlet", new MetricsServlet()).addMapping("/metrics");
        context.addServlet("static", new StaticServlet()).addMapping("/static/*");
        context.addServlet("auth", new AuthServlet()).addMapping("/auth/*");
        context.addServlet("home", new HomeServlet()).addMapping("/");

        Utility.utility().info("write rate limit: " + configs.throttle.requests()
                + " requests per " + configs.throttle.windowSeconds()
                + "s (trusted hops: " + configs.throttle.trustedHops() + ")");
        Utility.utility().info("listening with log level " + app.logLevel()
                + " (APP_ENV=" + app.environment() + ", debug=" + app.debug() + ")");
    }

    private static String readPage(ServletContext context) {
        try (InputStream stream = context.getResourceAsStream("/templates/index.html")) {
            if (stream == null) {
                throw new IllegalStateException("page template missing: /templates/index.html");
            }
            return new String(stream.readAllBytes(), StandardCharsets.UTF_8);
        } catch (IOException error) {
            throw new IllegalStateException("cannot read page template", error);
        }
    }

    /** Internal holder for the validated config set (keeps method size small). */
    private static final class DatabaseConfigHolder {
        Database database;
        Cache cache;
        Auth auth;
        Redis redis;
        Ldap ldap;
        Storage storage;
        RateLimit throttle;
        Search search;
        Keycloak keycloak;
    }
}
