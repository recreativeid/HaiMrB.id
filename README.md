# HAI Mr B.id (HAI MR B News) — Portal Berita Multiplatform

**PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)**  
`AHU-003311.AH.01.31.2022` • `NPWP. 65.141.632-455.000` • `NIB. 2204220018356` • `KBLI. 63122 & 58130`

Portal berita digital multiplatform berdesain Merah + Biru (gaya portal berita modern) yang dibangun dengan **Vue 3 + Tailwind CSS v4**, dukungan database cloud **Supabase**, penyimpanan lokal cerdas, dan opsi backend **Golang**.

---

## Identitas Perusahaan & Redaksi

- **Portal**: HAI Mr B.id (`Media Multiplatform HAI MR B News`)
- **Penerbit**: PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)
- **Pemimpin Perusahaan / Redaksi**: MOH RIFAI
- **Penasehat Hukum**: Dr. H. Harmono, SH, MH
- **Redaktur Pelaksana**: Mohammad Abdillah Farhan
- **Alamat Redaksi**: Jl. Blok V RT.003 RW.012 Desa Gegesik Kidul, Kecamatan Gegesik, Kabupaten Cirebon 45164
- **Hotline / WhatsApp**: `08138839049` / `08981256242`
- **Email**: `haimrbid@gmail.com`
- **Media Sosial**: YouTube, Instagram, Facebook, TikTok, dan X

---

## Deployment GitHub Pages & Vercel

### 1. GitHub Pages (`https://recreativeid.github.io/HaiMrB.id/`)
Repository: `https://github.com/recreativeid/HaiMrB.id`

Cara mengaktifkan deploy di GitHub:
1. Buka **Settings -> Pages** di repository GitHub `recreativeid/HaiMrB.id`.
2. Pada bagian **Build and deployment -> Source**, pilih salah satu:
   - **GitHub Actions** *(Rekomendasi — workflow otomatis `.github/workflows/deploy.yml` langsung membangun dan men-deploy `frontend/dist` setiap kali push ke branch `main`)*, **atau**
   - **Deploy from a branch** -> pilih branch **`main`** dan folder **`/ (root)`** atau **`/docs`** *(keduanya sudah berisi hasil build statis + fallback SPA siap pakai)*.

### 2. Vercel (Custom Domain `haimrb.id`)
Import repository `https://github.com/recreativeid/HaiMrB.id` di Vercel (`vercel.json` sudah terkonfigurasi otomatis untuk membangun `frontend/dist`).

---

## Login Admin CMS

Buka `/admin/login` lalu masukkan:
- **Email / Username**: `haimrbid@gmail.com` (atau `admin`)
- **Kata Sandi**: `admin123`

*(Terdapat fitur ganti email & password di menu **Ganti Email & Password**, serta auto-logout setelah 20 menit).*

---

## Menjalankan Secara Lokal

### 1. Mode Development Frontend (Vite):
```powershell
cd frontend
npm.cmd run dev
```
Buka **http://localhost:5173** di browser.

### 2. Mode Production / XAMPP:
```powershell
cd frontend
npm.cmd run build
```
Hasil build otomatis disinkronkan ke folder utama `c:\xampp\htdocs\HAI Mr B.id\` dan `docs/`, atau jalankan server Golang melalui `start-portal.bat` di **http://localhost:8080**.
