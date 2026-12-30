# 08 · Template

Template ada di `templates/`, dinamai menurut **peran** dan **teknologi**:

- `svc-template-<x>` — API (mengembalikan JSON).
- `web-template-<x>` — aplikasi web ber-UI (server-rendered atau SPA).

Dan dibagi **native vs framework**:

- **Native** (teknologi web bawaan bahasa): `go` (net/http), `node` (http
  module), `python` (http.server), `java` (Servlet), `php` (front controller
  polos di php-fpm, `web-template-php`); `rust` memakai Actix Web 4 untuk
  template web dan axum untuk template API (tidak ada HTTP stdlib).
- **Framework** (template terpisah): `springboot`, `micronaut`, `quarkus`, `vaadin`, `buffalo`, `beego`, `goravel`, `laravelgo`, `laravelrust`, `express`, `flask`,
  `fastapi`, `django`, `laravel`, `symfony`, `slim`, `webman`, `cakephp`, `codeigniter`, `angular`, `react` (+ lainnya bila ditambah).

**Baseline web:** `web-template-rust` jadi acuan pola web UI bersama — halaman
yang dirender controller, SCSS yang dikompilasi ke CSS saat build, satu file
JavaScript vanilla kecil, dan endpoint health. Template ini juga mencontohkan
kontrak request/response dan generator modul controller → service → repository
→ model, serta pilihan SQL/MongoDB, cache file/database/Redis, logging sadar
`APP_ENV`, rate limiter in-memory untuk request tulis, Prometheus `/metrics`,
dan storage lokal/S3.
Native `web-template-go`, `web-template-python`, `web-template-java`, dan
`web-template-php` juga mengikuti baseline ini.

Sebagian besar berpasangan `svc-`+`web-`. Template **code-included** langsung
jalan; yang **scaffolded** menghasilkan framework asli ke `./src` lewat CLI-nya
saat pertama kali (perintah ada di README tiap template).

Lihat `templates/README.md` untuk tabel lengkap dan README tiap template.
