use crate::store::{app_url, esc, format_views, resolve_asset, AppState};

pub fn render_admin_login(state: &AppState) -> String {
    let err_box = if state.admin_error.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div style="background:#fff1f2;border:1px solid #fecdd3;color:#9e0b12;padding:10px 12px;border-radius:5px;font-size:12px;font-weight:700;margin-bottom:14px;">{}</div>"#,
            esc(&state.admin_error)
        )
    };

    format!(
        r#"
<div style="min-height:100vh;background:linear-gradient(135deg,#04153b,#0b3c9d 60%,#9e0b12);display:flex;align-items:center;justify-content:center;padding:20px;">
  <div style="width:100%;max-width:440px;background:#ffffff;border-radius:8px;overflow:hidden;border-top:5px solid #d9141d;box-shadow:0 24px 60px rgba(0,0,0,0.4);">
    <div style="padding:24px 24px 16px;text-align:center;border-bottom:1px solid #d8e0ee;">
      <img src="{logo}" alt="HAI MR B News" style="height:74px;width:74px;margin:0 auto 10px;border-radius:50%;border:2px solid #0b3c9d;" />
      <div style="font-size:18px;font-weight:900;color:#082567;">CMS Redaksi HAI Mr B<span style="color:#d9141d;">.id</span></div>
      <div style="font-size:11px;font-weight:700;color:#64748b;margin-top:3px;">PT. Haji Abdullah Iman Cirebon (Rust WASM CMS)</div>
    </div>
    <div style="padding:24px;">
      {err_box}
      <form data-form="admin-login">
        <div style="margin-bottom:14px;">
          <label style="display:block;font-size:12px;font-weight:800;margin-bottom:5px;">Username / Email Redaksi</label>
          <input type="text" id="login-ident" class="form-input" required placeholder="haimrbid@gmail.com atau admin" />
        </div>
        <div style="margin-bottom:18px;">
          <label style="display:block;font-size:12px;font-weight:800;margin-bottom:5px;">Kata Sandi</label>
          <input type="password" id="login-pass" class="form-input" required placeholder="Masukkan kata sandi" />
        </div>
        <button type="submit" class="btn-primary" style="width:100%;padding:11px;">Masuk ke Panel Redaksi</button>
      </form>
      <div style="margin-top:16px;text-align:center;">
        <a data-nav="/" href="{home}" style="font-size:12px;font-weight:700;color:#0b3c9d;">&larr; Kembali ke Portal Berita</a>
      </div>
    </div>
  </div>
</div>"#,
        logo = esc(&resolve_asset("/images/logo-haimrb.jpg")),
        err_box = err_box,
        home = esc(&app_url("/")),
    )
}

pub fn render_admin_shell(state: &AppState, section: &str) -> String {
    let nav_items = [
        ("dashboard", "📊 Dashboard", "/admin"),
        ("berita", "📰 Kelola Berita", "/admin/berita"),
        ("kategori", "🏷 Kategori / Rubrik", "/admin/kategori"),
        ("video", "🎬 Berita Video", "/admin/video"),
        ("redaksi", "👥 Susunan Redaksi", "/admin/redaksi"),
        ("komentar", "💬 Komentar", "/admin/komentar"),
        ("iklan", "📢 Iklan & Banner", "/admin/iklan"),
        ("akun", "🔑 Ganti Email & Sandi", "/admin/akun"),
        ("pengaturan", "⚙ Pengaturan Portal", "/admin/pengaturan"),
    ];

    let mut nav_html = String::new();
    for (sec, lbl, path) in nav_items {
        let act = sec == section || (sec == "dashboard" && section.is_empty());
        nav_html.push_str(&format!(
            r#"<a class="admin-nav-btn {act}" data-nav="{p}" href="{href}">{lbl}</a>"#,
            act = if act { "active" } else { "" },
            p = path,
            href = esc(&app_url(path)),
            lbl = lbl,
        ));
    }

    let content = match section {
        "berita" => render_admin_articles(state),
        "kategori" => render_admin_categories(state),
        "video" => render_admin_videos(state),
        "redaksi" => render_admin_editorial(state),
        "komentar" => render_admin_comments(state),
        "iklan" => render_admin_ads(state),
        "akun" => render_admin_account(state),
        "pengaturan" => render_admin_settings(state),
        _ => render_admin_dashboard(state),
    };

    let uname = state
        .user
        .as_ref()
        .map(|u| u.name.clone())
        .unwrap_or_else(|| "Admin".to_string());

    let toast_html = state
        .toast
        .as_ref()
        .map(|t| {
            format!(
                r#"<div class="toast-box {cls}">{msg}</div>"#,
                cls = if t.is_error { "error" } else { "" },
                msg = esc(&t.msg)
            )
        })
        .unwrap_or_default();

    format!(
        r#"
<div class="admin-shell">
  <aside class="admin-sidebar">
    <div style="padding:16px;border-bottom:1px solid rgba(255,255,255,0.12);display:flex;align-items:center;gap:10px;">
      <img src="{logo}" alt="HAI Mr B.id" style="height:40px;width:40px;border-radius:50%;background:#fff;padding:2px;" />
      <div>
        <div style="font-size:13px;font-weight:900;color:#fff;">CMS REDAKSI</div>
        <div style="font-size:10px;color:#f5b700;font-weight:700;">HAI Mr B.id (Rust)</div>
      </div>
    </div>
    <nav style="padding:12px;flex:1;display:flex;flex-direction:column;gap:4px;">{nav_html}</nav>
    <div style="padding:12px;border-top:1px solid rgba(255,255,255,0.12);font-size:11.5px;">
      <div>Login: <strong style="color:#fff;">{uname}</strong></div>
    </div>
  </aside>

  <div style="display:flex;flex-direction:column;min-width:0;">
    <header class="admin-topbar">
      <div>
        <strong style="color:#082567;font-size:15px;">Panel Redaksi HAI MR B News</strong>
        <div style="font-size:11px;color:#64748b;">PT. Haji Abdullah Iman Cirebon</div>
      </div>
      <div style="display:flex;gap:8px;align-items:center;">
        <a data-nav="/" href="{home}" class="btn-sm-blue">Lihat Portal</a>
        <button type="button" data-action="admin-logout" class="btn-danger">Keluar</button>
      </div>
    </header>
    <main class="admin-content">{content}</main>
  </div>
  {toast_html}
</div>"#,
        logo = esc(&resolve_asset("/images/logo-haimrb.jpg")),
        nav_html = nav_html,
        uname = esc(&uname),
        home = esc(&app_url("/")),
        content = content,
        toast_html = toast_html,
    )
}

fn render_admin_dashboard(state: &AppState) -> String {
    let total_views: u64 = state.db.articles.iter().map(|a| a.views).sum();
    let mut rows = String::new();
    for art in state.published_articles().iter().take(8) {
        rows.push_str(&format!(
            r#"<tr>
  <td style="padding:10px;font-weight:700;">{t}</td>
  <td style="padding:10px;"><span class="badge-blue">{cat}</span></td>
  <td style="padding:10px;">{views}</td>
  <td style="padding:10px;">{author}</td>
</tr>"#,
            t = esc(&art.title),
            cat = esc(&art.category_name),
            views = format_views(art.views),
            author = esc(&art.author_name),
        ));
    }

    format!(
        r#"
<div class="page-banner" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;">
  <div>
    <div style="font-size:10px;font-weight:900;color:#f5b700;text-transform:uppercase;">Ringkasan Redaksi</div>
    <h1 style="font-size:22px;margin:4px 0;">Dashboard HAI Mr B.id — PT HAI Cirebon</h1>
  </div>
  <a data-nav="/admin/berita" href="{u_art}" class="btn-danger">+ Tulis Berita Baru</a>
</div>

<div class="kpi-grid">
  <div class="kpi-card"><div style="font-size:11px;color:#64748b;font-weight:800;">TOTAL BERITA</div><div style="font-size:26px;font-weight:900;color:#082567;">{art_c}</div></div>
  <div class="kpi-card red"><div style="font-size:11px;color:#64748b;font-weight:800;">TOTAL DIBACA</div><div style="font-size:26px;font-weight:900;color:#d9141d;">{views}</div></div>
  <div class="kpi-card"><div style="font-size:11px;color:#64748b;font-weight:800;">RUBRIK / KATEGORI</div><div style="font-size:26px;font-weight:900;color:#082567;">{cat_c}</div></div>
  <div class="kpi-card red"><div style="font-size:11px;color:#64748b;font-weight:800;">TIM REDAKSI &amp; VIDEO</div><div style="font-size:26px;font-weight:900;color:#d9141d;">{ed_c} / {vid_c}</div></div>
</div>

<div class="desk-card" style="padding:16px;overflow-x:auto;">
  <h3 style="margin:0 0 12px;color:#082567;font-size:14px;">Berita Terbaru Terpublikasi</h3>
  <table style="width:100%;border-collapse:collapse;font-size:12.5px;text-align:left;">
    <thead><tr style="border-bottom:2px solid #d8e0ee;color:#64748b;"><th style="padding:8px;">Judul</th><th style="padding:8px;">Rubrik</th><th style="padding:8px;">Views</th><th style="padding:8px;">Reporter</th></tr></thead>
    <tbody>{rows}</tbody>
  </table>
</div>"#,
        u_art = esc(&app_url("/admin/berita")),
        art_c = state.db.articles.len(),
        views = format_views(total_views),
        cat_c = state.db.categories.len(),
        ed_c = state.db.editorial_team.len(),
        vid_c = state.db.videos.len(),
        rows = rows,
    )
}

fn render_admin_articles(state: &AppState) -> String {
    let editing = state
        .admin_edit_article_id
        .and_then(|id| state.db.articles.iter().find(|a| a.id == id))
        .cloned();

    let mut cat_opts = String::new();
    let sel_cat = editing.as_ref().map(|a| a.category_id).unwrap_or(1);
    for c in &state.db.categories {
        cat_opts.push_str(&format!(
            r#"<option value="{id}" {sel}>{name}</option>"#,
            id = c.id,
            sel = if c.id == sel_cat { "selected" } else { "" },
            name = esc(&c.name),
        ));
    }

    let mut list_html = String::new();
    for a in &state.db.articles {
        list_html.push_str(&format!(
            r#"
<div style="display:flex;gap:12px;align-items:center;padding:12px;border-bottom:1px solid #eef2f7;flex-wrap:wrap;">
  <img src="{img}" alt="{t}" style="width:78px;height:54px;object-fit:cover;border-radius:4px;" />
  <div style="flex:1;min-width:200px;">
    <span class="badge-blue">{cat}</span>
    {br_badge}
    <div style="font-size:13.5px;font-weight:800;margin-top:3px;">{t}</div>
    <div style="font-size:11px;color:#64748b;">{author} &bull; {views} views</div>
  </div>
  <div style="display:flex;gap:6px;">
    <button type="button" class="btn-sm-blue" data-admin-edit-art="{id}">Edit</button>
    <button type="button" class="btn-sm-red" data-admin-del-art="{id}">Hapus</button>
  </div>
</div>"#,
            img = esc(&resolve_asset(&a.thumbnail)),
            t = esc(&a.title),
            cat = esc(&a.category_name),
            br_badge = if a.is_breaking {
                r#"<span class="badge-red" style="margin-left:4px;">BREAKING</span>"#
            } else {
                ""
            },
            author = esc(&a.author_name),
            views = format_views(a.views),
            id = a.id,
        ));
    }

    let e_title = editing.as_ref().map(|a| a.title.as_str()).unwrap_or("");
    let e_thumb = editing
        .as_ref()
        .map(|a| a.thumbnail.as_str())
        .unwrap_or("/uploads/berita/daerah/festival-budaya-palembang.jpg");
    let e_excerpt = editing.as_ref().map(|a| a.excerpt.as_str()).unwrap_or("");
    let e_content = editing
        .as_ref()
        .map(|a| a.content.as_str())
        .unwrap_or("<p class=\"lead\"><strong>CIREBON, HAI Mr B.id</strong> — Tulis laporan berita di sini...</p>");
    let e_tags = editing
        .as_ref()
        .map(|a| a.tags.join(", "))
        .unwrap_or_else(|| "Cirebon, Nasional, HAI Mr B.id".to_string());
    let e_author = editing
        .as_ref()
        .map(|a| a.author_name.as_str())
        .unwrap_or("MOH RIFAI");
    let e_feat = editing.as_ref().map(|a| a.is_featured).unwrap_or(false);
    let e_break = editing.as_ref().map(|a| a.is_breaking).unwrap_or(false);

    format!(
        r#"
<div style="display:grid;grid-template-columns:1fr;gap:20px;">
  <div class="desk-card" style="padding:18px;border-top:3px solid #d9141d;">
    <h2 style="margin:0 0 12px;font-size:16px;color:#082567;">{heading}</h2>
    <form data-form="admin-article" style="display:grid;gap:10px;">
      <input type="text" id="art-title" class="form-input" required value="{e_title}" placeholder="Judul Berita *" />
      <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px;">
        <select id="art-cat" class="form-select">{cat_opts}</select>
        <input type="text" id="art-author" class="form-input" value="{e_author}" placeholder="Nama Wartawan / Penulis" />
        <input type="text" id="art-thumb" class="form-input" value="{e_thumb}" placeholder="URL Foto Utama (/uploads/berita/...)" />
      </div>
      <div style="display:flex;gap:18px;font-size:12.5px;font-weight:800;">
        <label><input type="checkbox" id="art-featured" {feat_chk} /> Headline Utama</label>
        <label style="color:#d9141d;"><input type="checkbox" id="art-breaking" {brk_chk} /> Breaking News</label>
      </div>
      <textarea id="art-excerpt" class="form-textarea" rows="2" placeholder="Ringkasan singkat...">{e_excerpt}</textarea>
      <textarea id="art-content" class="form-textarea" rows="5" placeholder="Isi berita lengkap (HTML atau paragraf biasa)...">{e_content}</textarea>
      <input type="text" id="art-tags" class="form-input" value="{e_tags}" placeholder="Tag dipisah koma" />
      <div style="display:flex;gap:8px;">
        <button type="submit" class="btn-primary">{btn_txt}</button>
        {cancel_btn}
      </div>
    </form>
  </div>

  <div class="desk-card" style="padding:16px;">
    <h3 style="margin:0 0 10px;color:#082567;">Daftar Berita ({count})</h3>
    {list_html}
  </div>
</div>"#,
        heading = if editing.is_some() { "Edit Berita" } else { "+ Tambah Berita Baru" },
        e_title = esc(e_title),
        cat_opts = cat_opts,
        e_author = esc(e_author),
        e_thumb = esc(e_thumb),
        feat_chk = if e_feat { "checked" } else { "" },
        brk_chk = if e_break { "checked" } else { "" },
        e_excerpt = esc(e_excerpt),
        e_content = esc(e_content),
        e_tags = esc(&e_tags),
        btn_txt = if editing.is_some() { "Simpan Perubahan" } else { "Terbitkan Berita" },
        cancel_btn = if editing.is_some() {
            r#"<button type="button" class="btn-sm-red" data-action="admin-cancel-edit">Batal</button>"#
        } else {
            ""
        },
        count = state.db.articles.len(),
        list_html = list_html,
    )
}

fn render_admin_categories(state: &AppState) -> String {
    let mut rows = String::new();
    for c in &state.db.categories {
        rows.push_str(&format!(
            r#"<div style="display:flex;justify-content:space-between;align-items:center;padding:10px;border-bottom:1px solid #eef2f7;">
  <div><strong>{name}</strong> <span style="font-size:11px;color:#64748b;">/{slug}</span><div style="font-size:11.5px;color:#64748b;">{desc}</div></div>
  <button type="button" class="btn-sm-red" data-admin-del-cat="{id}">Hapus</button>
</div>"#,
            name = esc(&c.name),
            slug = esc(&c.slug),
            desc = esc(&c.description),
            id = c.id,
        ));
    }
    format!(
        r#"
<div class="desk-card" style="padding:18px;margin-bottom:16px;">
  <h2 style="margin:0 0 10px;font-size:16px;color:#082567;">+ Tambah Rubrik Baru</h2>
  <form data-form="admin-category" style="display:grid;gap:10px;max-width:520px;">
    <input type="text" id="cat-name" class="form-input" required placeholder="Nama Rubrik *" />
    <input type="text" id="cat-slug" class="form-input" placeholder="Slug (otomatis jika kosong)" />
    <input type="text" id="cat-desc" class="form-input" placeholder="Deskripsi singkat" />
    <button type="submit" class="btn-primary">Tambah Rubrik</button>
  </form>
</div>
<div class="desk-card" style="padding:16px;"><h3 style="margin:0 0 8px;">Daftar Rubrik ({})</h3>{}</div>"#,
        state.db.categories.len(),
        rows
    )
}

fn render_admin_videos(state: &AppState) -> String {
    let mut rows = String::new();
    for v in &state.db.videos {
        rows.push_str(&format!(
            r#"<div style="display:flex;justify-content:space-between;align-items:center;padding:10px;border-bottom:1px solid #eef2f7;gap:10px;">
  <div><strong>{t}</strong><div style="font-size:11px;color:#64748b;">{src}</div></div>
  <button type="button" class="btn-sm-red" data-admin-del-vid="{id}">Hapus</button>
</div>"#,
            t = esc(&v.title),
            src = esc(if !v.video_url.is_empty() { &v.video_url } else { &v.youtube_url }),
            id = v.id,
        ));
    }
    format!(
        r#"
<div class="desk-card" style="padding:18px;margin-bottom:16px;">
  <h2 style="margin:0 0 10px;font-size:16px;color:#082567;">+ Tambah Berita Video / MP4</h2>
  <form data-form="admin-video" style="display:grid;gap:10px;max-width:560px;">
    <input type="text" id="vid-title" class="form-input" required placeholder="Judul Video *" />
    <input type="text" id="vid-yt" class="form-input" placeholder="URL YouTube (opsional)" />
    <input type="text" id="vid-mp4" class="form-input" placeholder="URL Video MP4 (cth: /videos/bumper-official.mp4)" />
    <input type="text" id="vid-cap" class="form-input" placeholder="Keterangan video" />
    <button type="submit" class="btn-primary">Simpan Video</button>
  </form>
</div>
<div class="desk-card" style="padding:16px;"><h3 style="margin:0 0 8px;">Daftar Video ({})</h3>{}</div>"#,
        state.db.videos.len(),
        rows
    )
}

fn render_admin_editorial(state: &AppState) -> String {
    let mut rows = String::new();
    for m in state.sorted_editorial() {
        rows.push_str(&format!(
            r#"<div style="display:flex;justify-content:space-between;align-items:center;padding:10px;border-bottom:1px solid #eef2f7;">
  <div><span class="badge-blue">{div}</span> <strong>{name}</strong> — <span style="color:#d9141d;font-weight:700;">{pos}</span></div>
  <button type="button" class="btn-sm-red" data-admin-del-ed="{id}">Hapus</button>
</div>"#,
            div = esc(&m.division),
            name = esc(&m.name),
            pos = esc(if m.position.is_empty() { &m.role } else { &m.position }),
            id = m.id,
        ));
    }
    format!(
        r#"
<div class="desk-card" style="padding:18px;margin-bottom:16px;">
  <h2 style="margin:0 0 10px;font-size:16px;color:#082567;">+ Tambah Anggota Redaksi</h2>
  <form data-form="admin-editorial" style="display:grid;gap:10px;max-width:560px;">
    <input type="text" id="ed-name" class="form-input" required placeholder="Nama Lengkap *" />
    <input type="text" id="ed-pos" class="form-input" required placeholder="Jabatan *" />
    <input type="text" id="ed-div" class="form-input" value="Dewan Redaktur" placeholder="Divisi" />
    <input type="text" id="ed-desc" class="form-input" placeholder="Keterangan / Biro" />
    <button type="submit" class="btn-primary">Tambah Anggota</button>
  </form>
</div>
<div class="desk-card" style="padding:16px;"><h3 style="margin:0 0 8px;">Susunan Redaksi ({})</h3>{}</div>"#,
        state.db.editorial_team.len(),
        rows
    )
}

fn render_admin_comments(state: &AppState) -> String {
    let mut rows = String::new();
    for c in &state.db.comments {
        rows.push_str(&format!(
            r#"<div style="display:flex;justify-content:space-between;align-items:center;padding:10px;border-bottom:1px solid #eef2f7;">
  <div><strong>{n}</strong> pada <em>{art}</em><div style="font-size:12.5px;color:#334155;">{txt}</div></div>
  <button type="button" class="btn-sm-red" data-admin-del-cm="{id}">Hapus</button>
</div>"#,
            n = esc(&c.name),
            art = esc(&c.article_title),
            txt = esc(&c.comment),
            id = c.id,
        ));
    }
    if rows.is_empty() {
        rows = r#"<div style="padding:20px;color:#64748b;">Belum ada komentar pembaca.</div>"#.to_string();
    }
    format!(r#"<div class="desk-card" style="padding:16px;"><h2 style="margin:0 0 10px;">Moderasi Komentar</h2>{}</div>"#, rows)
}

fn render_admin_ads(state: &AppState) -> String {
    let mut rows = String::new();
    for ad in &state.db.ads {
        rows.push_str(&format!(
            r#"<div style="display:flex;justify-content:space-between;align-items:center;padding:10px;border-bottom:1px solid #eef2f7;">
  <div><span class="badge-blue">{pos}</span> <strong>{t}</strong></div>
  <button type="button" class="btn-sm-red" data-admin-del-ad="{id}">Hapus</button>
</div>"#,
            pos = esc(&ad.position),
            t = esc(&ad.title),
            id = ad.id,
        ));
    }
    format!(
        r#"
<div class="desk-card" style="padding:18px;margin-bottom:16px;">
  <h2 style="margin:0 0 10px;font-size:16px;color:#082567;">+ Tambah Slot Iklan</h2>
  <form data-form="admin-ad" style="display:grid;gap:10px;max-width:560px;">
    <input type="text" id="ad-title" class="form-input" required placeholder="Judul Iklan *" />
    <select id="ad-pos" class="form-select">
      <option value="top_header">Header Atas (top_header)</option>
      <option value="home_middle">Beranda Tengah (home_middle)</option>
      <option value="home_bottom">Beranda Bawah (home_bottom)</option>
      <option value="sidebar">Sidebar (sidebar)</option>
      <option value="article_middle">Tengah Artikel (article_middle)</option>
    </select>
    <input type="text" id="ad-img" class="form-input" value="/uploads/berita/ekonomi/pertumbuhan-umkm-digital.jpg" placeholder="URL Gambar" />
    <input type="text" id="ad-url" class="form-input" value="/profil#kontak" placeholder="URL Target" />
    <input type="text" id="ad-desc" class="form-input" placeholder="Deskripsi iklan" />
    <button type="submit" class="btn-primary">Simpan Iklan</button>
  </form>
</div>
<div class="desk-card" style="padding:16px;"><h3 style="margin:0 0 8px;">Daftar Slot Iklan ({})</h3>{}</div>"#,
        state.db.ads.len(),
        rows
    )
}

fn render_admin_account(state: &AppState) -> String {
    let u = state.user.as_ref();
    format!(
        r#"
<div class="desk-card" style="padding:20px;max-width:520px;">
  <h2 style="margin:0 0 12px;color:#082567;">🔑 Ganti Email &amp; Kata Sandi Admin</h2>
  <form data-form="admin-account" style="display:grid;gap:10px;">
    <input type="text" id="acc-name" class="form-input" required value="{name}" placeholder="Nama Tampilan" />
    <input type="email" id="acc-email" class="form-input" required value="{email}" placeholder="Email Login" />
    <input type="password" id="acc-cur" class="form-input" required placeholder="Kata Sandi Saat Ini *" />
    <input type="password" id="acc-new" class="form-input" placeholder="Kata Sandi Baru (opsional)" />
    <button type="submit" class="btn-primary">Simpan Perubahan Akun</button>
  </form>
</div>"#,
        name = esc(u.map(|x| x.name.as_str()).unwrap_or("")),
        email = esc(u.map(|x| x.email.as_str()).unwrap_or("")),
    )
}

fn render_admin_settings(state: &AppState) -> String {
    let s = &state.db.settings;
    format!(
        r#"
<div class="desk-card" style="padding:20px;max-width:780px;margin-bottom:18px;">
  <h2 style="margin:0 0 12px;color:#082567;">⚙ Pengaturan Portal &amp; Legalitas PT HAI Cirebon</h2>
  <form data-form="admin-settings" style="display:grid;gap:10px;">
    <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;">
      <input type="text" id="set-title" class="form-input" value="{title}" placeholder="Nama Portal" />
      <input type="text" id="set-tagline" class="form-input" value="{tagline}" placeholder="Tagline" />
      <input type="text" id="set-company" class="form-input" value="{company}" placeholder="Nama Perusahaan" />
      <input type="text" id="set-email" class="form-input" value="{email}" placeholder="Email Redaksi" />
      <input type="text" id="set-hotline" class="form-input" value="{hotline}" placeholder="Hotline" />
      <input type="text" id="set-ahu" class="form-input" value="{ahu}" placeholder="Nomor AHU" />
      <input type="text" id="set-npwp" class="form-input" value="{npwp}" placeholder="NPWP" />
      <input type="text" id="set-nib" class="form-input" value="{nib}" placeholder="NIB" />
      <input type="text" id="set-kbli" class="form-input" value="{kbli}" placeholder="KBLI" />
      <input type="text" id="set-yt" class="form-input" value="{yt}" placeholder="YouTube URL" />
      <input type="text" id="set-ig" class="form-input" value="{ig}" placeholder="Instagram URL" />
      <input type="text" id="set-fb" class="form-input" value="{fb}" placeholder="Facebook URL" />
      <input type="text" id="set-tt" class="form-input" value="{tt}" placeholder="TikTok URL" />
      <input type="text" id="set-tw" class="form-input" value="{tw}" placeholder="X (Twitter) URL" />
    </div>
    <textarea id="set-addr" class="form-textarea" rows="2" placeholder="Alamat Redaksi">{addr}</textarea>
    <button type="submit" class="btn-primary">Simpan Pengaturan</button>
  </form>
</div>

<div class="desk-card" style="padding:18px;max-width:780px;border-top:3px solid #d9141d;display:flex;gap:12px;flex-wrap:wrap;justify-content:space-between;align-items:center;">
  <div>
    <strong style="color:#d9141d;">Manajemen Data Portal Lokal</strong>
    <div style="font-size:12px;color:#64748b;">Kosongkan seluruh artikel untuk upload dari awal, atau pulihkan data awal HAI Mr B.id.</div>
  </div>
  <div style="display:flex;gap:8px;">
    <button type="button" class="btn-danger" data-action="admin-clear-articles">Kosongkan Berita</button>
    <button type="button" class="btn-primary" data-action="admin-reset-seed">Pulihkan Data Awal</button>
  </div>
</div>"#,
        title = esc(&s.site_title),
        tagline = esc(&s.site_tagline),
        company = esc(&s.company_name),
        email = esc(&s.redaksi_email),
        hotline = esc(&s.hotline_phone),
        ahu = esc(&s.company_ahu),
        npwp = esc(&s.company_npwp),
        nib = esc(&s.company_nib),
        kbli = esc(&s.company_kbli),
        yt = esc(&s.youtube_url),
        ig = esc(&s.instagram_url),
        fb = esc(&s.facebook_url),
        tt = esc(&s.tiktok_url),
        tw = esc(&s.twitter_url),
        addr = esc(&s.office_address),
    )
}
