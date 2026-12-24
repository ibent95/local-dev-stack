# Meilisearch

**Profile** `search` · **toggle** `LDS_ENABLE_SEARCH` · **image** `getmeili/meilisearch:v1.55.0`

Pencarian toleran typo dan faceting — alternatif ringan OpenSearch/Elasticsearch. Hanya MIT Community Edition (tanpa SSO/sharding).

| | |
| --- | --- |
| **Dari host** | `localhost:4545` |
| **Dari `lds-network`** | `meilisearch:7700` |
| **UI admin** | `meili.test` / `localhost:4545` (dashboard + JSON API, tanpa login di dev) |

## Mulai cepat

```bash
MEILI_URL=http://meilisearch:7700
MEILI_MASTER_KEY=<MEILISEARCH_MASTER_KEY>

curl -X POST -H "Authorization: Bearer $MEILISEARCH_MASTER_KEY" \
     -H 'Content-Type: application/json' \
     -d '{"uid":"products","primaryKey":"id"}' http://localhost:4545/indexes
```

Contoh di atas tetap mengirim `Authorization: Bearer $MEILISEARCH_MASTER_KEY`;
selama autentikasi mati header itu diabaikan, jadi perintah yang sama tetap
jalan dengan atau tanpa header.

## Data & reset

Bind-mount `data/meilisearch/`.

Reset: `rm -rf data/meilisearch`

## Catatan

- Autentikasi **mati** di dev (`MEILI_MASTER_KEY` tidak diset): dashboard di `/` terbuka tanpa login dan API menjawab tanpa key (header `Authorization` apa pun diabaikan). Agar mewajibkan `Authorization: Bearer <key>`, buka komentar baris `MEILI_MASTER_KEY` di `docker-compose.yml` (16+ karakter).
- Health: `GET /health` → `{"status":"available"}`. Data persisten di `data/meilisearch`.
- Prometheus tidak bisa scrape `/metrics`-nya (endpoint butuh header API key, sedangkan static scrape config tidak bisa mengirim header) — job di `prometheus.yml` sengaja dikomentari.
- Nama profile-nya `search`, bukan `meilisearch`: `./lds.sh up search`.


## Index → dokumen → pencarian

Buat index sekali, lalu upsert dokumen dan query:

```bash
K=$MEILISEARCH_MASTER_KEY
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"uid":"products","primaryKey":"id"}' http://localhost:4545/indexes
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '[{"id":1,"name":"Keyboard"}]' http://localhost:4545/indexes/products/documents
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"q":"keybord"}' http://localhost:4545/indexes/products/search
```

Key dev adalah `lds-dev-meili-master-key-change-me` (`MEILISEARCH_MASTER_KEY` di `.env`); tidak diwajibkan selama autentikasi mati. Query typo di atas tetap menemukan *Keyboard*. Hanya MIT Community Edition yang aktif — tanpa SSO/sharding.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
