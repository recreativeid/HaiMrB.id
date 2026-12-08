# HAI Mr B.id — Portal Berita Multiplatform (100% Pure Rust)

Portal Berita Resmi **PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)**  
`AHU-003311.AH.01.31.2022` &bull; `NPWP. 65.141.632-455.000` &bull; `NIB. 2204220018356` &bull; `KBLI. 63122 & 58130`

## Arsitektur 100% Rust
Proyek ini menggunakan **Rust** dengan tata letak editorial yang diadaptasi dari [Japakeh Post](https://github.com/recreativeid/-japokeh), dengan konsep **merah + biru** sesuai form HAI: merah `#C8102E`, biru `#0B3C9D`, navy `#082567`, dan kartu putih. Logo, konten, kontak, dan identitas perusahaan milik **HAI Mr B.id**.
- `frontend-wasm` (`haimrb-wasm`): Aplikasi web SPA Client-Side Rendering berbasis **Rust WebAssembly** (`wasm-bindgen` + `web-sys` + `serde_json`).
- `backend-server` (`haimrb-server`): HTTP API & static file server berbasis **Rust Axum + Tokio**.
- `xtask`: Build orchestrator murni Rust yang mengompilasi WASM, menjalankan `wasm-bindgen`, menghasilkan HTML/SEO manifests (`sitemap.xml`, `news-sitemap.xml`, `rss.xml`), serta menyinkronkan aset ke `dist/`, root `/`, dan `docs/` untuk GitHub Pages.

## Fitur Utama (30 Kanal & Desk)
- Video profil/bumper tampil langsung di bagian atas beranda dan halaman Profil, termasuk di ponsel. Pemutar memiliki kontrol, autoplay tanpa suara, dan tombol perbesar.
- Beranda dengan headline dan berita terpopuler (`7:5`), berita terbaru dua kolom, editorial, video, foto, dan blok rubrik; tata letak menyesuaikan layar ponsel.
- Kanal Berita Lengkap: Daerah, Nasional, Seni, Budaya, Pariwisata, Sejarah, Kuliner, Kerajinan, Pendidikan, Kesehatan, Ekonomi, Politik, Hukum, Pemerintahan, Pertanian, Ling. Hidup, Perempuan, Anak Muda, Teknologi, Sosial, Profil, Opini, Olahraga, dan Indeks Berita.
- Halaman Kelembagaan PT HAI Cirebon: Profil Perusahaan, Susunan Redaksi (21 personel), Kode Etik Jurnalistik, Pedoman Media Siber, Kebijakan Privasi, Disclaimer, dan Dewan Pers.
- Ruang Redaksi / CMS Admin (`/admin/login`) terintegrasi di WASM (`localStorage`).

## Build & Jalankan Lokal

Prasyarat: Rust stable, target `wasm32-unknown-unknown`, dan `wasm-bindgen-cli` versi `0.2.100`. Gaya dasar, `static/styles/editorial.css`, dan `static/styles/profile.css` digabungkan oleh `xtask`. Hasil build disinkronkan ke root, `dist/`, dan `docs/`, dengan versi aset otomatis untuk menghindari cache lama. Admin Pengaturan menyediakan isian pemimpin redaksi, tiga nomor WhatsApp, URL video profil, legalitas, alamat, dan media sosial. Pembaruan kontak bawaan diterapkan sekali pada penyimpanan browser lama tanpa menghapus artikel atau akun.

Untuk XAMPP, aktifkan Apache lalu buka `http://localhost/hai/` atau `http://localhost/hai/admin/login/`. Kolom login hanya menampilkan “Masukkan email / username”; tidak ada identitas akun yang diisikan otomatis oleh aplikasi.

```powershell
# 1. Build WebAssembly + static assets (dist/, root /, dan docs/)
cargo run --release -p xtask -- build

# 2. Jalankan Rust Axum Server (port 8080)
cargo run --release -p haimrb-server
```

## Kontak Redaksi
- **Alamat**: Jl. Blok V RT.003 RW.012 Desa Gegesik Kidul Kecamatan Gegesik Kabupaten Cirebon 45164
- **WhatsApp / Hotline**: `08138839049` / `08981256242` / `08891256242`
- **Email**: `haimrbid@gmail.com`
