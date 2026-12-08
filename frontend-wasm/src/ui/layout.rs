use crate::models::Article;
use crate::router::Route;
use crate::store::{app_url, esc, format_views, resolve_asset, AppState};
use crate::ui::icons::icon;
use crate::ui::profile::contact_links;

pub fn render_public_shell(state: &AppState, main_html: &str) -> String {
    let s = &state.db.settings;
    let mut ticker_items = String::new();
    for _ in 0..2 {
        for art in state.breaking_articles() {
            ticker_items.push_str(&format!(
                r#"<a class="ticker-item" data-nav="/berita/{slug}" href="{href}">{title}<span class="ticker-separator">•</span></a>"#,
                slug = esc(&art.slug), href = esc(&app_url(&format!("/berita/{}", art.slug))), title = esc(&art.title)
            ));
        }
    }
    if ticker_items.is_empty() {
        ticker_items = "<span class=\"ticker-item\">Selamat datang di HAI Mr B.id — Fakta Tajam, Berimbang &amp; Tepercaya.</span>".into();
    }
    let mut nav = String::new();
    for (slug, label, path) in [
        ("home", "Beranda", "/"), ("nasional", "Nasional", "/kategori/nasional"),
        ("daerah", "Daerah", "/kategori/daerah"), ("hukum", "Hukum", "/kategori/hukum"),
        ("politik", "Politik", "/kategori/politik"), ("ekonomi", "Ekonomi", "/kategori/ekonomi"),
        ("olahraga", "Olahraga", "/kategori/olahraga"), ("sosial", "Sosial", "/kategori/sosial"),
        ("budaya", "Budaya", "/kategori/budaya"), ("opini", "Opini", "/kategori/opini"),
    ] {
        let active = match &state.route {
            Route::Home => slug == "home",
            Route::Category { slug: current } => current == slug,
            _ => false,
        };
        nav.push_str(&format!(r#"<a class="nav-tab {active}" data-nav="{path}" href="{href}" {current}>{label}</a>"#,
            active = if active { "active" } else { "" }, href = esc(&app_url(path)),
            current = if active { r#"aria-current="page""# } else { "" }));
    }
    let mut footer_links = String::new();
    for (label, path) in [("Tentang Kami", "/profil"), ("Redaksi", "/redaksi"),
        ("Kode Etik", "/kode-etik"), ("Pedoman Media Siber", "/pedoman-media-siber"),
        ("Kebijakan Privasi", "/privacy-policy"), ("Disclaimer", "/disclaimer"), ("Kontak", "/kontak")] {
        footer_links.push_str(&format!(r#"<a data-nav="{path}" href="{href}">{label}</a>"#, href = esc(&app_url(path))));
    }
    let mut socials = String::new();
    for (url, label) in [(&s.facebook_url, "FB"), (&s.twitter_url, "X"), (&s.instagram_url, "IG"), (&s.youtube_url, "YT"), (&s.tiktok_url, "TT")] {
        if !url.trim().is_empty() && url != "#" {
            socials.push_str(&format!(r#"<a class="footer-social" href="{url}" target="_blank" rel="noopener noreferrer" aria-label="{label}">{label}</a>"#, url = esc(url)));
        }
    }
    let toast = state.toast.as_ref().map(|t| format!(r#"<div role="status" class="toast-box {class}">{message}</div>"#,
        class = if t.is_error { "error" } else { "" }, message = esc(&t.msg))).unwrap_or_default();
    let badge = if state.bookmarks.is_empty() { String::new() } else {
        format!(r#"<span class="badge-count">{}</span>"#, state.bookmarks.len())
    };
    let ticker = if matches!(state.route, Route::Home) {
        format!(r#"<div class="container ticker-container"><div class="breaking-pill-bar"><a class="breaking-tag" data-nav="/kategori/breaking-news" href="{breaking}"><span>ϟ BREAKING NEWS</span></a><span class="ticker-arrow" aria-hidden="true">&gt;</span><div class="ticker-viewport"><div class="ticker-track">{ticker_items}</div></div><a class="ticker-arrow" data-nav="/kategori/berita-baru" href="{latest}" aria-label="Semua berita terbaru">&gt;</a></div></div>"#,
            breaking = esc(&app_url("/kategori/breaking-news")), latest = esc(&app_url("/kategori/berita-baru")))
    } else { String::new() };
    format!(r##"
<div class="public-shell">
  <header class="site-header">
    <div class="masthead masthead-dark">
      <div class="container masthead-inner">
        <a class="brand-lockup" data-nav="/" href="{home}" aria-label="HAI Mr B.id — Beranda">
          <img class="brand-emblem" src="{logo}" alt="" />
          <div><div class="brand-title-row"><span class="brand-hai">HAI MR B<span class="brand-dotid">.ID</span></span><span class="brand-news">NEWS</span></div>
          <div class="brand-sub">Fakta Tajam, Berimbang &amp; Tepercaya</div></div>
        </a>
        <div class="masthead-actions">
          <button type="button" class="header-icon" data-action="open-search-modal" aria-label="Cari berita">{search_icon}</button>
          <button type="button" class="header-icon saved-trigger" data-action="toggle-bookmarks" aria-label="Berita tersimpan">{bookmark_icon}{badge}</button>
          <button type="button" class="header-icon" data-action="toggle-drawer" aria-label="Buka menu navigasi" aria-expanded="{drawer_open}">{menu_icon}</button>
        </div>
      </div>
    </div>
    <div class="nav-primary-bar nav-clean-white"><div class="container"><nav class="nav-scroll" aria-label="Kanal berita">{nav}</nav></div></div>
    {mega}
  </header>
  <main class="public-main">
    {ticker}
    {main_html}
    <div class="container footer-ad">{top_ad}</div>
  </main>
  <footer class="site-footer"><div class="container">
    <div class="footer-top"><a class="footer-brand" data-nav="/" href="{home}"><img src="{logo}" alt=""/><span><strong>HAI MR B<span class="brand-dotid">.ID</span></strong><small>Fakta Tajam, Berimbang &amp; Tepercaya</small></span></a><nav aria-label="Informasi perusahaan">{footer_links}</nav><div class="footer-socials">{socials}</div></div>
    <div class="footer-base"><div>{address}<div class="footer-contacts"><span>Hotline / WhatsApp:</span>{contacts}<a href="mailto:{email}">{email}</a></div></div><div>© 2026 HAI Mr B.id. All Rights Reserved.</div></div>
    <div class="footer-legal"><span>{company} • {ahu} • NPWP {npwp} • NIB {nib} • KBLI {kbli}</span><a data-nav="/admin/login" href="{admin}">CMS Redaksi</a></div>
  </div></footer>
  {drawer}{bookmarks}{search}{video}{photo}{toast}
</div>"##,
        home = esc(&app_url("/")), logo = esc(&resolve_asset("/images/logo-haimrb.jpg")),
        search_icon = icon("search"), bookmark_icon = icon("bookmark"), menu_icon = icon("menu"),
        drawer_open = state.drawer_open, top_ad = render_ad_slot(state, "top_header"),
        address = esc(&s.office_address), company = esc(&s.company_name), ahu = esc(&s.company_ahu), nib = esc(&s.company_nib),
        contacts = contact_links(state), email = esc(&s.redaksi_email), npwp = esc(&s.company_npwp), kbli = esc(&s.company_kbli),
        admin = esc(&app_url("/admin/login")), mega = if state.mega_open { render_mega_directory() } else { String::new() },
        drawer = if state.drawer_open { render_mobile_drawer(state) } else { String::new() },
        bookmarks = if state.bookmarks_open { render_bookmarks_drawer(state) } else { String::new() },
        search = if state.search_modal_open { render_search_modal(state) } else { String::new() },
        video = state.video_modal.as_ref().map(render_video_modal).unwrap_or_default(),
        photo = state.photo_modal.as_ref().map(render_photo_modal).unwrap_or_default(),
    )
}

fn mega_groups() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        (
            "Kanal Utama & Pemerintahan",
            vec![
                ("Beranda", "/"),
                ("Daerah", "/kategori/daerah"),
                ("Nasional", "/kategori/nasional"),
                ("Pemerintahan", "/kategori/pemerintahan"),
                ("Politik", "/kategori/politik"),
                ("Hukum", "/kategori/hukum"),
                ("Ekonomi", "/kategori/ekonomi"),
                ("Profil", "/profil"),
                ("Opini", "/kategori/opini"),
            ],
        ),
        (
            "Seni, Budaya & Kearifan Lokal",
            vec![
                ("Seni", "/kategori/seni"),
                ("Budaya", "/kategori/budaya"),
                ("Pariwisata", "/kategori/pariwisata"),
                ("Sejarah", "/kategori/sejarah"),
                ("Kuliner", "/kategori/kuliner"),
                ("Kerajinan", "/kategori/kerajinan"),
                ("Pertanian", "/kategori/pertanian"),
                ("Ling. Hidup", "/kategori/lingkungan-hidup"),
            ],
        ),
        (
            "Masyarakat, Inovasi & Olahraga",
            vec![
                ("Pendidikan", "/kategori/pendidikan"),
                ("Kesehatan", "/kategori/kesehatan"),
                ("Perempuan", "/kategori/perempuan"),
                ("Anak Muda", "/kategori/anak-muda"),
                ("Teknologi", "/kategori/teknologi"),
                ("Sosial", "/kategori/sosial"),
                ("Olahraga", "/kategori/olahraga"),
                ("Profil Tokoh", "/kategori/profil"),
            ],
        ),
        (
            "Fitur Khusus & Multimedia",
            vec![
                ("Indeks Berita", "/indeks"),
                ("Breaking News", "/kategori/breaking-news"),
                ("Berita Baru", "/kategori/berita-baru"),
                ("Berita Populer", "/kategori/berita-populer"),
                ("Berita Foto", "/kategori/berita-foto"),
                ("Berita Video", "/kategori/berita-video"),
                ("Susunan Redaksi", "/redaksi"),
            ],
        ),
    ]
}

fn render_mega_directory() -> String {
    let mut cols = String::new();
    for (title, items) in mega_groups() {
        let mut links = String::new();
        for (lbl, path) in items {
            links.push_str(&format!(
                r#"<a class="mega-link" data-nav="{p}" href="{href}"><span>{lbl}</span><span>&rsaquo;</span></a>"#,
                p = path,
                href = esc(&app_url(path)),
                lbl = lbl
            ));
        }
        cols.push_str(&format!(
            r#"<div><div class="mega-col-title">{title}</div>{links}</div>"#,
            title = title,
            links = links
        ));
    }

    format!(
        r#"
<div class="mega-menu">
  <div class="container">
    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:14px;">
      <div>
        <strong style="color:var(--blue-dark);font-size:14px;text-transform:uppercase;">Direktori Lengkap 30 Kanal &amp; Fitur HAI Mr B.id</strong>
        <div style="font-size:11px;color:var(--subtle);">PT. Haji Abdullah Iman Cirebon — Media Multiplatform HAI MR B News</div>
      </div>
      <div style="display:flex;gap:8px;">
        <button type="button" class="btn-sm-red" data-action="open-bumper">▶ Video Bumper Official</button>
        <button type="button" class="btn-sm-blue" data-action="close-overlays">Tutup ✕</button>
      </div>
    </div>
    <div class="mega-grid">{cols}</div>
  </div>
</div>"#,
        cols = cols
    )
}

fn render_mobile_drawer(state: &AppState) -> String {
    let mut blocks = String::new();
    for (title, items) in mega_groups() {
        let mut btns = String::new();
        for (lbl, path) in items {
            btns.push_str(&format!(
                r#"<a data-nav="{p}" href="{href}" style="padding:8px 10px;border-radius:4px;background:#f2f5fa;font-size:12px;font-weight:700;color:#0f172a;display:block;">{lbl}</a>"#,
                p = path,
                href = esc(&app_url(path)),
                lbl = lbl
            ));
        }
        blocks.push_str(&format!(
            r#"<div style="margin-bottom:14px;"><div style="font-size:10px;font-weight:900;text-transform:uppercase;color:#c8102e;margin-bottom:6px;">{title}</div><div style="display:grid;grid-template-columns:1fr 1fr;gap:6px;">{btns}</div></div>"#,
            title = title,
            btns = btns
        ));
    }
    let _ = state;
    format!(
        r#"
<div class="drawer-backdrop" data-action="close-overlays">
  <div class="drawer-panel" data-stop="true">
    <div style="background:linear-gradient(90deg,#0f172a,#c8102e);color:#fff;padding:14px;display:flex;align-items:center;justify-content:space-between;">
      <strong>HAI Mr B.id — 30 Kanal</strong>
      <button type="button" data-action="close-overlays" style="background:rgba(255,255,255,0.2);border:none;color:#fff;padding:4px 10px;border-radius:4px;cursor:pointer;">✕</button>
    </div>
    <div style="flex:1;overflow-y:auto;padding:14px;">
      <button type="button" data-action="open-bumper" class="btn-bumper" style="width:100%;justify-content:center;margin-bottom:14px;">▶ Putar Video Bumper Official</button>
      {blocks}
    </div>
  </div>
</div>"#,
        blocks = blocks
    )
}

fn render_bookmarks_drawer(state: &AppState) -> String {
    let mut items = String::new();
    if state.bookmarks.is_empty() {
        items = r#"<div style="text-align:center;padding:40px 16px;color:#64748b;font-size:13px;">Belum ada berita tersimpan. Tekan tombol Simpan pada berita untuk membaca nanti.</div>"#.to_string();
    } else {
        for bm in &state.bookmarks {
            items.push_str(&format!(
                r#"
<div style="display:flex;gap:10px;padding:10px;border:1px solid #e2e8f0;border-radius:5px;margin-bottom:10px;background:#fff;align-items:center;">
  <img src="{img}" alt="{title}" style="width:68px;height:52px;object-fit:cover;border-radius:4px;flex-shrink:0;" />
  <div style="flex:1;min-width:0;">
    <div style="font-size:10px;font-weight:900;color:#c8102e;text-transform:uppercase;">{cat}</div>
    <a data-nav="/berita/{slug}" href="{href}" style="font-size:12px;font-weight:800;color:#0f172a;display:block;line-height:1.3;">{title}</a>
  </div>
  <button type="button" data-bookmark="{slug}" class="btn-sm-red" style="padding:4px 8px;">✕</button>
</div>"#,
                img = esc(&resolve_asset(&bm.thumbnail)),
                title = esc(&bm.title),
                cat = esc(&bm.category_name),
                slug = esc(&bm.slug),
                href = esc(&app_url(&format!("/berita/{}", bm.slug))),
            ));
        }
    }

    format!(
        r#"
<div class="drawer-backdrop right" data-action="close-overlays">
  <div class="drawer-panel" data-stop="true">
    <div style="background:#0f172a;color:#fff;padding:14px;display:flex;align-items:center;justify-content:space-between;border-bottom:3px solid #c8102e;">
      <strong>🔖 Berita Tersimpan ({count})</strong>
      <button type="button" data-action="close-overlays" style="background:rgba(255,255,255,0.2);border:none;color:#fff;padding:4px 10px;border-radius:4px;cursor:pointer;">✕</button>
    </div>
    <div style="flex:1;overflow-y:auto;padding:14px;background:#f2f5fa;">{items}</div>
    <div style="padding:12px;border-top:1px solid #e2e8f0;display:flex;justify-content:space-between;">
      <button type="button" data-action="clear-bookmarks" class="btn-sm-red">Hapus Semua</button>
      <button type="button" data-action="close-overlays" class="btn-sm-blue">Tutup</button>
    </div>
  </div>
</div>"#,
        count = state.bookmarks.len(),
        items = items
    )
}

fn render_search_modal(_state: &AppState) -> String {
    r#"
<div class="modal-backdrop" data-action="close-overlays">
  <div class="modal-panel" style="max-width:520px;padding:18px;" data-stop="true">
    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:12px;">
      <strong style="color:#0f172a;">🔍 Pencarian Berita HAI Mr B.id</strong>
      <button type="button" data-action="close-overlays" class="btn-sm-blue">✕</button>
    </div>
    <form class="search-box" data-form="modal-search">
      <input type="text" id="modal-search-q" placeholder="Ketik kata kunci berita..." autofocus />
      <button type="submit">Cari</button>
    </form>
  </div>
</div>"#.to_string()
}

fn render_video_modal(vid: &crate::models::Video) -> String {
    let player = if !vid.video_url.is_empty() {
        format!(
            r#"<video src="{src}" poster="{poster}" controls autoplay playsinline style="width:100%;aspect-ratio:16/9;background:#000;"></video>"#,
            src = esc(&resolve_asset(&vid.video_url)),
            poster = esc(&resolve_asset(if vid.thumbnail.is_empty() {
                "/images/logo-haimrb.jpg"
            } else {
                &vid.thumbnail
            })),
        )
    } else {
        format!(
            r#"<iframe src="https://www.youtube.com/embed/{yt}?autoplay=1" style="width:100%;aspect-ratio:16/9;border:none;" allow="autoplay; encrypted-media; picture-in-picture" allowfullscreen></iframe>"#,
            yt = esc(&vid.youtube_id),
        )
    };

    format!(
        r#"
<div class="modal-backdrop" data-action="close-overlays">
  <div class="modal-panel" style="background:#0b0f19;color:#fff;" data-stop="true">
    <div style="display:flex;justify-content:space-between;align-items:center;padding:10px 14px;background:#0f172a;border-bottom:2px solid #c8102e;">
      <span class="badge-red">{badge}</span>
      <button type="button" data-action="close-overlays" class="btn-sm-red">Tutup ✕</button>
    </div>
    {player}
    <div style="padding:14px 16px;">
      <h3 style="margin:0 0 6px;font-size:16px;">{title}</h3>
      <p style="margin:0;font-size:12.5px;color:#cbd5e1;">{cap}</p>
    </div>
  </div>
</div>"#,
        badge = if vid.is_official_bumper {
            "VIDEO BUMPER OFFICIAL • HAI MR B NEWS"
        } else {
            "BERITA VIDEO • HAI MR B NEWS"
        },
        player = player,
        title = esc(&vid.title),
        cap = esc(&vid.caption),
    )
}

fn render_photo_modal(art: &Article) -> String {
    format!(
        r#"
<div class="modal-backdrop" data-action="close-overlays">
  <div class="modal-panel" style="background:#0f172a;color:#fff;" data-stop="true">
    <div style="display:flex;justify-content:space-between;align-items:center;padding:10px 14px;background:#991b1b;">
      <span style="font-size:11px;font-weight:900;text-transform:uppercase;">📷 Berita Foto — HAI Mr B.id</span>
      <button type="button" data-action="close-overlays" class="btn-sm-blue">Tutup ✕</button>
    </div>
    <div style="background:#000;display:flex;justify-content:center;max-height:60vh;">
      <img src="{img}" alt="{title}" style="max-height:60vh;object-fit:contain;" />
    </div>
    <div style="padding:14px 16px;">
      <h3 style="margin:0 0 6px;font-size:16px;">{title}</h3>
      <p style="margin:0 0 10px;font-size:12.5px;color:#cbd5e1;">{cap}</p>
      <a data-nav="/berita/{slug}" href="{href}" style="color:#e2e8f0;font-size:12px;font-weight:800;">Baca Liputan Lengkap &rarr;</a>
    </div>
  </div>
</div>"#,
        img = esc(&resolve_asset(&art.thumbnail)),
        title = esc(&art.title),
        cap = esc(if art.caption.is_empty() {
            &art.excerpt
        } else {
            &art.caption
        }),
        slug = esc(&art.slug),
        href = esc(&app_url(&format!("/berita/{}", art.slug))),
    )
}

pub fn render_ad_slot(state: &AppState, position: &str) -> String {
    let ads = state.active_ads(position);
    let Some(ad) = ads.first() else {
        return String::new();
    };
    let target = if ad.target_url.is_empty() || ad.target_url == "#" {
        "#".to_string()
    } else if ad.target_url.starts_with("http") {
        ad.target_url.clone()
    } else {
        app_url(&ad.target_url)
    };
    let is_internal = !ad.target_url.starts_with("http") && !ad.target_url.is_empty();
    let nav_attr = if is_internal {
        format!(r#"data-nav="{}""#, esc(&ad.target_url))
    } else {
        r#"target="_blank" rel="noopener""#.to_string()
    };

    format!(
        r#"
<div class="ad-slot">
  <div class="ad-slot-label">
    <span>Advertorial &amp; Sponsor Resmi HAI Mr B.id</span>
    <span>Iklan: Tarsidi / Marketing: Sanita-Endel</span>
  </div>
  <a class="ad-banner-wrap" href="{href}" {nav_attr}>
    <img src="{img}" alt="{title}" />
    <div class="ad-banner-overlay">
      <div>
        <span class="badge-red" style="display:inline-block;margin-bottom:6px;">Mitra Resmi PT HAI Cirebon</span>
        <div style="font-size:17px;font-weight:900;line-height:1.25;">{title}</div>
        <div style="font-size:12px;color:#e2e8f0;margin-top:4px;">{desc}</div>
      </div>
    </div>
  </a>
</div>"#,
        href = esc(&target),
        nav_attr = nav_attr,
        img = esc(&resolve_asset(&ad.image)),
        title = esc(&ad.title),
        desc = esc(&ad.description),
    )
}

pub fn render_article_card_grid(state: &AppState, art: &Article) -> String {
    let saved = state.is_bookmarked(&art.slug);
    format!(
        r#"
<article class="desk-card" style="display:flex;flex-direction:column;border-top:3px solid #c8102e;">
  <a class="sub-card-img" data-nav="/berita/{slug}" href="{href}">
    <img src="{img}" alt="{title}" loading="lazy" />
    <span class="sub-card-cat" style="background:#c8102e;">{cat}</span>
  </a>
  <div class="sub-card-body" style="padding:13px;">
    <div>
      <a data-nav="/berita/{slug}" href="{href}">
        <h3 class="sub-card-title" style="font-size:14.5px;">{title}</h3>
      </a>
      <p style="font-size:12px;color:#475569;margin:7px 0 0;line-height:1.5;">{excerpt}</p>
    </div>
    <div style="display:flex;justify-content:space-between;align-items:center;margin-top:12px;padding-top:9px;border-top:1px solid #eef2f7;font-size:11px;color:#64748b;">
      <span>{author} &bull; {views} dibaca</span>
      <button type="button" class="bookmark-btn {bm_cls}" data-bookmark="{slug}">{bm_txt}</button>
    </div>
  </div>
</article>"#,
        slug = esc(&art.slug),
        href = esc(&app_url(&format!("/berita/{}", art.slug))),
        img = esc(&resolve_asset(&art.thumbnail)),
        title = esc(&art.title),
        cat = esc(&art.category_name),
        excerpt = esc(&art.excerpt),
        author = esc(&art.author_name),
        views = format_views(art.views),
        bm_cls = if saved { "saved" } else { "" },
        bm_txt = if saved { "Tersimpan" } else { "Simpan" },
    )
}
