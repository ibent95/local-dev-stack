# svc-template-node

Node **API** using the native `http` module (no framework) + TypeScript, with
tsx watch hot-reload, routed at `http://svc-template-node.test`. Returns JSON.

> Web counterpart: `web-template-node`. Framework version: `svc-template-express`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://svc-template-node.test
```

Edit `src/`, `config/` or `bootstrap/` — tsx restarts on save.

## Layout

```
config/            declarative settings - env vars read and validated here
  env.ts           shared env readers and validators
  app.ts           BIND_ADDR, PORT, LOG_LEVEL
  database.ts      DATABASE_URL: optional, validated URL
  index.ts         re-exports the modules above
bootstrap/         factories called by src/commands/serve.ts
  routes.ts        static files, /health and the JSON controller
  server.ts        bind the validated address and serve
src/
  commands/        serve
  controllers/     HTTP handlers (JSON root + health)
  index.ts         entry point
static/            files served from /static (images/)
```

`config/` never opens a connection: it turns env vars into typed values and
exits with the failing variable name when one is invalid.

## Build check

```bash
docker run --rm -v "$(cygpath -m "$PWD")":/app -w /app lds/node-dev:26.3 sh -c "npm install && npx tsc --noEmit"
```

## Backing services

`mysql:3306`, `postgres:5432`, `redis:6379`, `kafka-broker:9092` on `lds-network`.

## Production image

```bash
docker build --target prod -t svc-node:prod .
```
