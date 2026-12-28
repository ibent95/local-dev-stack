# web-template-beego

Go + **Beego** **web app** (server-rendered HTML via Go templates) with air
hot-reload, routed at `http://web-template-beego.test`. The native
(no-framework) Go versions are `web-template-go` / `svc-template-go`.

## Run

```bash
../../scripts/run/up.sh proxy     # once (Windows cmd: ..\..\scripts\run\up.bat proxy)
docker compose up -d              # http://web-template-beego.test
```

Edit `controllers/`, `routers/`, `views/` or `static/` — air rebuilds on save.

## Layout

```
main.go            entrypoint: routers.Init() then web.Run()
conf/app.conf      Beego config (httpaddr 0.0.0.0, httpport 8080, runmode dev)
controllers/       MainController (GET /) and HealthController (GET /health)
routers/router.go  routes and /static path
views/             index.tpl (Go html/template syntax)
static/            files served from /static (css/)
.air.toml          hot reload (go build + restart)
```

Dependencies are installed in `go.mod` / `go.sum`, so the template runs as-is
after `go mod download` (already done by the Dockerfile).

## Configuration

- `conf/app.conf` — listen address, port and run mode.
- `APP_HOST`, `TZ` — read by `docker-compose.yml` from `.env`.

## Make your own

Copy into `D:\projects\Golang\my-web`, set `APP_HOST`, `docker compose up -d`.

## Backing services

`mysql:3306`, `postgres:5432`, `redis:6379`, `kafka-broker:9092`,
`meilisearch:7700`, `rustfs:9000`, `lldap:3890`, `openldap:389` on
`lds-network`.
