# web-template-vaadin

Vaadin **web app** (Java UI framework - Flow core is free, Apache-2.0; built on
Spring Boot 4.2) with a code-included Flow view, routed at
`http://web-template-vaadin.test` (:8080). Vaadin is a UI framework, so it's
**web-only** (no `svc-` counterpart); the API counterpart is Spring Boot.

The template mirrors the modern `web-template-rust` design with server-side Flow
HTML components, a static stylesheet/JS layer under
`src/main/resources/META-INF/resources/static/`, a theme toggle, a live
character counter, and a native form round trip.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-vaadin.test (first build is slow)
```

Edit `src/main/java/com/example/vaadin/MainView.java` for the Flow page,
`GreetController.java` for `/health` + `POST /greet`, and `AppShell.java` for
global `<head>` assets. Restart the container after Java edits
(`docker compose restart app`). The `maven-cache` volume keeps `~/.m2` warm.

Endpoints:

- `/` - Flow route (accepts `?name=`, validates max 60 chars, invalid -> 400)
- `POST /greet` - validates and redirects `303 See Other` to `/?name=...`
- `/health` - plain-text `ok`
- `/static/...` - stylesheet, script and favicon

## Frontend toolchain

`@StyleSheet`/`@JavaScript` point at runtime static resources
(`context://static/...`), so this starter needs no Vite build. If you add
Vaadin components/frontend files (`@JsModule`, `@CssImport`, `frontend/`), the
build uses Node.js **26** + npm (already installed in the build/dev images per
Vaadin 25 requirements). Generated files (`node_modules/`, `target/`,
`src/main/frontend/generated/`) are git-ignored.

## Make your own

```bash
../../lds.sh new vaadin my-web
```

## Production image

```bash
docker build --target prod -t my-web:prod .
docker run --rm -p 8080:8080 my-web:prod
```

The `prod` stage packages the executable jar from `mvn package` (the Vaadin
plugin's `build-frontend` runs at `prepare-package`) and runs it on
`eclipse-temurin:21-jre-alpine`; `vaadin-dev` is optional and excluded from the
production package.
