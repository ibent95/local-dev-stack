# 15 · Dashboard & tool data

Halaman ini membahas **panel kontrol** di `http://localhost` serta profile tool
mandiri yang ditambahkan di atas stack inti: **DrawDB** (perancangan skema),
**Apache Hop** + **Apache Superset** + **Metabase** (data warehouse & BI), **Hoppscotch**
(API client / alternatif Postman) + **Plane** (manajemen proyek), **DuckDB** + **Trino**
(mesin query analitis), **Semgrep** + **SonarQube** + **OWASP ZAP** + **Trivy**
+ **OpenVAS** (pemindaian kode & kerentanan), **code-review-graph** (kecerdasan kode AI),
**Vaultwarden** (password manager), **Mailpit** (SMTP + inbox), **Penpot**
(desain), **Instatic** (visual CMS), **OpenWA** (API WhatsApp), **RustFS**
(berbagi file), **HeadlessX** (automasi browser anti-deteksi), **Sherlock**
(pencarian username publik), **Playwright**
(pengujian End-To-End), **aplikasi LDS** (Analytics, Tasks, Wiki), **ERPNext**
(ERP di atas Frappe), **SnapOtter** + **ImgCompress** (konversi file & gambar),
**draw.io** (diagram), **LLDAP** + **OpenLDAP** (direktori LDAP),
**Prometheus** + **Grafana**
(monitoring), serta utilitas bawaan **LDS Text Diff** + **LDS Palette Generator** yang
disajikan langsung dari panel kontrol. Dua browser layanan pendukung,
`phpcacheadmin` dan `dbx`,
didokumentasikan di [13 · Profile](13-profiles.md).

## Panel kontrol — `http://localhost`

Container PHP melayani panel kontrol sebagai situs default-nya, dapat diakses di
**`http://localhost`** (tanpa perlu entri hosts). Dibuat oleh
`configs/web/dashboard/index.php` dan menampilkan, secara langsung:

- **Tool & UI web**, dikelompokkan — *Data management* (phpCacheAdmin, DBX,
  Kafka UI, LDS Kafka connector builder), *File storage* (RustFS), *Documents &
  credentials* (Tasks, Wiki, Vaultwarden), *File conversion* (SnapOtter,
  ImgCompress), *Identity (LDAP)* (LLDAP, OpenLDAP), *Messaging / Socials* (Mailpit,
  OpenWA), *Browser automation & scraping* (HeadlessX, Sherlock), *Design* (Penpot,
  DrawDB, draw.io, LDS Palette Generator), *Websites & CMS* (Instatic), *ERP &
  business* (ERPNext), *Manajemen proyek*
  (Plane), *Analytic &
  Business intelligence* (Analytics, Hop, Trino, Superset, Metabase), *Monitoring &
  observability* (Grafana, Prometheus), *Code & security
  quality scanner* (Semgrep, SonarQube, Trivy, ZAP, OpenVAS, code-review-graph), *Testing tools*
  (Playwright, Hoppscotch), *Developer utilities* (LDS Text Diff), dan *Websockets monitoring*
  (Centrifugo, MQTTX) —
  masing-masing dengan titik ●/○ status keterjangkauan.
- **Proyek** — setiap folder di `${PHP_PROJECTS_PATH}`, ditautkan ke host
  `<nama>.test`-nya.
- **Layanan pendukung** — MySQL/Postgres/Mongo/Redis/Memcached/Kafka/broker,
  diperiksa hidup/mati.
- **Docs** — panduan ini, dirender di browser pada **`http://localhost/docs.php`**
  (daftar bab di sidebar, TOC dalam halaman, prev/next, sakelar EN/ID). Struktur
  `docs/` di-mount read-only ke `/var/lds-docs` dan diubah ke HTML oleh
  `configs/web/dashboard/docs.php` + `lib/parsedown.php`, jadi mengedit `.md`
  langsung terlihat pada request berikutnya.

> Dilayani dari `/var/lds-dashboard` (di-mount **di luar** path proyek), jadi
> **bukan** sebuah proyek — tidak ada `__dashboard.test`, dan tak pernah muncul
> di daftar proyek. Tautan dan pengelompokan di sini mengikuti keluaran
> `lds hosts-sync`.

## Halaman setiap tool

Setiap tool punya halaman sendiri di bagian **Layanan** pada sidebar — profile
dan toggle, image, URL dan port, login pertama, lokasi data, serta jebakannya:

| Grup | Halaman |
| --- | --- |
| Tool data & project | [DrawDB](services/data-tools/drawdb.md) · [Apache Hop](services/data-tools/hop.md) · [Apache Superset](services/data-tools/superset.md) · [Metabase](services/data-tools/metabase.md) · [Hoppscotch](services/data-tools/hoppscotch.md) · [Plane](services/data-tools/plane.md) |
| Engine query | [DuckDB](services/databases/duckdb.md) · [Trino](services/databases/trino.md) |
| Kualitas & keamanan | [Semgrep](services/quality/semgrep.md) · [SonarQube](services/quality/sonarqube.md) · [Sherlock](services/quality/sherlock.md) · [Trivy](services/quality/trivy.md) · [OWASP ZAP](services/quality/zap.md) · [CRG](services/quality/crg.md) |
| Identitas & rahasia | [Keycloak](services/identity/keycloak.md) · [LLDAP](services/identity/lldap.md) · [OpenLDAP](services/identity/openldap.md) · [Vaultwarden](services/identity/vaultwarden.md) |
| Observability & pencarian | [Monitoring (Prometheus · Grafana · Loki · Tempo)](services/observability/monitoring.md) · [Meilisearch](services/observability/meilisearch.md) |
| Aplikasi & utilitas | [Mailpit](services/apps/mail.md) · [Penpot](services/apps/penpot.md) · [Instatic](services/apps/instatic.md) · [Analytics](services/apps/analytics.md) · [Tasks](services/apps/tasks.md) · [Wiki](services/apps/wiki.md) · [OpenWA](services/apps/openwa.md) · [RustFS](services/apps/rustfs.md) · [SnapOtter](services/apps/snapotter.md) · [ImgCompress](services/apps/imgcompress.md) · [draw.io](services/apps/drawio.md) · [HeadlessX](services/apps/headlessx.md) · [Playwright](services/apps/playwright.md) · [ERPNext](services/apps/erpnext.md) |

Cara menyambungkan semuanya ke project Anda (alamat, kredensial, metrics yang
di-scrape, client OIDC, key S3, SMTP) ada di
[19 · Memakai service LDS dari project](19-using-services.md).

## OpenVAS — companion Greenbone CE (di luar stack)

**Bukan profile.** Alternatif DAST mendalam, dibangun di atas Greenbone
Community Edition dan dikelola sebagai companion di luar stack:
`lds openvas start|stop|restart|logs|ps|pull` (`configs/openvas/` — stack
Greenbone lengkap, ~18 container, data di `data/openvas/`). Jauh lebih berat dan
lambat daripada ZAP — RAM 4+ GB, pull multi-GB, dan boot pertama menyinkronkan
feed kerentanan selama 20–60+ menit — tetapi jauh lebih dalam untuk
vulnerability management sungguhan.

- UI: **`http://localhost:9392`** (login `admin`/`admin`), TLS di `:8943`.
  Saat stack utama hidup, wrapper menerapkan overlay: web UI masuk
  `lds-network` (jadi **`openvas.test`** jalan lewat proxy LDS) dan scanner masuk
  `lds-network` + `lds-dnsnet` dengan view DNS `*.test` internal — sehingga
  `http://myapp.test` bisa dipindai langsung, sama seperti ZAP.
- Cakupannya berbeda dari ZAP: OpenVAS adalah scanner *vulnerability
  management* (berbasis feed CVE, target + scan ber-kredensial); ZAP adalah
  fuzzer aplikasi web. Menjalankan keduanya tidak masalah.

## Utilitas bawaan — LDS Text Diff & LDS Palette Generator

Tanpa profile dan tanpa container — dua halaman statis yang disajikan langsung
dari document root panel kontrol itu sendiri
(`configs/web/dashboard/tools/`, di-mount read-only ke `lds-php`):

- **LDS Text Diff** — `http://localhost/tools/diff/` — perbandingan teks kaya
  berdampingan: ketik atau tempel HTML di kedua panel; baris di-diff (LCS) dan
  kata yang berubah di-highlight (hijau penyisipan, merah penghapusan). Satu
  file mandiri, tanpa dependensi JS.
- **LDS Palette Generator** — `http://localhost/tools/palette/` — papan warna
  gaya Coolors: mode harmoni (random, analogous, komplementer, triadic,
  tetradic, monokromatik), kunci per kolom, klik kolom untuk salin HEX,
  penyetelan H/S/L dengan petunjuk kontras WCAG, ekspor HEX/RGB/HSL/var-CSS,
  `Space` menghasilkan ulang, palet diingat di `localStorage`.

Keduanya muncul di panel kontrol di bawah *Developer utilities* dan *Design*
tanpa titik keterjangkauan — keduanya tidak bisa mati selama panel itu sendiri
ter-render.

---

Lihat [12 · Port](12-ports.md) untuk peta port host dan
[13 · Profile](13-profiles.md) untuk setiap profile secara rinci.
