use crate::store::{app_url, esc, extract_youtube_id, format_views, resolve_asset, youtube_thumbnail, AppState};
use crate::ui::icons::icon;

pub fn render_admin_login(state: &AppState) -> String {
    let error = if state.admin_error.is_empty() { String::new() } else {
        format!(r#"<div class="login-error" role="alert">{}</div>"#, esc(&state.admin_error))
    };
    format!(r#"
<div class="login-page">
  <header class="login-top"><div class="container"><a data-nav="/" href="{home}">{back} Kunjungi Portal Publik HAI Mr B.id</a><span>PORTAL CMS REDAKSI</span></div></header>
  <main class="login-main"><div class="login-card">
    <div class="login-brand">
      <a class="brand-lockup" data-nav="/" href="{home}"><img class="brand-emblem" src="{logo}" alt="HAI Mr B.id" /><div><div class="brand-title-row"><span class="brand-hai">HAI MR B<span class="brand-dotid">.ID</span></span><span class="brand-news">NEWS</span></div><div class="brand-sub">Berita Berbudaya, Informasi Terpercaya</div></div></a>
      <p>Sistem Editorial &amp; Content Management</p><span>PT. Haji Abdullah Iman Cirebon</span>
    </div>
    <div class="login-body">
      <div class="login-welcome"><h1>Selamat Datang Kembali</h1><p>Silakan masuk untuk mengelola konten redaksi Anda.</p></div>
      {error}
      <form data-form="admin-login">
        <div class="login-field"><label for="login-ident">Email / Username</label><div class="input-with-icon">{mail}<input type="text" id="login-ident" name="username" class="form-input" required autocomplete="username" autocapitalize="none" spellcheck="false" placeholder="Masukkan email / username" /></div></div>
        <div class="login-field"><label for="login-pass">Kata Sandi</label><div class="input-with-icon">{lock}<input type="password" id="login-pass" name="password" class="form-input" required autocomplete="current-password" placeholder="Masukkan kata sandi" /><button type="button" class="password-toggle" data-action="toggle-password" aria-label="Tampilkan kata sandi" aria-pressed="false">{eye}</button></div></div>
        <div class="login-session">{clock}<span>Batas waktu sesi aktif</span><strong>20 menit</strong></div>
        <button type="submit" class="btn-primary login-submit">Masuk ke Panel Redaksi {arrow}</button>
      </form>
      <a class="login-back" data-nav="/" href="{home}">{back} Kembali ke Portal Berita</a>
    </div>
  </div></main>
  <footer class="login-footer">© 2026 HAI Mr B.id <span>PT. Haji Abdullah Iman Cirebon</span></footer>
</div>"#,
        home = esc(&app_url("/")), logo = esc(&resolve_asset("/images/logo-haimrb.jpg")),
        back = icon("back"), mail = icon("mail"), lock = icon("lock"), eye = icon("eye"), clock = icon("clock"), arrow = icon("arrow"),
    )
}

pub fn render_admin_shell(state: &AppState, section: &str) -> String {
    let items = [
        ("dashboard", "Dashboard", "/admin", "home"), ("berita", "Berita", "/admin/berita", "news"),
        ("kategori", "Kategori / Rubrik", "/admin/kategori", "tag"), ("video", "Video", "/admin/video", "video"),
        ("live", "Live Streaming", "/admin/live", "video"),
        ("redaksi", "Profil Redaksi", "/admin/redaksi", "users"), ("komentar", "Komentar", "/admin/komentar", "comment"),
        ("iklan", "Iklan & Banner", "/admin/iklan", "ad"), ("halaman", "Halaman Portal", "/admin/halaman", "news"),
        ("pengguna", "Pengguna", "/admin/pengguna", "users"), ("akun", "Akun Saya", "/admin/akun", "lock"),
        ("pengaturan", "Pengaturan Portal", "/admin/pengaturan", "settings"),
    ];
    let mut nav = String::new();
    let mut title = "Dashboard";
    for (key, label, path, symbol) in items {
        if key == "pengguna" { nav.push_str(r#"<div class="admin-nav-label">Sistem</div>"#); }
        let active = key == section || (key == "dashboard" && section.is_empty());
        if active { title = label; }
        nav.push_str(&format!(r#"<a class="admin-nav-btn {active}" data-nav="{path}" href="{href}" {current}>{icon}<span>{label}</span></a>"#,
            active = if active { "active" } else { "" }, href = esc(&app_url(path)), icon = icon(symbol),
            current = if active { r#"aria-current="page""# } else { "" }));
    }
    let content = match section {
        "berita" => render_admin_articles(state), "kategori" => render_admin_categories(state),
        "video" => render_admin_videos(state), "live" => render_admin_live(state), "redaksi" => render_admin_editorial(state),
        "komentar" => render_admin_comments(state), "iklan" => render_admin_ads(state),
        "akun" => render_admin_account(state), "pengaturan" => render_admin_settings(state),
        "pengguna" => render_admin_users(state), "halaman" => render_admin_pages(),
        _ => render_admin_dashboard(state),
    };
    let section_heading = if title == "Dashboard" { String::new() } else {
        let description = match section {
            "berita" => "Tulis, perbarui, dan kelola berita portal Anda.",
            "kategori" => "Atur rubrik untuk mengorganisasi liputan redaksi.",
            "video" => "Kelola video liputan dan tayangan HAI Mr B.id.",
            "live" => "Kelola jadwal siaran langsung YouTube, podcast, dan siaran ulang.",
            "redaksi" => "Kelola susunan tim dan biro redaksi.",
            "komentar" => "Tinjau tanggapan yang dikirimkan pembaca.",
            "iklan" => "Atur penempatan iklan dan banner portal.",
            "akun" => "Perbarui nama, email, dan kata sandi akun Anda.",
            "pengguna" => "Daftar akun dan peran yang terdaftar di redaksi.",
            "halaman" => "Informasi perusahaan dan kebijakan yang tersedia di portal.",
            _ => "Kelola identitas, kontak, dan kanal media sosial portal.",
        };
        format!(r#"<div class="admin-page-heading"><div><h1>{title}</h1><p>{description}</p></div></div>"#)
    };
    let user = state.user.as_ref().map(|u| u.name.as_str()).unwrap_or("Redaksi");
    let role = state.user.as_ref().map(|u| u.role.as_str()).unwrap_or("Administrator");
    let initial = user.chars().next().unwrap_or('R');
    let toast = state.toast.as_ref().map(|t| format!(r#"<div role="status" class="toast-box {class}">{message}</div>"#,
        class = if t.is_error { "error" } else { "" }, message = esc(&t.msg))).unwrap_or_default();
    format!(r#"
<div class="admin-shell {open}">
  <button type="button" class="admin-sidebar-overlay" data-action="toggle-admin-sidebar" aria-label="Tutup menu"></button>
  <aside class="admin-sidebar" id="admin-sidebar">
    <div class="admin-brand"><a class="brand-lockup" data-nav="/admin" href="{dashboard}"><img class="brand-emblem" src="{logo}" alt="" /><div><div class="brand-title-row"><span class="brand-hai">HAI MR B<span class="brand-dotid">.ID</span></span><span class="brand-news">NEWS</span></div><div class="brand-sub">Panel Redaksi</div></div></a><button type="button" class="header-icon admin-sidebar-close" data-action="toggle-admin-sidebar" aria-label="Tutup menu">{close}</button></div>
    <nav class="admin-nav" aria-label="Menu admin"><div class="admin-nav-label">Menu Editorial</div>{nav}</nav>
    <div class="admin-profile"><span class="user-avatar">{initial}</span><div><strong>{user}</strong><span>{role}</span></div><button type="button" class="header-icon" data-action="admin-logout" aria-label="Keluar">{logout}</button></div>
  </aside>
  <div class="admin-workspace">
    <header class="admin-topbar"><div class="admin-topbar-title"><button type="button" class="admin-menu-toggle" data-action="toggle-admin-sidebar" aria-label="Buka menu admin" aria-expanded="{expanded}">{menu}</button><div><span class="admin-breadcrumb">Ruang Redaksi /</span><strong>{title}</strong></div></div><div class="admin-topbar-actions"><a data-nav="/" href="{home}" class="btn-outline">Lihat Portal {arrow}</a><a data-nav="/admin/berita" href="{articles}" class="btn-primary admin-write">+ Tulis Berita</a><span class="user-avatar user-avatar-small" title="{user}">{initial}</span></div></header>
    <main class="admin-content">{section_heading}{content}</main>
    <footer class="admin-footer"><span>© 2026 HAI Mr B.id</span><span>PT. Haji Abdullah Iman Cirebon</span></footer>
  </div>{toast}
</div>"#,
        open = if state.admin_sidebar_open { "sidebar-open" } else { "" }, expanded = state.admin_sidebar_open,
        dashboard = esc(&app_url("/admin")), home = esc(&app_url("/")), articles = esc(&app_url("/admin/berita")),
        logo = esc(&resolve_asset("/images/logo-haimrb.jpg")), user = esc(user), role = esc(role),
        menu = icon("menu"), close = icon("close"), logout = icon("logout"), arrow = icon("arrow"),
    )
}

fn render_admin_dashboard(state: &AppState) -> String {
    let published = state.published_articles();
    let total_views: u64 = state.db.articles.iter().map(|a| a.views).sum();
    let mut rows = String::new();
    for art in published.iter().take(8) {
        rows.push_str(&format!(r#"<tr><td><a class="dashboard-story" data-nav="/berita/{slug}" href="{href}"><img src="{image}" alt=""/><strong>{title}</strong></a></td><td><span class="badge-blue">{category}</span></td><td><span class="status-published">Terbit</span></td><td>{views}</td><td>{author}</td><td><button type="button" class="btn-outline" data-action="dashboard-edit" data-id="{id}">Edit</button></td></tr>"#,
            slug = esc(&art.slug), href = esc(&app_url(&format!("/berita/{}", art.slug))), image = esc(&resolve_asset(&art.thumbnail)),
            title = esc(&art.title), category = esc(&art.category_name), views = format_views(art.views), author = esc(&art.author_name), id = art.id));
    }
    if rows.is_empty() { rows = r#"<tr><td colspan="6" class="empty-state">Belum ada berita terbit. Mulai dengan menulis berita pertama Anda.</td></tr>"#.into(); }
    let mut stats = String::new();
    for (label, value, symbol, note) in [
        ("Total Berita", state.db.articles.len().to_string(), "news", "Semua artikel redaksi"),
        ("Berita Terbit", published.len().to_string(), "eye", "Tersedia di portal publik"),
        ("Total Pembaca", format_views(total_views), "chart", "Akumulasi pembacaan berita"),
        ("Rubrik Berita", state.db.categories.len().to_string(), "tag", "Kanal liputan aktif"),
    ] {
        stats.push_str(&format!(r#"<div class="kpi-card"><div class="kpi-top"><span>{label}</span><span class="kpi-icon">{icon}</span></div><strong class="kpi-value">{value}</strong><span class="kpi-note">{note}</span></div>"#, icon = icon(symbol)));
    }
    let name = state.user.as_ref().map(|u| u.name.as_str()).unwrap_or("Redaksi");
    format!(r#"
<div class="admin-page-heading"><div><h1>Dashboard Editorial</h1><p>Selamat datang, {name}. Berikut ringkasan aktivitas redaksi Anda.</p></div><a class="btn-primary" data-nav="/admin/berita" href="{articles}">+ Tambah Berita</a></div>
<div class="kpi-grid">{stats}</div>
<div class="dashboard-grid"><section class="desk-card dashboard-table"><div class="admin-card-heading"><div><h2>Berita Terbaru</h2><p>Artikel terbaru yang telah dipublikasikan.</p></div><a data-nav="/admin/berita" href="{articles}">Kelola Berita →</a></div><div class="table-scroll"><table><thead><tr><th>Judul Berita</th><th>Kategori</th><th>Status</th><th>Dibaca</th><th>Penulis</th><th>Aksi</th></tr></thead><tbody>{rows}</tbody></table></div></section>
<aside class="dashboard-aside"><section class="desk-card"><div class="admin-card-heading"><h2>Akses Cepat</h2></div><div class="quick-links"><a data-nav="/admin/berita" href="{articles}">{news} Tulis Berita Baru {arrow}</a><a data-nav="/admin/video" href="{videos}">{video} Kelola Video {arrow}</a><a data-nav="/admin/redaksi" href="{editorial}">{users} Tim Redaksi {arrow}</a><a data-nav="/admin/pengaturan" href="{settings}">{gear} Pengaturan Portal {arrow}</a></div></section><section class="desk-card editorial-info"><span class="eyebrow">Ruang Redaksi</span><h3>HAI Mr B.id</h3><p>PT. Haji Abdullah Iman Cirebon</p><div><span>Anggota redaksi</span><strong>{team_count}</strong></div><div><span>Video tersedia</span><strong>{video_count}</strong></div><div><span>Komentar pembaca</span><strong>{comment_count}</strong></div></section></aside></div>"#,
        name = esc(name), articles = esc(&app_url("/admin/berita")), videos = esc(&app_url("/admin/video")),
        editorial = esc(&app_url("/admin/redaksi")), settings = esc(&app_url("/admin/pengaturan")),
        news = icon("news"), video = icon("video"), users = icon("users"), gear = icon("settings"), arrow = icon("arrow"),
        team_count = state.db.editorial_team.len(), video_count = state.db.videos.len(), comment_count = state.db.comments.len(),
    )
}

fn render_admin_users(state: &AppState) -> String {
    let mut rows = String::new();
    for user in &state.db.users {
        rows.push_str(&format!(r#"<tr><td><strong>{name}</strong></td><td>{email}</td><td><span class="badge-blue">{role}</span></td><td>{status}</td></tr>"#,
            name = esc(&user.name), email = esc(&user.email), role = esc(&user.role), status = if user.status == "active" { "Aktif" } else { "Tidak aktif" }));
    }
    format!(r#"<section class="desk-card dashboard-table"><div class="admin-card-heading"><h2>Daftar Pengguna ({count})</h2><a data-nav="/admin/akun" href="{account}">Pengaturan Akun Saya →</a></div><div class="table-scroll"><table><thead><tr><th>Nama</th><th>Email</th><th>Peran</th><th>Status</th></tr></thead><tbody>{rows}</tbody></table></div></section>"#,
        count = state.db.users.len(), account = esc(&app_url("/admin/akun")))
}

fn render_admin_pages() -> String {
    let mut rows = String::new();
    for (title, path) in [("Profil Perusahaan", "/profil"), ("Susunan Redaksi", "/redaksi"), ("Kode Etik Jurnalistik", "/kode-etik"),
        ("Pedoman Media Siber", "/pedoman-media-siber"), ("Kebijakan Privasi", "/privacy-policy"), ("Disclaimer", "/disclaimer"), ("Dewan Pers", "/dewan-pers"), ("Kontak", "/kontak")] {
        rows.push_str(&format!(r#"<tr><td><strong>{title}</strong></td><td><span class="status-published">Tersedia</span></td><td><a class="btn-outline" data-nav="{path}" href="{href}">Lihat Halaman →</a></td></tr>"#, href = esc(&app_url(path))));
    }
    format!(r#"<section class="desk-card dashboard-table"><div class="admin-card-heading"><h2>Halaman Informasi Portal</h2></div><div class="table-scroll"><table><thead><tr><th>Halaman</th><th>Status</th><th>Aksi</th></tr></thead><tbody>{rows}</tbody></table></div></section>"#)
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
        .unwrap_or("Moh Rifai");
    let e_feat = editing.as_ref().map(|a| a.is_featured).unwrap_or(false);
    let e_break = editing.as_ref().map(|a| a.is_breaking).unwrap_or(false);

    format!(
        r#"
<div style="display:grid;grid-template-columns:1fr;gap:20px;">
  <div class="desk-card" style="padding:18px;border-top:3px solid #c8102e;">
    <h2 style="margin:0 0 12px;font-size:16px;color:#0f172a;">{heading}</h2>
    <form data-form="admin-article" style="display:grid;gap:10px;">
      <input type="text" id="art-title" class="form-input" required value="{e_title}" placeholder="Judul Berita *" />
      <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,180px),1fr));gap:10px;">
        <select id="art-cat" class="form-select">{cat_opts}</select>
        <input type="text" id="art-author" class="form-input" value="{e_author}" placeholder="Nama Wartawan / Penulis" />
        <input type="text" id="art-thumb" class="form-input" value="{e_thumb}" placeholder="URL Foto Utama (/uploads/berita/...)" />
      </div>
      <div style="display:flex;gap:18px;font-size:12.5px;font-weight:800;">
        <label><input type="checkbox" id="art-featured" {feat_chk} /> Headline Utama</label>
        <label style="color:#c8102e;"><input type="checkbox" id="art-breaking" {brk_chk} /> Breaking News</label>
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
    <h3 style="margin:0 0 10px;color:#0f172a;">Daftar Berita ({count})</h3>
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
  <h2 style="margin:0 0 10px;font-size:16px;color:#0f172a;">+ Tambah Rubrik Baru</h2>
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
  <h2 style="margin:0 0 10px;font-size:16px;color:#0f172a;">+ Tambah Berita Video / MP4</h2>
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

fn render_admin_live(state: &AppState) -> String {
    let editing = state.admin_edit_live_id.and_then(|id| state.db.live_streams.iter().find(|s| s.id == id));
    let (form_title, val_title, val_url, val_sched, val_status, val_desc, btn_label) = match editing {
        Some(s) => (
            "Edit Jadwal Live Streaming",
            s.title.as_str(),
            s.youtube_url.as_str(),
            s.scheduled_at.as_str(),
            s.status.as_str(),
            s.description.as_str(),
            "Perbarui Jadwal Live",
        ),
        None => (
            "+ Buat Jadwal Live Streaming / Podcast",
            "",
            "",
            "",
            "scheduled",
            "",
            "Simpan Jadwal Live",
        ),
    };
    let preview_id = extract_youtube_id(val_url);
    let preview_thumb = youtube_thumbnail(&preview_id);
    let preview_html = if !preview_thumb.is_empty() {
        format!(r#"<div id="live-thumb-preview" style="margin-top:4px;"><img src="{}" alt="Cover YouTube" style="max-width:240px;border-radius:6px;border:1px solid #e2e8f0;"/></div>"#, esc(&preview_thumb))
    } else {
        r#"<div id="live-thumb-preview" style="font-size:11px;color:#64748b;">Cover thumbnail YouTube otomatis diambil saat link ditempel.</div>"#.to_string()
    };
    let cancel_btn = if editing.is_some() {
        r#"<button type="button" class="btn-outline" data-action="live-cancel">Batal Edit</button>"#
    } else {
        ""
    };

    let mut rows = String::new();
    for s in &state.db.live_streams {
        let yt_id = if s.youtube_id.is_empty() { extract_youtube_id(&s.youtube_url) } else { s.youtube_id.clone() };
        let thumb = if s.thumbnail.is_empty() { youtube_thumbnail(&yt_id) } else { s.thumbnail.clone() };
        let thumb_img = if !thumb.is_empty() {
            format!(r#"<img src="{}" alt="" style="width:96px;height:54px;object-fit:cover;border-radius:4px;flex-shrink:0;"/>"#, esc(&thumb))
        } else {
            String::new()
        };
        let status_label = match s.status.as_str() {
            "live" => "LIVE",
            "replay" => "SIARAN ULANG",
            "ended" => "SELESAI",
            _ => "TERJADWAL",
        };
        let toggle_label = if s.status == "live" { "Akhiri" } else { "Set Live" };
        let sched_str = if s.scheduled_at.is_empty() { "-".to_string() } else { s.scheduled_at.replace('T', " ") };
        rows.push_str(&format!(
            r#"<div style="display:flex;justify-content:space-between;align-items:center;padding:12px;border-bottom:1px solid #eef2f7;gap:12px;flex-wrap:wrap;">
  <div style="display:flex;align-items:center;gap:12px;min-width:0;flex:1;">
    {thumb_img}
    <div style="min-width:0;">
      <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;"><span style="font-size:10px;font-weight:800;padding:2px 6px;border-radius:3px;background:#0f172a;color:#fff;">{status_label}</span><strong>{title}</strong></div>
      <div style="font-size:11px;color:#64748b;margin-top:3px;">Jadwal: {sched} &bull; {url}</div>
    </div>
  </div>
  <div style="display:flex;gap:6px;flex-shrink:0;">
    <button type="button" class="btn-outline" style="padding:5px 10px;font-size:11px;" data-admin-toggle-live="{id}">{toggle_label}</button>
    <button type="button" class="btn-outline" style="padding:5px 10px;font-size:11px;" data-admin-edit-live="{id}">Edit</button>
    <button type="button" class="btn-sm-red" data-admin-del-live="{id}">Hapus</button>
  </div>
</div>"#,
            id = s.id,
            title = esc(&s.title),
            sched = esc(&sched_str),
            url = esc(&s.youtube_url),
        ));
    }
    if rows.is_empty() {
        rows = r#"<p style="color:#64748b;font-size:13px;margin:8px 0 0;">Belum ada jadwal live streaming.</p>"#.to_string();
    }

    format!(
        r#"
<div class="desk-card" style="padding:18px;margin-bottom:16px;">
  <h2 style="margin:0 0 10px;font-size:16px;color:#0f172a;">{form_title}</h2>
  <form data-form="admin-live" style="display:grid;gap:10px;max-width:600px;">
    <input type="text" id="live-title" class="form-input" required value="{val_title}" placeholder="Judul Acara / Podcast *" />
    <input type="text" id="live-url" class="form-input" required value="{val_url}" placeholder="Link YouTube Live (cth: https://youtube.com/live/...) *" />
    {preview_html}
    <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;">
      <div><label style="font-size:11px;font-weight:700;color:#475569;display:block;margin-bottom:4px;">Jadwal Mulai</label><input type="datetime-local" id="live-sched" class="form-input" value="{val_sched}" /></div>
      <div><label style="font-size:11px;font-weight:700;color:#475569;display:block;margin-bottom:4px;">Status Siaran</label><select id="live-status" class="form-select"><option value="scheduled" {s_sched}>Terjadwal (Otomatis Live saat waktunya)</option><option value="live" {s_live}>Live Sekarang</option><option value="replay" {s_rep}>Siaran Ulang</option><option value="ended" {s_end}>Selesai</option></select></div>
    </div>
    <input type="text" id="live-desc" class="form-input" value="{val_desc}" placeholder="Deskripsi singkat acara (opsional)" />
    <div style="display:flex;gap:8px;"><button type="submit" class="btn-primary">{btn_label}</button>{cancel_btn}</div>
  </form>
</div>
<div class="desk-card" style="padding:16px;"><h3 style="margin:0 0 8px;">Daftar Jadwal Live Streaming ({count})</h3>{rows}</div>"#,
        val_title = esc(val_title),
        val_url = esc(val_url),
        val_sched = esc(val_sched),
        val_desc = esc(val_desc),
        s_sched = if val_status == "scheduled" { "selected" } else { "" },
        s_live = if val_status == "live" { "selected" } else { "" },
        s_rep = if val_status == "replay" { "selected" } else { "" },
        s_end = if val_status == "ended" { "selected" } else { "" },
        count = state.db.live_streams.len(),
    )
}

fn render_admin_editorial(state: &AppState) -> String {
    let mut rows = String::new();
    for m in state.sorted_editorial() {
        rows.push_str(&format!(
            r#"<div style="display:flex;justify-content:space-between;align-items:center;padding:10px;border-bottom:1px solid #eef2f7;">
  <div><span class="badge-blue">{div}</span> <strong>{name}</strong> — <span style="color:#c8102e;font-weight:700;">{pos}</span></div>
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
  <h2 style="margin:0 0 10px;font-size:16px;color:#0f172a;">+ Tambah Anggota Redaksi</h2>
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
  <h2 style="margin:0 0 10px;font-size:16px;color:#0f172a;">+ Tambah Slot Iklan</h2>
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
  <h2 style="margin:0 0 12px;color:#0f172a;">🔑 Ganti Email &amp; Kata Sandi Admin</h2>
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
  <h2 style="margin:0 0 12px;color:#0f172a;">⚙ Pengaturan Portal &amp; Legalitas PT HAI Cirebon</h2>
  <form data-form="admin-settings" style="display:grid;gap:10px;">
    <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;">
      <input type="text" id="set-title" class="form-input" value="{title}" placeholder="Nama Portal" />
      <input type="text" id="set-tagline" class="form-input" value="{tagline}" placeholder="Tagline" />
      <input type="text" id="set-company" class="form-input" value="{company}" placeholder="Nama Perusahaan" />
      <input type="text" id="set-email" class="form-input" value="{email}" placeholder="Email Redaksi" />
      <label class="setting-field" for="set-leader">Pemimpin Perusahaan / Redaksi<input type="text" id="set-leader" class="form-input" value="{leader}" required /></label>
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
    <div class="settings-contact-grid"><label class="setting-field" for="set-wa1">Hotline / WhatsApp Utama<input type="tel" id="set-wa1" class="form-input" value="{wa1}" required /></label><label class="setting-field" for="set-wa2">WhatsApp 2<input type="tel" id="set-wa2" class="form-input" value="{wa2}" /></label><label class="setting-field" for="set-wa3">WhatsApp 3<input type="tel" id="set-wa3" class="form-input" value="{wa3}" /></label></div>
    <label class="setting-field" for="set-bumper">Video Profil / Bumper (URL MP4)<input type="text" id="set-bumper" class="form-input" value="{bumper}" required /></label>
    <label class="setting-field" for="set-addr">Alamat Redaksi<textarea id="set-addr" class="form-textarea" rows="2">{addr}</textarea></label>
    <button type="submit" class="btn-primary">Simpan Pengaturan</button>
  </form>
</div>

<div class="desk-card" style="padding:18px;max-width:780px;border-top:3px solid #c8102e;display:flex;gap:12px;flex-wrap:wrap;justify-content:space-between;align-items:center;">
  <div>
    <strong style="color:#c8102e;">Manajemen Data Portal Lokal</strong>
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
        leader = esc(&s.leader_name), wa1 = esc(&crate::store::local_phone(&s.whatsapp_number)), wa2 = esc(&crate::store::local_phone(&s.whatsapp_number_2)), wa3 = esc(&crate::store::local_phone(&s.whatsapp_number_3)),
        bumper = esc(&s.bumper_video_url),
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
