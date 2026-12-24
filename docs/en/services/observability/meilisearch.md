# Meilisearch

**Profile** `search` · **toggle** `LDS_ENABLE_SEARCH` · **image** `getmeili/meilisearch:v1.55.0`

Typo-tolerant, as-you-type search and faceting — the small alternative to OpenSearch/Elasticsearch. MIT Community Edition only (no SSO/sharding).

| | |
| --- | --- |
| **From the host** | `localhost:4545` |
| **From `lds-network`** | `meilisearch:7700` |
| **Admin UI** | `meili.test` / `localhost:4545` (dashboard + JSON API, no login in dev) |

## Quick start

```bash
MEILI_URL=http://meilisearch:7700
MEILI_MASTER_KEY=<MEILISEARCH_MASTER_KEY>

curl -X POST -H "Authorization: Bearer $MEILISEARCH_MASTER_KEY" \
     -H 'Content-Type: application/json' \
     -d '{"uid":"products","primaryKey":"id"}' http://localhost:4545/indexes
```

The examples send `Authorization: Bearer $MEILISEARCH_MASTER_KEY`; with
authentication off the server ignores that header, so the same commands work
with or without it.

## Data & reset

Bind-mounted `data/meilisearch/`.

Reset: `rm -rf data/meilisearch`

## Notes

- Authentication is **off** in dev (`MEILI_MASTER_KEY` is unset): the dashboard at `/` opens without a login and the API answers without a key (any `Authorization` header is ignored). To require `Authorization: Bearer <key>`, uncomment the `MEILI_MASTER_KEY` line in `docker-compose.yml` (16+ characters).
- Health: `GET /health` → `{"status":"available"}`. Data persists in `data/meilisearch`.
- Prometheus cannot scrape its `/metrics` (the endpoint requires the API-key header, and static scrape configs cannot send headers) — the job in `prometheus.yml` is commented out on purpose.
- The profile is named `search`, not `meilisearch`: `./lds.sh up search`.


## Index → documents → search

Create the index once, then upsert documents and query:

```bash
K=$MEILISEARCH_MASTER_KEY
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"uid":"products","primaryKey":"id"}' http://localhost:4545/indexes
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '[{"id":1,"name":"Keyboard"}]' http://localhost:4545/indexes/products/documents
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"q":"keybord"}' http://localhost:4545/indexes/products/search
```

The dev key is `lds-dev-meili-master-key-change-me` (`MEILISEARCH_MASTER_KEY` in `.env`); it is not enforced while authentication is off. The typo query above still finds *Keyboard*. Only the MIT Community Edition is enabled — no SSO/sharding.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
