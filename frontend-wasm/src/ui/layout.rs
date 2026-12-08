use crate::models::Article;
use crate::router::Route;
use crate::store::{app_url, esc, format_views, resolve_asset, today_id_label, AppState};

pub fn render_public_shell(state: &AppState, main_html: &str) -> String {
    let s = &state.db.settings;
    let breaking = state.breaking_articles();
    let mut ticker_items = String::new();
    for _copy in 0..2 {
        for art in &breaking {
            ticker_items.push_str(&format!(
                r#"<a class="ticker-item" data-nav="/berita/{slug}" href="{href}"><span class="ticker-cat">{cat}</span><span>{title}</span></a>"#,
                slug = esc(&art.slug),
                href = esc(&app_url(&format!("/berita/{}", art.slug))),
                cat = esc(&art.category_name),
                title = esc(&art.title),
            ));
        }
    }
    if ticker_items.is_empty() {
        ticker_items = r#"<span class="ticker-item">Selamat Datang di Portal Berita HAI Mr B.id — PT. Haji Abdullah Iman Cirebon</span>"#.to_string();
    }

    let tier1 = [
        ("beranda", "Beranda", "/"),
        ("daerah", "Daerah", "/kategori/daerah"),
        ("nasional", "Nasional", "/kategori/nasional"),
        ("pemerintahan", "Pemerintahan", "/kategori/pemerintahan"),
        ("politik", "Politik", "/kategori/politik"),
        ("hukum", "Hukum", "/kategori/hukum"),
        ("ekonomi", "Ekonomi", "/kategori/ekonomi"),
        ("pendidikan", "Pendidikan", "/kategori/pendidikan"),
        ("kesehatan", "Kesehatan", "/kategori/kesehatan"),
        ("teknologi", "Teknologi", "/kategori/teknologi"),
        ("olahraga", "Olahraga", "/kategori/olahraga"),
        ("opini", "Opini", "/kategori/opini"),
        ("profil", "Profil", "/profil"),
    ];

    let mut tier1_html = String::new();
    for (slug, name, path) in tier1 {
        let is_active = match &state.route {
            Route::Home if slug == "beranda" => true,
            Route::Category { slug: cs } if cs == slug => true,
            Route::Institutional { tab } if slug == "profil" && tab == "profil" => true,
            _ => false,
        };
        tier1_html.push_str(&format!(
            r#"<a class="nav-tab {act}" data-nav="{p}" href="{href}">{name}</a>"#,
            act = if is_active { "active" } else { "" },
            p = path,
            href = esc(&app_url(path)),
            name = name,
        ));
    }

    let special_feats = [
        ("breaking-news", "⚡ Breaking News", "/kategori/breaking-news", "feat-hot"),
        ("berita-baru", "Berita Baru", "/kategori/berita-baru", "feat-blue"),
        ("berita-populer", "🔥 Berita Populer", "/kategori/berita-populer", "feat-blue"),
        ("berita-foto", "📷 Berita Foto", "/kategori/berita-foto", "feat-blue"),
        ("berita-video", "▶ Berita Video", "/kategori/berita-video", "feat-blue"),
        ("indeks", "Indeks Berita", "/indeks", "feat-blue"),
    ];

    let mut tier2_html = String::new();
    for (slug, label, path, extra_cls) in special_feats {
        let act = match &state.route {
            Route::Category { slug: cs } if cs == slug => "active",
            Route::IndexNews { .. } if slug == "indeks" => "active",
            _ => "",
        };
        tier2_html.push_str(&format!(
            r#"<a class="sub-pill {extra} {act}" data-nav="{p}" href="{href}">{label}</a>"#,
            extra = extra_cls,
            act = act,
            p = path,
            href = esc(&app_url(path)),
            label = label,
        ));
    }

    let sub_rubrics = [
        ("seni", "Seni"),
        ("budaya", "Budaya"),
        ("pariwisata", "Pariwisata"),
        ("sejarah", "Sejarah"),
        ("kuliner", "Kuliner"),
        ("kerajinan", "Kerajinan"),
        ("pertanian", "Pertanian"),
        ("lingkungan-hidup", "Ling. Hidup"),
        ("perempuan", "Perempuan"),
        ("anak-muda", "Anak Muda"),
        ("sosial", "Sosial"),
    ];
    for (slug, name) in sub_rubrics {
        let act = matches!(&state.route, Route::Category { slug: cs } if cs == slug);
        let path = format!("/kategori/{}", slug);
        tier2_html.push_str(&format!(
            r#"<a class="sub-pill {act}" data-nav="{p}" href="{href}">{name}</a>"#,
            act = if act { "active" } else { "" },
            p = path,
            href = esc(&app_url(&path)),
            name = name,
        ));
    }

    let mut cat_options = String::from(r#"<option value="all">Semua Kanal</option>"#);
    for c in &state.db.categories {
        cat_options.push_str(&format!(
            r#"<option value="{slug}">{name}</option>"#,
            slug = esc(&c.slug),
            name = esc(&c.name)
        ));
    }

    let mega_html = if state.mega_open {
        render_mega_directory()
    } else {
        String::new()
    };

    let drawer_html = if state.drawer_open {
        render_mobile_drawer(state)
    } else {
        String::new()
    };

    let bookmarks_html = if state.bookmarks_open {
        render_bookmarks_drawer(state)
    } else {
        String::new()
    };

    let search_modal_html = if state.search_modal_open {
        render_search_modal(state)
    } else {
        String::new()
    };

    let video_modal_html = state
        .video_modal
        .as_ref()
        .map(render_video_modal)
        .unwrap_or_default();

    let photo_modal_html = state
        .photo_modal
        .as_ref()
        .map(render_photo_modal)
        .unwrap_or_default();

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

    let bm_badge = if state.bookmarks.is_empty() {
        String::new()
    } else {
        format!(r#"<span class="badge-count">{}</span>"#, state.bookmarks.len())
    };

    let top_ad = render_ad_slot(state, "top_header");

    format!(
        r##"
<div style="min-height:100vh;display:flex;flex-direction:column;padding-bottom:62px;">
  <header class="site-header">
    <!-- BAND 1: SIGNAL-RED LIVE BREAKING RIBBON -->
    <div class="breaking-ribbon">
      <div class="container breaking-ribbon-inner">
        <a class="breaking-tag" data-nav="/kategori/breaking-news" href="{br_href}">
          <span><i class="pulse-dot"></i> BREAKING NEWS</span>
        </a>
        <div class="ticker-viewport">
          <div class="ticker-track">{ticker_items}</div>
        </div>
        <div class="top-meta-links">
          <span>{today}</span>
          <span>|</span>
          <a data-nav="/profil" href="{profil_href}">Profil</a>
          <span>|</span>
          <a data-nav="/redaksi" href="{redaksi_href}">Redaksi</a>
          <span>|</span>
          <a data-nav="/indeks" href="{indeks_href}">Indeks</a>
        </div>
      </div>
    </div>

    <!-- BAND 2: 3-ZONE EDITORIAL MASTHEAD -->
    <div class="masthead">
      <div class="container masthead-inner">
        <a class="brand-lockup" data-nav="/" href="{home_href}">
          <img class="brand-emblem" src="{logo_src}" alt="HAI MR B News" />
          <div>
            <div class="brand-title-row">
              <span class="brand-hai">HAI</span>
              <span class="brand-mrb">MR B<span class="brand-dotid">.ID</span></span>
            </div>
            <div class="brand-sub">Media Multiplatform &bull; PT HAI Cirebon</div>
          </div>
        </a>

        <div class="masthead-search">
          <form class="search-box" data-form="header-search">
            <input type="text" id="hdr-search-q" placeholder="Cari berita daerah, nasional, seni, budaya, ekonomi..." />
            <select id="hdr-search-cat">{cat_options}</select>
            <button type="submit">Cari</button>
          </form>
          <div class="search-tags">
            <span>Topik:</span>
            <button type="button" data-quick-tag="Cirebon">#Cirebon</button>
            <button type="button" data-quick-tag="Gegesik">#Gegesik</button>
            <button type="button" data-quick-tag="Seni">#SeniBudaya</button>
            <button type="button" data-quick-tag="Ekonomi">#Ekonomi</button>
            <button type="button" data-quick-tag="Pertanian">#Pertanian</button>
          </div>
        </div>

        <div class="masthead-actions">
          <button type="button" class="btn-bumper" data-action="open-bumper">▶ Bumper Official</button>
          <button type="button" class="btn-icon-sq btn-mobile-hide" data-action="open-search-modal" title="Cari Berita">🔍</button>
          <button type="button" class="btn-icon-sq" data-action="toggle-bookmarks" title="Berita Tersimpan">🔖{bm_badge}</button>
          {social_html}
          <button type="button" class="btn-menu-all" data-action="toggle-mega">☰ 30 Kanal</button>
        </div>
      </div>
    </div>

    <!-- BAND 3: ROYAL BLUE TABULAR BAR + ICE-BLUE SUB-DESK -->
    <div class="nav-primary-bar">
      <div class="container">
        <nav class="nav-scroll" aria-label="Kanal Utama">{tier1_html}</nav>
      </div>
    </div>
    <div class="nav-sub-bar">
      <div class="container">
        <nav class="nav-scroll" aria-label="Fitur dan Rubrik">{tier2_html}</nav>
      </div>
    </div>

    {mega_html}
  </header>

  <main style="flex:1;">
    <div class="container" style="padding-top:14px;">{top_ad}</div>
    {main_html}
  </main>

  <!-- DUAL-BAND ARCHITECTURAL FOOTER (MERAH + BIRU) -->
  <footer>
    <div class="footer-red-strip">
      <div class="container footer-red-inner">
        <div>
          <div style="font-size:10px;font-weight:900;letter-spacing:0.1em;text-transform:uppercase;color:#fde68a;">
            {banner_sub}
          </div>
          <div style="font-size:16px;font-weight:900;letter-spacing:0.02em;">
            {banner_title} — PT. Haji Abdullah Iman Cirebon
          </div>
        </div>
        <div style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;">
          <a href="https://wa.me/628138839049" target="_blank" rel="noopener" style="background:#082567;color:#fff;padding:7px 12px;border-radius:4px;font-size:11.5px;font-weight:800;">
            WA Hotline 1: 08138839049
          </a>
          <a href="https://wa.me/628981256242" target="_blank" rel="noopener" style="background:#ffffff;color:#082567;padding:7px 12px;border-radius:4px;font-size:11.5px;font-weight:800;">
            WA Hotline 2: 08981256242
          </a>
        </div>
      </div>
    </div>

    <div class="footer-blue-main">
      <div class="container">
        <div class="footer-cols">
          <div>
            <div style="display:flex;align-items:center;gap:12px;margin-bottom:12px;">
              <img src="{logo_src}" alt="HAI MR B News" style="height:52px;width:52px;border-radius:50%;background:#fff;padding:2px;" />
              <div>
                <div style="font-size:18px;font-weight:900;color:#ffffff;">HAI MR B<span style="color:#f5b700;">.ID</span></div>
                <div style="font-size:10.5px;font-weight:700;color:#93c5fd;">{company}</div>
              </div>
            </div>
            <p style="line-height:1.65;color:#cbd5e1;margin:0 0 12px;">{desc}</p>
            <div style="background:rgba(255,255,255,0.07);border:1px solid rgba(255,255,255,0.14);border-radius:5px;padding:10px 12px;font-size:11px;line-height:1.6;">
              <strong style="color:#f5b700;display:block;margin-bottom:3px;">LEGALITAS PERUSAHAAN PERS:</strong>
              AHU: <strong>{ahu}</strong> &bull; NPWP: <strong>{npwp}</strong><br/>
              NIB: <strong>{nib}</strong> &bull; KBLI: <strong>{kbli}</strong><br/>
              Pemimpin Perusahaan/Redaksi: <strong style="color:#fff;">{leader}</strong>
            </div>
          </div>

          <div>
            <h4 style="margin:0 0 10px;font-size:12px;font-weight:900;text-transform:uppercase;color:#f5b700;letter-spacing:0.06em;">
              25 Rubrik &amp; Fitur Portal
            </h4>
            <div class="footer-rubrics">
              <a data-nav="/kategori/daerah" href="{u_daerah}">Daerah</a>
              <a data-nav="/kategori/nasional" href="{u_nasional}">Nasional</a>
              <a data-nav="/kategori/seni" href="{u_seni}">Seni</a>
              <a data-nav="/kategori/budaya" href="{u_budaya}">Budaya</a>
              <a data-nav="/kategori/pariwisata" href="{u_par}">Pariwisata</a>
              <a data-nav="/kategori/sejarah" href="{u_sej}">Sejarah</a>
              <a data-nav="/kategori/kuliner" href="{u_kul}">Kuliner</a>
              <a data-nav="/kategori/kerajinan" href="{u_ker}">Kerajinan</a>
              <a data-nav="/kategori/pendidikan" href="{u_pen}">Pendidikan</a>
              <a data-nav="/kategori/kesehatan" href="{u_kes}">Kesehatan</a>
              <a data-nav="/kategori/ekonomi" href="{u_eko}">Ekonomi</a>
              <a data-nav="/kategori/politik" href="{u_pol}">Politik</a>
              <a data-nav="/kategori/hukum" href="{u_huk}">Hukum</a>
              <a data-nav="/kategori/pemerintahan" href="{u_pem}">Pemerintahan</a>
              <a data-nav="/kategori/pertanian" href="{u_per}">Pertanian</a>
              <a data-nav="/kategori/lingkungan-hidup" href="{u_lh}">Ling. Hidup</a>
              <a data-nav="/kategori/perempuan" href="{u_pr}">Perempuan</a>
              <a data-nav="/kategori/anak-muda" href="{u_am}">Anak Muda</a>
              <a data-nav="/kategori/teknologi" href="{u_tek}">Teknologi</a>
              <a data-nav="/kategori/sosial" href="{u_sos}">Sosial</a>
              <a data-nav="/profil" href="{profil_href}">Profil</a>
              <a data-nav="/kategori/opini" href="{u_opi}">Opini</a>
              <a data-nav="/kategori/olahraga" href="{u_ola}">Olahraga</a>
              <a data-nav="/indeks" href="{indeks_href}">Indeks Berita</a>
              <a data-nav="/kategori/breaking-news" href="{br_href}">Breaking News</a>
              <a data-nav="/kategori/berita-baru" href="{u_baru}">Berita Baru</a>
              <a data-nav="/kategori/berita-populer" href="{u_pop}">Berita Populer</a>
              <a data-nav="/kategori/berita-foto" href="{u_foto}">Berita Foto</a>
              <a data-nav="/kategori/berita-video" href="{u_vid}">Berita Video</a>
              <a data-nav="/redaksi" href="{redaksi_href}">Redaksi</a>
            </div>
          </div>

          <div style="line-height:1.7;">
            <h4 style="margin:0 0 10px;font-size:12px;font-weight:900;text-transform:uppercase;color:#f5b700;letter-spacing:0.06em;">
              Alamat Redaksi &amp; Kontak
            </h4>
            <div>📍 {addr}</div>
            <div>📞 Hotline: <strong style="color:#fff;">{hotline}</strong></div>
            <div>✉️ Email: <a href="mailto:{email}" style="color:#93c5fd;font-weight:700;">{email}</a></div>
            <div style="margin-top:10px;display:flex;flex-wrap:wrap;gap:8px;font-size:11px;font-weight:700;">
              <a data-nav="/kode-etik" href="{u_ke}" style="color:#f5b700;">Kode Etik</a> &bull;
              <a data-nav="/pedoman-media-siber" href="{u_pms}" style="color:#f5b700;">Pedoman Siber</a> &bull;
              <a data-nav="/privacy-policy" href="{u_priv}" style="color:#f5b700;">Privasi</a> &bull;
              <a data-nav="/disclaimer" href="{u_disc}" style="color:#f5b700;">Disclaimer</a>
            </div>
          </div>
        </div>

        <div class="footer-bottom">
          <div>
            {copy_prefix} <strong style="color:#ffffff;">{copy_text}</strong> &bull;
            <span style="color:#93c5fd;">Built with 100% Pure Rust &amp; WebAssembly</span>
          </div>
          <div style="display:flex;gap:14px;align-items:center;">
            <a data-nav="/admin/login" href="{u_adm}" style="color:#94a3b8;">CMS Redaksi</a>
            <button type="button" data-action="scroll-top" style="background:none;border:none;color:#f5b700;font-weight:800;cursor:pointer;">
              Kembali ke Atas &uarr;
            </button>
          </div>
        </div>
      </div>
    </div>
  </footer>

  <!-- MOBILE BOTTOM BAR -->
  <nav class="mobile-bottom-nav" aria-label="Navigasi Mobile">
    <a class="mobile-nav-item" data-nav="/" href="{home_href}">🏠<span>Beranda</span></a>
    <button type="button" class="mobile-nav-item" data-action="toggle-drawer">☰<span>30 Kanal</span></button>
    <button type="button" class="mobile-nav-item" data-action="open-search-modal">🔍<span>Cari</span></button>
    <a class="mobile-nav-item" data-nav="/indeks" href="{indeks_href}">📰<span>Indeks</span></a>
    <a class="mobile-nav-item" data-nav="/redaksi" href="{redaksi_href}">👥<span>Redaksi</span></a>
  </nav>

  {drawer_html}
  {bookmarks_html}
  {search_modal_html}
  {video_modal_html}
  {photo_modal_html}
  {toast_html}
</div>
"##,
        br_href = esc(&app_url("/kategori/breaking-news")),
        ticker_items = ticker_items,
        today = esc(&today_id_label()),
        profil_href = esc(&app_url("/profil")),
        redaksi_href = esc(&app_url("/redaksi")),
        indeks_href = esc(&app_url("/indeks")),
        home_href = esc(&app_url("/")),
        logo_src = esc(&resolve_asset("/images/logo-haimrb.jpg")),
        cat_options = cat_options,
        bm_badge = bm_badge,
        social_html = {
            let mut items = String::new();
            for (url, cls, title, label) in [
                (&s.youtube_url, "soc-yt", "YouTube", "YT"),
                (&s.instagram_url, "soc-ig", "Instagram", "IG"),
                (&s.facebook_url, "soc-fb", "Facebook", "FB"),
                (&s.tiktok_url, "soc-tt", "TikTok", "TT"),
                (&s.twitter_url, "soc-x", "X", "X"),
            ] {
                let u = url.trim();
                if !u.is_empty() && u != "#" {
                    items.push_str(&format!(
                        r#"<a class="soc-sq {cls}" href="{u}" target="_blank" rel="noopener" title="{title}">{label}</a>"#,
                        cls = cls,
                        u = esc(u),
                        title = title,
                        label = label
                    ));
                }
            }
            if items.is_empty() {
                String::new()
            } else {
                format!(r#"<div class="social-squares">{items}</div>"#)
            }
        },
        tier1_html = tier1_html,
        tier2_html = tier2_html,
        mega_html = mega_html,
        top_ad = top_ad,
        main_html = main_html,
        banner_sub = esc(&s.footer_banner_subtitle),
        banner_title = esc(&s.footer_banner_title),
        company = esc(&s.company_name),
        desc = esc(&s.site_description),
        ahu = esc(&s.company_ahu),
        npwp = esc(&s.company_npwp),
        nib = esc(&s.company_nib),
        kbli = esc(&s.company_kbli),
        leader = esc(&s.leader_name),
        u_daerah = esc(&app_url("/kategori/daerah")),
        u_nasional = esc(&app_url("/kategori/nasional")),
        u_seni = esc(&app_url("/kategori/seni")),
        u_budaya = esc(&app_url("/kategori/budaya")),
        u_par = esc(&app_url("/kategori/pariwisata")),
        u_sej = esc(&app_url("/kategori/sejarah")),
        u_kul = esc(&app_url("/kategori/kuliner")),
        u_ker = esc(&app_url("/kategori/kerajinan")),
        u_pen = esc(&app_url("/kategori/pendidikan")),
        u_kes = esc(&app_url("/kategori/kesehatan")),
        u_eko = esc(&app_url("/kategori/ekonomi")),
        u_pol = esc(&app_url("/kategori/politik")),
        u_huk = esc(&app_url("/kategori/hukum")),
        u_pem = esc(&app_url("/kategori/pemerintahan")),
        u_per = esc(&app_url("/kategori/pertanian")),
        u_lh = esc(&app_url("/kategori/lingkungan-hidup")),
        u_pr = esc(&app_url("/kategori/perempuan")),
        u_am = esc(&app_url("/kategori/anak-muda")),
        u_tek = esc(&app_url("/kategori/teknologi")),
        u_sos = esc(&app_url("/kategori/sosial")),
        u_opi = esc(&app_url("/kategori/opini")),
        u_ola = esc(&app_url("/kategori/olahraga")),
        u_baru = esc(&app_url("/kategori/berita-baru")),
        u_pop = esc(&app_url("/kategori/berita-populer")),
        u_foto = esc(&app_url("/kategori/berita-foto")),
        u_vid = esc(&app_url("/kategori/berita-video")),
        addr = esc(&s.office_address),
        hotline = esc(&s.hotline_phone),
        email = esc(&s.redaksi_email),
        u_ke = esc(&app_url("/kode-etik")),
        u_pms = esc(&app_url("/pedoman-media-siber")),
        u_priv = esc(&app_url("/privacy-policy")),
        u_disc = esc(&app_url("/disclaimer")),
        copy_prefix = esc(&s.footer_copyright_prefix),
        copy_text = esc(&s.footer_copyright),
        u_adm = esc(&app_url("/admin/login")),
        drawer_html = drawer_html,
        bookmarks_html = bookmarks_html,
        search_modal_html = search_modal_html,
        video_modal_html = video_modal_html,
        photo_modal_html = photo_modal_html,
        toast_html = toast_html,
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
            r#"<div style="margin-bottom:14px;"><div style="font-size:10px;font-weight:900;text-transform:uppercase;color:#d9141d;margin-bottom:6px;">{title}</div><div style="display:grid;grid-template-columns:1fr 1fr;gap:6px;">{btns}</div></div>"#,
            title = title,
            btns = btns
        ));
    }
    let _ = state;
    format!(
        r#"
<div class="drawer-backdrop" data-action="close-overlays">
  <div class="drawer-panel" data-stop="true">
    <div style="background:linear-gradient(90deg,#082567,#d9141d);color:#fff;padding:14px;display:flex;align-items:center;justify-content:space-between;">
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
<div style="display:flex;gap:10px;padding:10px;border:1px solid #d8e0ee;border-radius:5px;margin-bottom:10px;background:#fff;align-items:center;">
  <img src="{img}" alt="{title}" style="width:68px;height:52px;object-fit:cover;border-radius:4px;flex-shrink:0;" />
  <div style="flex:1;min-width:0;">
    <div style="font-size:10px;font-weight:900;color:#d9141d;text-transform:uppercase;">{cat}</div>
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
    <div style="background:#082567;color:#fff;padding:14px;display:flex;align-items:center;justify-content:space-between;border-bottom:3px solid #d9141d;">
      <strong>🔖 Berita Tersimpan ({count})</strong>
      <button type="button" data-action="close-overlays" style="background:rgba(255,255,255,0.2);border:none;color:#fff;padding:4px 10px;border-radius:4px;cursor:pointer;">✕</button>
    </div>
    <div style="flex:1;overflow-y:auto;padding:14px;background:#f2f5fa;">{items}</div>
    <div style="padding:12px;border-top:1px solid #d8e0ee;display:flex;justify-content:space-between;">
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
      <strong style="color:#082567;">🔍 Pencarian Berita HAI Mr B.id</strong>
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
  <div class="modal-panel" style="background:#04153b;color:#fff;" data-stop="true">
    <div style="display:flex;justify-content:space-between;align-items:center;padding:10px 14px;background:#082567;border-bottom:2px solid #d9141d;">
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
    <div style="display:flex;justify-content:space-between;align-items:center;padding:10px 14px;background:#9e0b12;">
      <span style="font-size:11px;font-weight:900;text-transform:uppercase;">📷 Berita Foto — HAI Mr B.id</span>
      <button type="button" data-action="close-overlays" class="btn-sm-blue">Tutup ✕</button>
    </div>
    <div style="background:#000;display:flex;justify-content:center;max-height:60vh;">
      <img src="{img}" alt="{title}" style="max-height:60vh;object-fit:contain;" />
    </div>
    <div style="padding:14px 16px;">
      <h3 style="margin:0 0 6px;font-size:16px;">{title}</h3>
      <p style="margin:0 0 10px;font-size:12.5px;color:#cbd5e1;">{cap}</p>
      <a data-nav="/berita/{slug}" href="{href}" style="color:#f5b700;font-size:12px;font-weight:800;">Baca Liputan Lengkap &rarr;</a>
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
<article class="desk-card" style="display:flex;flex-direction:column;border-top:3px solid #0b3c9d;">
  <a class="sub-card-img" data-nav="/berita/{slug}" href="{href}">
    <img src="{img}" alt="{title}" loading="lazy" />
    <span class="sub-card-cat" style="background:#d9141d;">{cat}</span>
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
