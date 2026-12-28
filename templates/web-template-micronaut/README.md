# web-template-micronaut

Micronaut **web app** (Java, server-rendered HTML), dev run with
`mvn compile exec:java` on `lds/java-dev`, routed at
`http://web-template-micronaut.test` (:8080).

The Maven project and a shaded runnable jar are included — no external
scaffold step. The API counterpart is `svc-template-micronaut` (JSON).

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-micronaut.test
```

Layout:

```
pom.xml                                  Micronaut 3 / Maven (fat jar + exec)
src/main/java/com/example/micronaut/     Application + HomeController
src/main/resources/application.properties
```

The dev container runs `mvn compile exec:java`; after editing Java, restart the
service (`docker compose restart app`) to pick up the change.

## Production image

```bash
docker build --target prod -t my-micronaut:prod .
docker run --rm -p 8080:8080 my-micronaut:prod
```

The prod stage copies the shaded `target/app.jar` and runs it on a JRE 21 image.