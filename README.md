# HAI Mr B.id — Portal Berita Multiplatform (100% Pure Rust)

Portal Berita Resmi **PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)**  
`AHU-003311.AH.01.31.2022` &bull; `NPWP. 65.141.632-455.000` &bull; `NIB. 2204220018356` &bull; `KBLI. 63122 & 58130`

## Arsitektur 100% Rust
Proyek ini ditulis ulang sepenuhnya menggunakan **Rust** (tanpa Node/Vue dan tanpa Golang) dengan tata letak **Merah & Biru** modern bergaya meja redaksi multiplatform (`Signal Red #D90429` + `Royal Blue #0A2463`):
- `frontend-wasm` (`haimrb-wasm`): Aplikasi web SPA Client-Side Rendering berbasis **Rust WebAssembly** (`wasm-bindgen` + `web-sys` + `serde_json`).
- `backend-server` (`haimrb-server`): HTTP API & static file server berbasis **Rust Axum + Tokio**.
- `xtask`: Build orchestrator murni Rust yang mengompilasi WASM, menjalankan `wasm-bindgen`, menghasilkan HTML/SEO manifests (`sitemap.xml`, `news-sitemap.xml`, `rss.xml`), serta menyinkronkan aset ke `dist/`, root `/`, dan `docs/` untuk GitHub Pages.

## Fitur Utama (30 Kanal & Desk)
- Beranda (`3-6-3` Meja Redaksi Asimetris), Breaking News, Berita Baru, Berita Populer, Berita Foto, Berita Video (termasuk **Video Bumper Logo Official**).
- Kanal Berita Lengkap: Daerah, Nasional, Seni, Budaya, Pariwisata, Sejarah, Kuliner, Kerajinan, Pendidikan, Kesehatan, Ekonomi, Politik, Hukum, Pemerintahan, Pertanian, Ling. Hidup, Perempuan, Anak Muda, Teknologi, Sosial, Profil, Opini, Olahraga, dan Indeks Berita.
- Halaman Kelembagaan PT HAI Cirebon: Profil Perusahaan, Susunan Redaksi (21 personel), Kode Etik Jurnalistik, Pedoman Media Siber, Kebijakan Privasi, Disclaimer, dan Dewan Pers.
- Ruang Redaksi / CMS Admin (`/admin/login`) terintegrasi di WASM (`localStorage`).

## Build & Jalankan Lokal
```powershell
# 1. Build WebAssembly + static assets (dist/, root /, dan docs/)
cargo run --release -p xtask -- build

# 2. Jalankan Rust Axum Server (port 8080)
cargo run --release -p haimrb-server
```

## Kontak Redaksi
- **Alamat**: Jl. Blok V RT.003 RW.012 Desa Gegesik Kidul Kecamatan Gegesik Kabupaten Cirebon 45164
- **WhatsApp / Hotline**: `08138839049` / `08981256242`
- **Email**: `haimrbid@gmail.com`
