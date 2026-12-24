# Sherlock

**Profile** `sherlock` · **toggle** `LDS_ENABLE_SHERLOCK` · **image** `sherlock/sherlock:0.16.0`

Cari kemungkinan akun publik berdasarkan username memakai CLI resmi Sherlock.
LDS menambahkan antarmuka web; image upstream sendiri hanya menyediakan CLI.

| | |
| --- | --- |
| **Dari host** | `localhost:4550` (terikat ke loopback) |
| **Dari `lds-network`** | `sherlock:8080` |
| **UI web** | `localhost:4550` atau `sherlock.test` melalui proxy dan DNS |
| **Login** | Tidak ada; hanya untuk lingkungan lokal/tepercaya |

## Mulai cepat

```bash
./lds.sh up sherlock
./lds.sh tools sherlock --help
./lds.sh tools sherlock USERNAME_ANDA --site GitHub --csv
```

Di Windows, gunakan `lds.bat` sebagai pengganti `./lds.sh`. CLI menjalankan
container one-shot terpisah dan tidak memerlukan layanan web yang aktif. Untuk
`sherlock.test`, layanan `proxy` dan `dns` juga harus aktif dan hostname harus
ter-resolve secara lokal.

Di UI web, masukkan username dan, bila perlu, daftar nama situs Sherlock yang
persis sesuai, dipisahkan koma. Satu pencarian web berjalan pada satu waktu;
50 pencarian web terbaru ditampilkan bersama unduhan TXT dan CSV. Username
pada formulir web dibatasi 1–64 huruf ASCII, angka, underscore, titik atau
strip, dan harus diawali huruf, angka atau underscore. CLI menerima opsi
upstream.

## Data dan konfigurasi

- Job, output, dan laporan web tersimpan di `data/sherlock/jobs/<id>/`.
  Laporan CLI secara default tersimpan di `data/sherlock/` dan tidak masuk
  riwayat web.
- Atur `LDS_ENABLE_SHERLOCK=true` di `.env` agar ikut set default.
  `SHERLOCK_HOST` dan `SHERLOCK_HOST_PORT` mengubah hostname serta port host.
- `SHERLOCK_REQUEST_TIMEOUT` (default 30 detik, rentang 1–120) dan
  `SHERLOCK_JOB_TIMEOUT` (default 900 detik, rentang 30–7200) membatasi
  pencarian web; pencarian CLI diatur terpisah melalui opsi CLI. Memori default
  `SHERLOCK_MEM_LIMIT=768m`.

## Privasi dan keterbatasan

- Setiap pencarian mengirim username ke situs eksternal. Sherlock juga dapat
  menghubungi GitHub untuk informasi situs, pengecualian, dan pemeriksaan versi.
  Hasil bisa keliru atau melewatkan situs; verifikasi kecocokan secara mandiri.
- UI **tanpa autentikasi**. Port host langsung hanya terikat ke loopback, tetapi
  layanan dapat diakses dari `lds-network` dan melalui proxy LDS, yang mungkin
  dapat diakses dari luar host. Jangan publikasikan ke jaringan tak tepercaya.
- Metadata dan laporan pencarian tetap tersimpan sampai dihapus manual.
  Perlakukan sebagai data yang berpotensi sensitif; menghentikan container
  tidak menghapusnya.

---

Kembali ke [Dashboard & tool data](../../15-data-tools.md) atau [peta port](../../12-ports.md).
