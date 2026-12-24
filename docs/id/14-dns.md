# 14 · Meresolusi `*.test` (DNS)

Agar `http://<nama>.test` terbuka di browser, OS host harus meresolusi
`<nama>.test` ke `127.0.0.1` (tempat proxy mendengarkan). Ada dua cara:

<table>
<thead>
<tr>
<th>Pendekatan</th>
<th>Mencakup</th>
<th>Cocok untuk</th>
</tr>
</thead>
<tbody>
<tr>
<td>**DNS adapter → `127.0.0.1`** (container `dns`)</td>
<td>**semua** `*.test`, kini + nanti, wildcard</td>
<td>pemakaian harian — set sekali, lupakan</td>
</tr>
<tr>
<td>**`lds hosts-sync`** (berkas hosts)</td>
<td>hanya nama yang ditulisnya (folder PHP, proyek stack lain, UI stack)</td>
<td>coba cepat / mesin terkunci yang tak bisa ubah DNS</td>
</tr>
</tbody>
</table>

Berkas hosts **tidak bisa wildcard**, jadi setiap host `.test` baru perlu
sync ulang. Mengarahkan DNS adapter ke container `dns` adalah opsi wildcard dan
yang sebaiknya dipilih.

---

## Opsi A — arahkan DNS adapter ke `127.0.0.1` (disarankan)

Container `dns` (dnsmasq, dijalankan profile `proxy`/`php`) menjawab `*.test` →
`127.0.0.1` dan **meneruskan sisanya ke upstream** (`8.8.8.8`, `1.1.1.1`),
sehingga DNS internet normal tetap jalan.

> ⚠️ **Catatan penting:** begitu DNS adapter Anda `127.0.0.1`, *semua* resolusi
> nama lewat container itu. Ia hanya menjawab selama container `dns` stack
> **berjalan** — jika Anda `lds down`/`lds stop`, internet "berhenti resolve"
> sampai Anda menjalankannya lagi atau mengembalikan setelan DNS. Biarkan
> `proxy`/`php` tetap hidup saat bekerja, atau pakai Opsi B untuk pemakaian
> sesekali.

### Windows — Settings (GUI)

1. **Settings → Network & Internet** → adapter aktif (**Wi-Fi** atau
   **Ethernet**).
2. Cari **DNS server assignment** → **Edit**.
3. Ubah **Automatic (DHCP)** → **Manual**, aktifkan **IPv4**.
4. **Preferred DNS:** `127.0.0.1`. Biarkan Alternate kosong. **Save**.
5. Bersihkan cache agar jawaban lama hilang:
   ```
   ipconfig /flushdns
   ```

### Windows — PowerShell (jalankan sebagai Administrator)

```powershell
# Lihat adapter dan pilih yang "Up":
Get-NetAdapter

# Arahkan DNS-nya ke container dns (ganti "Wi-Fi" dengan nama adapter Anda):
Set-DnsClientServerAddress -InterfaceAlias "Wi-Fi" -ServerAddresses 127.0.0.1
Clear-DnsClientCache
```

**Kembalikan** ke DNS otomatis (DHCP) kapan saja:

```powershell
Set-DnsClientServerAddress -InterfaceAlias "Wi-Fi" -ResetServerAddresses
Clear-DnsClientCache
```

### Verifikasi

```powershell
nslookup app.test 127.0.0.1     # -> Address: 127.0.0.1
ping centrifugo.test            # -> balasan dari 127.0.0.1
```

> `nslookup app.test` *tanpa* `127.0.0.1` di belakang menanyakan DNS normal Anda,
> bukan container — jadi selalu sertakan `127.0.0.1` saat menguji, atau cukup buka
> URL-nya di browser.

### Port 53 harus bebas

Container `dns` mempublikasikan UDP/TCP **53** di host. Jika ada yang sudah
memakainya (jarang di Windows desktop; kadang Internet Connection Sharing atau
resolver lokal), `lds up` gagal bind. Bebaskan, atau ubah `DNS_HOST_PORT` di
`.env` — meski resolver OS selalu menanyakan port 53, jadi port non-53 hanya
berguna bila Anda mengarahkan alat tertentu ke sana. Cara termudah: hentikan
apa pun yang memakai 53.

---

## Opsi B — `lds hosts-sync` (fallback berkas hosts)

Tanpa ubah DNS; menulis baris `127.0.0.1 <nama>.test` ke berkas hosts yang
benar-benar dibaca resolver OS. Di Windows itu
`C:\Windows\System32\drivers\etc\hosts`, yang hanya boleh ditulis
**Administrator**:

- `scripts\run\hosts-sync.bat` **menjalankan ulang dirinya lewat UAC** bila belum
  elevated, lalu mem-flush cache DNS setelah selesai.
- `./lds.sh hosts-sync` dari Git Bash menyasar berkas Windows yang sama (bukan
  `/etc/hosts` bawaan Git yang tidak dibaca program Windows lain). Git Bash
  tanpa elevasi akan menampilkan satu perintah yang harus dijalankan, bukan
  gagal diam-diam. Linux/macOS tetap menulis `/etc/hosts` via `sudo`.

```
lds hosts-sync
```

Ia menulis satu entri per folder proyek PHP di bawah `PHP_PROJECTS_PATH`, satu
per proyek Go/Rust/Node/Python/Java (di bawah `GO_`/`RUST_`/`NODE_`/`PYTHON_`/
`JAVA_` `PROJECTS_PATH`) yang `.env`-nya men-set `APP_HOST` atau compose-nya
men-set `VIRTUAL_HOST`, plus UI web / dashboard broker stack, dikelompokkan
per kategori: `cache.test`,
`db.test`, `vaultwarden.test`, `auth.test` (Keycloak), `meili.test`
(Meilisearch), `prometheus.test`, `grafana.test`, `loki.test`, `tempo.test`,
`centrifugo.test`, `mqtt.test`, `ws.test`, dan UI tool lainnya. **Jalankan ulang
setiap kali menambah proyek atau mengaktifkan profil baru** — berkas hosts tak
punya wildcard, jadi nama baru tidak tercakup sampai sync lagi. Entri untuk
service yang profilnya mati tidak masalah (proxy hanya belum punya tujuan ke
sana).

---

## macOS / Linux (singkat)

- **DNS adapter:** set DNS network service ke `127.0.0.1` (macOS: *System
  Settings → Network → Details → DNS*; Linux: NetworkManager / `resolv.conf` /
  `systemd-resolved`, tergantung distro).
- **Berkas hosts:** `sudo ./lds.sh hosts-sync` menulis entri yang sama ke
  `/etc/hosts`.

Catatan wildcard dan "biarkan container `dns` berjalan" berlaku sama di setiap OS.
