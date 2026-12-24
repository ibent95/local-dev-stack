# web-template-java

Java **web app** using the native **Servlet API** (Jakarta Servlet, no
framework), server-rendered HTML, built to a WAR and run on Tomcat. Routed at
`http://web-template-java.test`.

> API counterpart: `svc-template-java`. Framework version: `web-template-springboot`.

## Run

```bash
../../scripts/run/up.sh proxy            # once
docker compose up -d                     # http://web-template-java.test (first build is slow)
```

Servlets don't hot-reload from a source mount — after editing any class,
rebuild:

```bash
docker compose up -d --build
```

## Layout

```
src/main/java/com/example/
  config/          declarative settings - env vars read and validated here
    Env.java       shared env readers and validators
    App.java       BIND_ADDR, PORT, LOG_LEVEL
    Database.java  DATABASE_URL: optional, validated URL
  bootstrap/
    Routes.java    composition root (ServletContextListener: registers routes)
  controllers/     HomeServlet, HealthServlet, StaticServlet
src/main/webapp/
  templates/       index.html (rendered by HomeServlet)
  static/          files served at /static (css/, images/)
```

Java keeps the Maven source root, so the folders sit under
`src/main/java/com/example/` instead of the repository root. A WAR has no CLI
entry point, so `bootstrap/Routes.java` replaces the `src/commands` package the
other templates have. `config/` never opens a connection: it turns env vars into
typed values and fails the deployment with the variable name when one is invalid.

## Production image

```bash
docker build --target prod -t web-java:prod .
```
