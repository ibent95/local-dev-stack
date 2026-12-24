# web-template-node

Node **web app** using the native `http` module (no framework) + TypeScript,
server-rendered HTML, tsx watch hot-reload, routed at
`http://web-template-node.test`.

> API counterpart: `svc-template-node`. Framework version: `web-template-express`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-node.test
```

Edit `src/`, `config/`, `bootstrap/` or `templates/` — tsx restarts on save.

## Layout

```
config/            declarative settings - env vars read and validated here
  env.ts           shared env readers and validators
  app.ts           BIND_ADDR, PORT, LOG_LEVEL
  database.ts      DATABASE_URL: optional, validated URL
  index.ts         re-exports the modules above
bootstrap/         factories called by src/commands/serve.ts
  routes.ts        static files, /health and the page controller
  server.ts        bind the validated address and serve
src/
  commands/        serve
  controllers/     HTTP handlers (page + health)
  index.ts         entry point
templates/         index.html (read once at startup)
static/            files served from /static (css/, images/)
```

`config/` never opens a connection: it turns env vars into typed values and
exits with the failing variable name when one is invalid.

## Build check

```bash
docker run --rm -v "$(cygpath -m "$PWD")":/app -w /app lds/node-dev:26.3 sh -c "npm install && npx tsc --noEmit"
```

## Production image

```bash
docker build --target prod -t web-node:prod .
```
