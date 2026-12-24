# SonarQube

**Profile** `sonarqube` · **toggle** `LDS_ENABLE_SONARQUBE` · **image** `sonarqube:community`

Server kualitas kode (bug, code smell, coverage, duplikasi, quality gate) dengan scanner one-shot dan laporan cetak lengkap di control panel.

| | |
| --- | --- |
| **Dari host** | `localhost:4544` (MCP `:4549`) |
| **Dari `lds-network`** | `sonarqube:9000` |
| **UI web** | `sonarqube.test` / `localhost:4544` |

## Mulai cepat

```bash
# scan folder
./lds.sh tools sonar .
# laporan cetak
start http://localhost/sonar-report.php
```

## Data & reset

Bind-mount `data/sonarqube/`; metadata di Postgres (`lds_sonarqube`).

Reset: `./lds.sh restart sonarqube`

## Catatan

- Browsing tanpa login secara default (`SONARQUBE_FORCE_AUTH=false` → anonim read-only); aksi admin dan scan tetap butuh autentikasi.
- Metadata di Postgres bersama `lds_sonarqube`; bootstrap check Elasticsearch dimatikan untuk Docker Desktop.
- `sonarqube-init` menyelaraskan password admin dengan `SONAR_ADMIN_PASSWORD` setiap `up`; `./lds.sh tools sonar token|reset` menyegarkan token scanner atau mengembalikan `admin/admin`.
- Project key: argumen `[key]` > `SONAR_PROJECT_KEY` > nama folder.
- Profile yang sama membawa server SonarQube MCP read-only di `127.0.0.1:4549/mcp` untuk editor.

## SonarQube MCP

Profile `sonarqube` juga menyalakan **server SonarSource MCP** resmi, sehingga
agen editor (Zed, Claude Code, Cursor, Codex…) bisa menanyai SonarQube ini tanpa
keluar dari editor.

- **Image:** `sonarsource/sonarqube-mcp` (Sonar Source-Available License 1.0 —
  bukan lisensi OSI, lihat `18-credits.md`).
- **Transport:** Streamable HTTP, hanya loopback:
  `http://127.0.0.1:4549/mcp` (juga dilayani sebagai `sonarqube-mcp.test`).
- **Auth:** Bearer token dari `SONARQUBE_TOKEN` (diisi dari `SONAR_TOKEN`);
  `SONARQUBE_READ_ONLY=true` mencegah agen mengubah status issue.
- **Health:** `http://127.0.0.1:4549/health` (satu-satunya route tanpa auth).

```json
// Zed: %APPDATA%/Zed/settings.json (Windows) atau ~/.config/zed/settings.json
{
  "context_servers": {
    "sonarqube": {
      "url": "http://127.0.0.1:4549/mcp",
      "env": { "SONAR_TOKEN": "<SONAR_TOKEN dari .env>" }
    }
  }
}
```

```bash
curl -sS -m 15 -X POST http://127.0.0.1:4549/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json,text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"verify","version":"1.0"}}}'
# harus 200 + {"result":{"capabilities":… — 401 berarti token belum diisi
```

Server butuh SonarQube sehat lebih dulu, jadi beri ~30 dtk pada cold start dan
pastikan `lds ps` menunjukkan `lds-sonarqube-mcp` **healthy**.

- Knob: `SONAR_SOURCES` (scan subdirektori), `SONAR_EXCLUSIONS`, `SONAR_QUALITYGATE_WAIT=1` (scanner keluar `3` saat gate gagal), `SONARQUBE_MEM_LIMIT` (default `4g`).
- `SONAR_ES_BOOTSTRAP_CHECKS_DISABLE=true` karena Docker Desktop tidak bisa menaikkan `vm.max_map_count`; set `false` di Linux native untuk menegakkan cek itu.
- `data/sonarqube/{data,logs,extensions}` harus bisa ditulis uid `1000` di Linux.
- Batasan Community Build: satu branch, tanpa dekorasi PR, tanpa analisis Rust.
- Tidak ada ekspor PDF bawaan — pakai laporan cetak `http://localhost/sonar-report.php`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
