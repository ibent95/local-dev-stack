# web-template-python

Python **web app** using the native stdlib `http.server` (no framework),
server-rendered HTML, `watchfiles` hot-reload, routed at
`http://web-template-python.test`.

> API counterpart: `svc-template-python`. (Framework templates can be added —
> Flask / Django / FastAPI.)

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-python.test
```

Edit `main.py`, `src/`, `config/`, `bootstrap/` or `templates/` — watchfiles
restarts on save.

## Layout

```
config/            declarative settings - env vars read and validated here
  env.py           shared env readers and validators
  app.py           BIND_ADDR, PORT, LOG_LEVEL
  database.py      DATABASE_URL: optional, validated URL
  __init__.py      re-exports the modules above
bootstrap/         factories called by src/commands/serve.py
  routes.py        static files, /health and the page controller
  server.py        bind the validated address and serve
src/
  commands/        serve
  controllers/     HTTP handlers (page + health)
templates/         index.html (read once at startup)
static/            files served from /static (css/, images/)
```

`config/` never opens a connection: it turns env vars into typed values and
exits with the failing variable name when one is invalid.

## Build check

```bash
docker run --rm -v "$(cygpath -m "$PWD")":/app -w /app lds/python-dev:3.14 python -m compileall -q .
```

## Production image

```bash
docker build --target prod -t web-python:prod .
```
