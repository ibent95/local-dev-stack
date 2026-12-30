# web-template-quarkus

Quarkus **web app** (Java, server-rendered with Qute), live-coding via
`mvn quarkus:dev`, routed at `http://web-template-quarkus.test` (:8080).

The Maven project is included — no external scaffold step. The API counterpart
is `svc-template-quarkus` (JSON).

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-quarkus.test (live reload)
```

Layout:

```
pom.xml                                  Quarkus 3 / Maven
src/main/java/com/example/quarkus/       REST resource (Qute + /health)
src/main/resources/templates/index.html  Qute template
src/main/resources/META-INF/resources/   static assets served from /static
src/main/resources/application.properties
```

Edit the Java resource or the template; `quarkus:dev` reloads.

## Production image

```bash
docker build --target prod -t my-quarkus:prod .
docker run --rm -p 8080:8080 my-quarkus:prod
```

The prod stage builds a fast-jar and runs it on a JRE 21 image.