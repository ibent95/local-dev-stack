# svc-template-python

Python **API** using the native stdlib `http.server` (no framework), with
`watchfiles` hot-reload, routed at `http://svc-template-python.test`. Returns JSON.

> Web counterpart: `web-template-python`. (Framework templates can be added —
> Flask / Django / FastAPI.)

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://svc-template-python.test
```

Edit `main.py`, `src/`, `config/` or `bootstrap/` — watchfiles restarts on save.

## Layout

```
config/            declarative settings - env vars read and validated here
  env.py           shared env readers and validators
  app.py           BIND_ADDR, PORT, LOG_LEVEL
  database.py      DATABASE_URL: optional, validated URL
  __init__.py      re-exports the modules above
bootstrap/         factories called by src/commands/serve.py
  routes.py        static files, /health and the JSON controller
  server.py        bind the validated address and serve
src/
  commands/        serve
  controllers/     HTTP handlers (JSON root + health)
static/            files served from /static (images/)
```

`config/` never opens a connection: it turns env vars into typed values and
exits with the failing variable name when one is invalid.

## Build check

```bash
docker run --rm -v "$(cygpath -m "$PWD")":/app -w /app lds/python-dev:3.14 python -m compileall -q .
```

## Backing services

`mysql:3306`, `postgres:5432`, `redis:6379`, `kafka-broker:9092` on `lds-network`.

## Production image

```bash
docker build --target prod -t svc-python:prod .
```
