use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn workspace_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .expect("xtask must live inside workspace root")
        .to_path_buf()
}

fn run_checked(cmd: &mut Command, label: &str) {
    let status = cmd
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .unwrap_or_else(|e| panic!("Failed to spawn {}: {}", label, e));
    if !status.success() {
        panic!("{} exited with status {}", label, status);
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    if !src.exists() {
        return;
    }
    fs::create_dir_all(dst).expect("create target directory");
    for entry in fs::read_dir(src).expect("read directory") {
        let entry = entry.expect("dir entry");
        let ty = entry.file_type().expect("file type");
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy file");
        }
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn build_spa_html(page_title: &str, page_desc: &str) -> String {
    let title = xml_escape(page_title);
    let desc = xml_escape(page_desc);
    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title}</title>
  <meta name="description" content="{desc}" />
  <meta name="theme-color" content="#0A2463" />
  <meta property="og:type" content="website" />
  <meta property="og:title" content="{title}" />
  <meta property="og:description" content="{desc}" />
  <meta property="og:site_name" content="HAI Mr B.id" />
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=Newsreader:ital,opsz,wght@0,6..72,600;0,6..72,700;0,6..72,800;1,6..72,600&family=Plus+Jakarta+Sans:wght@400;500;600;700;800&family=JetBrains+Mono:wght@500;700&display=swap" rel="stylesheet" />
  <style>
    html,body{{margin:0;padding:0;background:#F4F7FC;color:#0F172A;font-family:'Plus Jakarta Sans',system-ui,-apple-system,sans-serif}}
    .rust-boot-splash{{min-height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;background:linear-gradient(135deg,#0A2463 0%,#123C94 60%,#B80C24 100%);color:#fff;text-align:center;padding:24px}}
    .rust-boot-badge{{display:inline-flex;align-items:center;gap:8px;padding:6px 14px;border-radius:999px;background:rgba(255,255,255,.14);border:1px solid rgba(255,255,255,.28);font-size:12px;font-weight:700;letter-spacing:.08em;text-transform:uppercase}}
    .rust-boot-dot{{width:8px;height:8px;border-radius:50%;background:#FF4D6A;box-shadow:0 0 0 4px rgba(255,77,106,.28)}}
    .rust-boot-title{{font-family:'Newsreader',Georgia,serif;font-size:34px;font-weight:800;letter-spacing:-.02em;margin:0}}
    .rust-boot-sub{{font-size:14px;opacity:.88;margin:0;max-width:460px}}
  </style>
  <script type="application/ld+json">
  {{
    "@context": "https://schema.org",
    "@type": "NewsMediaOrganization",
    "name": "HAI Mr B.id",
    "alternateName": "HAI MR B News Multiplatform",
    "url": "https://haimrb.id/",
    "email": "haimrbid@gmail.com",
    "telephone": "+628138839049",
    "address": {{
      "@type": "PostalAddress",
      "streetAddress": "Jl. Blok V RT.003 RW.012 Desa Gegesik Kidul Kecamatan Gegesik",
      "addressLocality": "Kabupaten Cirebon",
      "postalCode": "45164",
      "addressCountry": "ID"
    }},
    "parentOrganization": {{
      "@type": "Organization",
      "name": "PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)",
      "identifier": "AHU-003311.AH.01.31.2022"
    }}
  }}
  </script>
</head>
<body>
  <div id="app">
    <div class="rust-boot-splash">
      <div class="rust-boot-badge"><span class="rust-boot-dot"></span>HAI Mr B.id &bull; Rust WebAssembly Newsroom</div>
      <h1 class="rust-boot-title">HAI Mr B.id</h1>
      <p class="rust-boot-sub">Memuat portal berita multiplatform PT. Haji Abdullah Iman Cirebon...</p>
    </div>
  </div>
  <script type="module">
    function detectBase() {{
      const host = location.hostname.toLowerCase();
      const path = location.pathname;
      if (host.endsWith(".github.io")) {{
        const seg = path.replace(/^\/+/, "").split("/")[0];
        if (seg) return "/" + seg + "/";
      }}
      const lower = path.toLowerCase();
      for (const prefix of ["/hai%20mr%20b.id", "/hai mr b.id", "/haimrb.id"]) {{
        if (lower === prefix || lower.startsWith(prefix + "/")) {{
          return path.slice(0, prefix.length) + "/";
        }}
      }}
      return "/";
    }}
    const base = detectBase();
    const css = document.createElement("link");
    css.rel = "stylesheet";
    css.href = base + "assets/portal.css";
    document.head.appendChild(css);

    const ico = document.createElement("link");
    ico.rel = "icon";
    ico.type = "image/jpeg";
    ico.href = base + "images/logo-haimrb.jpg";
    document.head.appendChild(ico);

    try {{
      const wasmMod = await import(base + "assets/haimrb_wasm.js");
      await wasmMod.default(base + "assets/haimrb_wasm_bg.wasm");
    }} catch (err) {{
      const app = document.getElementById("app");
      if (app) {{
        app.innerHTML = `<div style="max-width:560px;margin:48px auto;padding:24px;border-radius:12px;background:#fff;border:2px solid #D90429;font-family:sans-serif"><h2 style="color:#0A2463;margin-top:0">Gagal Memuat Portal Rust WASM</h2><p style="color:#334155">${{String(err)}}</p></div>`;
      }}
    }}
  </script>
</body>
</html>
"##
    )
}

fn generate_seo_files(dist: &Path, db: &Value) {
    let base_url = "https://haimrb.id";

    let robots = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin/\n\nSitemap: {}/sitemap.xml\nSitemap: {}/news-sitemap.xml\n",
        base_url, base_url
    );
    fs::write(dist.join("robots.txt"), robots).expect("write robots.txt");

    let mut urls = vec![
        format!("  <url><loc>{}/</loc><changefreq>hourly</changefreq><priority>1.0</priority></url>", base_url),
        format!("  <url><loc>{}/indeks</loc><changefreq>hourly</changefreq><priority>0.9</priority></url>", base_url),
        format!("  <url><loc>{}/profil</loc><changefreq>monthly</changefreq><priority>0.7</priority></url>", base_url),
        format!("  <url><loc>{}/redaksi</loc><changefreq>monthly</changefreq><priority>0.7</priority></url>", base_url),
    ];

    if let Some(cats) = db.get("categories").and_then(|v| v.as_array()) {
        for cat in cats {
            if let Some(slug) = cat.get("slug").and_then(|v| v.as_str()) {
                urls.push(format!(
                    "  <url><loc>{}/kategori/{}</loc><changefreq>daily</changefreq><priority>0.8</priority></url>",
                    base_url,
                    xml_escape(slug)
                ));
            }
        }
    }

    let mut news_entries = String::new();
    let mut rss_items = String::new();

    if let Some(articles) = db.get("articles").and_then(|v| v.as_array()) {
        for art in articles {
            if art.get("status").and_then(|v| v.as_str()) != Some("published") {
                continue;
            }
            let slug = art.get("slug").and_then(|v| v.as_str()).unwrap_or("");
            let title = art.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let excerpt = art.get("excerpt").and_then(|v| v.as_str()).unwrap_or("");
            let pub_at = art
                .get("published_at")
                .and_then(|v| v.as_str())
                .unwrap_or("2026-12-08T08:00:00+07:00");
            let cat_name = art
                .get("category_name")
                .and_then(|v| v.as_str())
                .unwrap_or("Berita");

            let loc = format!("{}/berita/{}", base_url, xml_escape(slug));
            urls.push(format!(
                "  <url><loc>{}</loc><lastmod>{}</lastmod><changefreq>weekly</changefreq><priority>0.85</priority></url>",
                loc,
                xml_escape(pub_at)
            ));

            news_entries.push_str(&format!(
                "  <url>\n    <loc>{}</loc>\n    <news:news>\n      <news:publication><news:name>HAI Mr B.id</news:name><news:language>id</news:language></news:publication>\n      <news:publication_date>{}</news:publication_date>\n      <news:title>{}</news:title>\n    </news:news>\n  </url>\n",
                loc,
                xml_escape(pub_at),
                xml_escape(title)
            ));

            rss_items.push_str(&format!(
                "    <item>\n      <title>{}</title>\n      <link>{}</link>\n      <guid>{}</guid>\n      <category>{}</category>\n      <pubDate>{}</pubDate>\n      <description>{}</description>\n    </item>\n",
                xml_escape(title),
                loc,
                loc,
                xml_escape(cat_name),
                xml_escape(pub_at),
                xml_escape(excerpt)
            ));
        }
    }

    let sitemap = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{}\n</urlset>\n",
        urls.join("\n")
    );
    fs::write(dist.join("sitemap.xml"), sitemap).expect("write sitemap.xml");

    let news_sitemap = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:news=\"http://www.google.com/schemas/sitemap-news/0.9\">\n{}</urlset>\n",
        news_entries
    );
    fs::write(dist.join("news-sitemap.xml"), news_sitemap).expect("write news-sitemap.xml");

    let rss = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\">\n  <channel>\n    <title>HAI Mr B.id — Portal Berita Multiplatform</title>\n    <link>{}/</link>\n    <description>Portal Berita PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon) — Fakta Tajam, Berimbang &amp; Tepercaya</description>\n    <language>id-ID</language>\n{}  </channel>\n</rss>\n",
        base_url, rss_items
    );
    fs::write(dist.join("rss.xml"), rss).expect("write rss.xml");
}

fn generate_route_fallbacks(dist: &Path, db: &Value, default_html: &str) {
    let static_routes = [
        "admin",
        "admin/login",
        "admin/berita",
        "admin/kategori",
        "admin/video",
        "admin/komentar",
        "admin/iklan",
        "admin/redaksi",
        "admin/halaman",
        "admin/pengguna",
        "admin/akun",
        "admin/pengaturan",
        "kategori",
        "berita",
        "cari",
        "profil",
        "tentang",
        "redaksi",
        "kode-etik",
        "pedoman-media-siber",
        "privacy-policy",
        "kebijakan-privasi",
        "disclaimer",
        "dewan-pers",
        "indeks",
        "tentang-kami",
        "kontak",
    ];

    for route in static_routes {
        let dir = dist.join(route);
        fs::create_dir_all(&dir).expect("create route dir");
        fs::write(dir.join("index.html"), default_html).expect("write route index.html");
    }

    if let Some(cats) = db.get("categories").and_then(|v| v.as_array()) {
        for cat in cats {
            if let Some(slug) = cat.get("slug").and_then(|v| v.as_str()) {
                let name = cat.get("name").and_then(|v| v.as_str()).unwrap_or(slug);
                let desc = cat
                    .get("description")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Kanal berita resmi HAI Mr B.id");
                let html = build_spa_html(&format!("{} — HAI Mr B.id", name), desc);
                let dir = dist.join("kategori").join(slug);
                fs::create_dir_all(&dir).expect("create category dir");
                fs::write(dir.join("index.html"), html).expect("write category index.html");
            }
        }
    }

    if let Some(articles) = db.get("articles").and_then(|v| v.as_array()) {
        for art in articles {
            if let Some(slug) = art.get("slug").and_then(|v| v.as_str()) {
                let title = art.get("title").and_then(|v| v.as_str()).unwrap_or(slug);
                let excerpt = art
                    .get("excerpt")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Baca selengkapnya di portal HAI Mr B.id");
                let html = build_spa_html(&format!("{} | HAI Mr B.id", title), excerpt);
                let dir = dist.join("berita").join(slug);
                fs::create_dir_all(&dir).expect("create article dir");
                fs::write(dir.join("index.html"), html).expect("write article index.html");
            }
        }
    }
}

fn sync_dist_to_root_and_docs(root: &Path, dist: &Path) {
    let root_assets = root.join("assets");
    if root_assets.exists() {
        fs::remove_dir_all(&root_assets).expect("clean root assets");
    }
    let docs = root.join("docs");
    if docs.exists() {
        fs::remove_dir_all(&docs).expect("clean docs directory");
    }
    fs::create_dir_all(&docs).expect("create docs directory");

    // Copy entire dist into docs/ for GitHub Pages docs/ option
    copy_dir_recursive(dist, &docs);

    // Copy compiled web outputs to workspace root for direct GitHub Pages branch / Vercel / XAMPP
    copy_dir_recursive(&dist.join("assets"), &root_assets);
    for top_file in [
        "index.html",
        "404.html",
        ".nojekyll",
        "robots.txt",
        "sitemap.xml",
        "news-sitemap.xml",
        "rss.xml",
    ] {
        let src = dist.join(top_file);
        if src.exists() {
            fs::copy(&src, root.join(top_file)).expect("copy root output file");
        }
    }

    for folder in [
        "admin",
        "kategori",
        "berita",
        "cari",
        "profil",
        "tentang",
        "redaksi",
        "kode-etik",
        "pedoman-media-siber",
        "privacy-policy",
        "kebijakan-privasi",
        "disclaimer",
        "dewan-pers",
        "indeks",
        "tentang-kami",
        "kontak",
    ] {
        let src = dist.join(folder);
        let dst = root.join(folder);
        if dst.exists() {
            fs::remove_dir_all(&dst).expect("clean root route folder");
        }
        if src.exists() {
            copy_dir_recursive(&src, &dst);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("build");
    if mode != "build" {
        eprintln!("Usage: cargo run --release -p xtask -- build");
        std::process::exit(1);
    }

    let root = workspace_root();
    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).expect("clean dist/");
    }
    fs::create_dir_all(dist.join("assets")).expect("create dist/assets");

    println!("[xtask] 1/5 Compiling haimrb-wasm (wasm32-unknown-unknown)...");
    let mut cargo_cmd = Command::new("cargo");
    cargo_cmd
        .current_dir(&root)
        .args(["build", "--release", "--target", "wasm32-unknown-unknown", "-p", "haimrb-wasm"]);
    run_checked(&mut cargo_cmd, "cargo build haimrb-wasm");

    println!("[xtask] 2/5 Running wasm-bindgen...");
    let wasm_in = root
        .join("target")
        .join("wasm32-unknown-unknown")
        .join("release")
        .join("haimrb_wasm.wasm");
    let mut wb_cmd = Command::new("wasm-bindgen");
    wb_cmd
        .current_dir(&root)
        .args(["--target", "web", "--no-typescript", "--out-dir"])
        .arg(dist.join("assets"))
        .arg(&wasm_in);
    run_checked(&mut wb_cmd, "wasm-bindgen");

    println!("[xtask] 3/5 Copying CSS, media assets, and static config...");
    fs::copy(
        root.join("static").join("styles").join("portal.css"),
        dist.join("assets").join("portal.css"),
    )
    .expect("copy portal.css");

    for media_dir in ["images", "videos", "uploads"] {
        copy_dir_recursive(&root.join(media_dir), &dist.join(media_dir));
    }
    if root.join(".htaccess").exists() {
        fs::copy(root.join(".htaccess"), dist.join(".htaccess")).expect("copy .htaccess");
    }

    println!("[xtask] 4/5 Generating HTML shells, route fallbacks, and SEO manifests...");
    let seed_raw = fs::read_to_string(root.join("data").join("seedData.json"))
        .expect("read data/seedData.json");
    let db: Value = serde_json::from_str(&seed_raw).expect("parse data/seedData.json");

    let default_title = db
        .get("settings")
        .and_then(|s| s.get("site_title"))
        .and_then(|v| v.as_str())
        .unwrap_or("HAI Mr B.id — Portal Berita Multiplatform | PT. Haji Abdullah Iman Cirebon");
    let default_desc = db
        .get("settings")
        .and_then(|s| s.get("site_description"))
        .and_then(|v| v.as_str())
        .unwrap_or("Portal Berita Multiplatform HAI Mr B.id dikelola oleh PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon). Fakta Tajam, Berimbang & Tepercaya.");

    let index_html = build_spa_html(default_title, default_desc);
    fs::write(dist.join("index.html"), &index_html).expect("write dist/index.html");
    fs::write(dist.join("404.html"), &index_html).expect("write dist/404.html");
    fs::write(dist.join(".nojekyll"), "").expect("write dist/.nojekyll");

    generate_seo_files(&dist, &db);
    generate_route_fallbacks(&dist, &db, &index_html);

    println!("[xtask] 5/5 Syncing dist/ outputs to workspace root and docs/...");
    sync_dist_to_root_and_docs(&root, &dist);

    println!("[xtask] Build complete! Pure Rust WASM portal ready in dist/, root /, and docs/.");
}
