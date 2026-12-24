# svc-template-java

Java **API** using the native **Servlet API** (Jakarta Servlet, no framework),
built to a WAR and run on Tomcat. Routed at `http://svc-template-java.test`.
Returns JSON.

> Web counterpart: `web-template-java`. Framework version: `svc-template-springboot`.

## Run

```bash
../../scripts/run/up.sh proxy            # once
docker compose up -d                     # http://svc-template-java.test (first build is slow)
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
  controllers/     ApiServlet, HealthServlet, StaticServlet
src/main/webapp/
  static/          files served at /static (images/)
```

Java keeps the Maven source root, so the folders sit under
`src/main/java/com/example/` instead of the repository root. A WAR has no CLI
entry point, so `bootstrap/Routes.java` replaces the `src/commands` package the
other templates have. `config/` never opens a connection: it turns env vars into
typed values and fails the deployment with the variable name when one is invalid.

## Backing services

`mysql:3306`, `postgres:5432`, `redis:6379`, `kafka-broker:9092` on `lds-network`.

## Production image

```bash
docker build --target prod -t svc-java:prod .
```
