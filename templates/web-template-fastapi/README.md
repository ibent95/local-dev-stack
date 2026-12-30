# web-template-fastapi

FastAPI **web app** (Python framework), server-rendered HTML via Jinja2,
`uvicorn --reload` hot-reload, routed at `http://web-template-fastapi.test`.

> API counterpart: `svc-template-fastapi`. Native (no-framework) Python:
> `svc-template-python` / `web-template-python`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-fastapi.test
```

Edit `main.py` — uvicorn reloads on save. The page lives in
`templates/index.html`, with static assets under `static/` served at `/static`.
Add dependencies to `requirements.txt` and rebuild (`docker compose up -d --build`).

Endpoints:

- `/` — server-rendered HTML (accepts `?name=`)
- `POST /greet` — validates the name and redirects back (`303 See Other`)
- `/health` — plain-text `ok`
- `/docs` — FastAPI's interactive API docs

## Production image

```bash
docker build --target prod -t web-fastapi:prod .
docker run --rm -p 8080:8000 web-fastapi:prod
```
