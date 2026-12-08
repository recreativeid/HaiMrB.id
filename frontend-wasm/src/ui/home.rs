use crate::models::Article;
use crate::store::{
    app_url, esc, format_date_short, format_time_wib, format_views, resolve_asset, AppState,
};
use crate::ui::layout::render_ad_slot;

pub fn render_home(state: &AppState) -> String {
    let all = state.published_articles();
    if all.is_empty() {
        return format!(
            r#"
<div class="container main-wrap">
  <div class="desk-card" style="padding:48px 24px;text-align:center;border-top:4px solid #d9141d;">
    <img src="{logo}" alt="HAI Mr B.id" style="height:88px;margin:0 auto 14px;border-radius:50%;border:3px solid #0b3c9d;" />
    <h1 style="margin:0 0 8px;color:#082567;">Portal Berita HAI Mr B.id Siap Digunakan</h1>
    <p style="color:#475569;max-width:520px;margin:0 auto 18px;font-size:13.5px;">
      Belum ada artikel berita yang tayang. Silakan masuk ke Panel CMS Redaksi untuk mulai menerbitkan berita baru.
    </p>
    <a class="btn-primary" data-nav="/admin/berita" href="{adm}">+ Tulis Berita Baru</a>
  </div>
</div>"#,
            logo = esc(&resolve_asset("/images/logo-haimrb.jpg")),
            adm = esc(&app_url("/admin/berita")),
        );
    }

    let slides = state.hero_slides();
    let hero_idx = if slides.is_empty() {
        0
    } else {
        state.hero_index % slides.len()
    };
    let lead = slides.get(hero_idx).unwrap_or(&all[0]);

    // 1. LEFT RAIL (3 cols): Linimasa Berita Baru
    let mut wire_html = String::new();
    for art in all.iter().take(7) {
        wire_html.push_str(&format!(
            r#"
<div class="wire-item">
  <div class="wire-meta">
    <span>{wib}</span>
    <span>&bull;</span>
    <span class="wire-cat">{cat}</span>
  </div>
  <a class="wire-title" data-nav="/berita/{slug}" href="{href}">{title}</a>
</div>"#,
            wib = esc(&format_time_wib(&art.published_at)),
            cat = esc(&art.category_name),
            slug = esc(&art.slug),
            href = esc(&app_url(&format!("/berita/{}", art.slug))),
            title = esc(&art.title),
        ));
    }

    // 2. CENTER STAGE (6 cols): Lead Story + 2x2 Magazine Matrix
    let mut dots_html = String::new();
    for (i, _) in slides.iter().enumerate() {
        dots_html.push_str(&format!(
            r#"<button type="button" class="hero-dot {act}" data-hero-idx="{i}">{num}</button>"#,
            act = if i == hero_idx { "active" } else { "" },
            i = i,
            num = i + 1,
        ));
    }

    let mut matrix_html = String::new();
    for sub in slides.iter().enumerate().filter(|(i, _)| *i != hero_idx).map(|(_, a)| a).take(4) {
        matrix_html.push_str(&format!(
            r#"
<article class="sub-card">
  <a class="sub-card-img" data-nav="/berita/{slug}" href="{href}">
    <img src="{img}" alt="{title}" />
    <span class="sub-card-cat">{cat}</span>
  </a>
  <div class="sub-card-body">
    <a data-nav="/berita/{slug}" href="{href}"><h3 class="sub-card-title">{title}</h3></a>
    <div class="sub-card-time">{dt} &bull; {author}</div>
  </div>
</article>"#,
            slug = esc(&sub.slug),
            href = esc(&app_url(&format!("/berita/{}", sub.slug))),
            img = esc(&resolve_asset(&sub.thumbnail)),
            title = esc(&sub.title),
            cat = esc(&sub.category_name),
            dt = esc(&format_date_short(&sub.published_at)),
            author = esc(&sub.author_name),
        ));
    }

    // 3. RIGHT RAIL (3 cols): Official Bumper Monitor + Duotone Top 5 Popular
    let bumper = state.official_bumper_video();
    let popular = state.popular_articles(5);
    let mut pop_html = String::new();
    for (idx, art) in popular.iter().enumerate() {
        pop_html.push_str(&format!(
            r#"
<div class="pop-item">
  <div class="pop-num">0{rank}</div>
  <div>
    <a class="pop-title" data-nav="/berita/{slug}" href="{href}">{title}</a>
    <div class="pop-meta">{cat} &bull; {views} dibaca</div>
  </div>
</div>"#,
            rank = idx + 1,
            slug = esc(&art.slug),
            href = esc(&app_url(&format!("/berita/{}", art.slug))),
            title = esc(&art.title),
            cat = esc(&art.category_name),
            views = format_views(art.views),
        ));
    }

    // 4. INTERACTIVE RUBRIC STREAM + PT HAI CIREBON PRESS BOX
    let tabs = [
        ("all", "Semua"),
        ("daerah", "Daerah"),
        ("nasional", "Nasional"),
        ("pemerintahan", "Pemerintahan"),
        ("seni", "Seni"),
        ("budaya", "Budaya"),
        ("pariwisata", "Pariwisata"),
        ("kuliner", "Kuliner"),
        ("ekonomi", "Ekonomi"),
        ("politik", "Politik"),
        ("hukum", "Hukum"),
        ("pertanian", "Pertanian"),
        ("teknologi", "Teknologi"),
        ("olahraga", "Olahraga"),
    ];
    let mut chips_html = String::new();
    for (slug, lbl) in tabs {
        chips_html.push_str(&format!(
            r#"<button type="button" class="chip-btn {act}" data-home-filter="{slug}">{lbl}</button>"#,
            act = if state.active_filter == slug { "active" } else { "" },
            slug = slug,
            lbl = lbl,
        ));
    }

    let filtered: Vec<&Article> = if state.active_filter == "all" {
        all.iter().take(8).collect()
    } else {
        all.iter()
            .filter(|a| a.category_slug == state.active_filter)
            .take(8)
            .collect()
    };
    let mut stream_rows = String::new();
    if filtered.is_empty() {
        stream_rows = r#"<div style="padding:24px;text-align:center;color:#64748b;font-size:13px;">Belum ada berita pada rubrik ini.</div>"#.to_string();
    } else {
        for art in filtered {
            let saved = state.is_bookmarked(&art.slug);
            stream_rows.push_str(&format!(
                r#"
<article class="feed-row">
  <a class="feed-thumb" data-nav="/berita/{slug}" href="{href}">
    <img src="{img}" alt="{title}" loading="lazy" />
  </a>
  <div class="feed-body">
    <div>
      <div class="feed-cat-row">
        <span class="feed-cat">{cat}</span>
        <button type="button" class="bookmark-btn {bm_cls}" data-bookmark="{slug}">{bm_txt}</button>
      </div>
      <a data-nav="/berita/{slug}" href="{href}"><h3 class="feed-title">{title}</h3></a>
      <p class="feed-excerpt">{excerpt}</p>
    </div>
    <div class="feed-meta">
      <span>{author}</span>
      <span>&bull;</span>
      <span>{dt}</span>
      <span>&bull;</span>
      <span>{views} dibaca</span>
    </div>
  </div>
</article>"#,
                slug = esc(&art.slug),
                href = esc(&app_url(&format!("/berita/{}", art.slug))),
                img = esc(&resolve_asset(&art.thumbnail)),
                title = esc(&art.title),
                cat = esc(&art.category_name),
                bm_cls = if saved { "saved" } else { "" },
                bm_txt = if saved { "Tersimpan" } else { "Simpan" },
                excerpt = esc(&art.excerpt),
                author = esc(&art.author_name),
                dt = esc(&format_date_short(&art.published_at)),
                views = format_views(art.views),
            ));
        }
    }

    // Opini & Profil sidebar widget
    let op_list: Vec<&Article> = all
        .iter()
        .filter(|a| a.category_slug == "opini" || a.category_slug == "profil")
        .take(3)
        .collect();
    let mut op_html = String::new();
    for art in op_list {
        op_html.push_str(&format!(
            r#"<a class="desk-col-item" data-nav="/berita/{slug}" href="{href}"><span style="color:#d9141d;font-size:10px;text-transform:uppercase;display:block;">{cat}</span>{title}</a>"#,
            slug = esc(&art.slug),
            href = esc(&app_url(&format!("/berita/{}", art.slug))),
            cat = esc(&art.category_name),
            title = esc(&art.title),
        ));
    }

    // 5. SPLIT DUAL-COLOR MULTIMEDIA STUDIO (BLUE VIDEO + RED PHOTO)
    let mut video_cards = String::new();
    for vid in state.db.videos.iter().filter(|v| v.is_active).take(4) {
        let thumb = if !vid.youtube_id.is_empty() {
            format!("https://img.youtube.com/vi/{}/hqdefault.jpg", vid.youtube_id)
        } else {
            resolve_asset(if vid.thumbnail.is_empty() {
                "/images/logo-haimrb.jpg"
            } else {
                &vid.thumbnail
            })
        };
        video_cards.push_str(&format!(
            r#"
<button type="button" class="video-tile" data-video-id="{id}">
  <div class="video-tile-thumb">
    <img src="{thumb}" alt="{title}" />
    <div class="play-overlay"><span class="play-circle">▶</span></div>
    <span class="badge-red" style="position:absolute;top:8px;left:8px;">{badge}</span>
  </div>
  <div style="padding:10px;">
    <div style="font-size:12.5px;font-weight:800;line-height:1.35;">{title}</div>
    <div style="font-size:10.5px;color:#bfdbfe;margin-top:4px;">{dur}</div>
  </div>
</button>"#,
            id = vid.id,
            thumb = esc(&thumb),
            title = esc(&vid.title),
            badge = if vid.is_official_bumper {
                "OFFICIAL BUMPER"
            } else {
                &vid.category_name
            },
            dur = esc(&vid.duration),
        ));
    }

    let photo_arts: Vec<&Article> = {
        let f: Vec<&Article> = all
            .iter()
            .filter(|a| a.category_slug == "berita-foto" || a.category_slug == "foto")
            .take(3)
            .collect();
        if f.is_empty() {
            all.iter().skip(2).take(3).collect()
        } else {
            f
        }
    };
    let mut photo_cards = String::new();
    for art in photo_arts {
        photo_cards.push_str(&format!(
            r#"
<button type="button" class="photo-tile" data-photo-slug="{slug}">
  <img src="{img}" alt="{title}" />
  <div class="photo-cap">
    <span class="badge-blue" style="align-self:flex-start;margin-bottom:4px;">📷 {cat}</span>
    <div style="font-size:12px;font-weight:800;line-height:1.3;">{title}</div>
  </div>
</button>"#,
            slug = esc(&art.slug),
            img = esc(&resolve_asset(&art.thumbnail)),
            title = esc(&art.title),
            cat = esc(&art.category_name),
        ));
    }

    // 6. 4-COLUMN NEWSPAPER DESK (ALL REMAINING RUBRICS)
    let desk_specs = [
        ("Seni, Budaya & Sejarah", &["seni", "budaya", "sejarah"][..], false),
        ("Pariwisata, Kuliner & Kerajinan", &["pariwisata", "kuliner", "kerajinan"][..], true),
        ("Ekonomi, Pertanian & Ling. Hidup", &["ekonomi", "pertanian", "lingkungan-hidup"][..], false),
        ("Perempuan, Anak Muda, Sosial & Olahraga", &["perempuan", "anak-muda", "sosial", "olahraga", "pendidikan", "kesehatan"][..], true),
    ];
    let mut desk4_html = String::new();
    for (title, slugs, is_red) in desk_specs {
        let items: Vec<&Article> = all
            .iter()
            .filter(|a| slugs.contains(&a.category_slug.as_str()))
            .take(4)
            .collect();
        let mut body = String::new();
        if let Some(first) = items.first() {
            body.push_str(&format!(
                r#"
<div class="desk-col-lead">
  <a data-nav="/berita/{slug}" href="{href}">
    <img src="{img}" alt="{t}" />
    <div style="font-size:13.5px;font-weight:800;line-height:1.35;margin-bottom:8px;">{t}</div>
  </a>
</div>"#,
                slug = esc(&first.slug),
                href = esc(&app_url(&format!("/berita/{}", first.slug))),
                img = esc(&resolve_asset(&first.thumbnail)),
                t = esc(&first.title),
            ));
            for extra in items.iter().skip(1) {
                body.push_str(&format!(
                    r#"<a class="desk-col-item" data-nav="/berita/{slug}" href="{href}">{t}</a>"#,
                    slug = esc(&extra.slug),
                    href = esc(&app_url(&format!("/berita/{}", extra.slug))),
                    t = esc(&extra.title),
                ));
            }
        }
        desk4_html.push_str(&format!(
            r#"<div class="desk-col {cls}"><div class="desk-col-head">{title}</div>{body}</div>"#,
            cls = if is_red { "alt-red" } else { "" },
            title = title,
            body = body,
        ));
    }

    let mid_ad = render_ad_slot(state, "home_middle");
    let bot_ad = render_ad_slot(state, "home_bottom");
    let side_ad = render_ad_slot(state, "sidebar");

    format!(
        r##"
<div class="container main-wrap">
  <!-- 3 - 6 - 3 NEWSROOM DESK -->
  <section class="newsroom-grid">
    <!-- LEFT 3 COLS: LINIMASA BERITA BARU -->
    <aside class="desk-card">
      <div class="desk-card-head">
        <span>🕒 Linimasa Berita Baru</span>
        <a data-nav="/indeks" href="{u_indeks}" style="color:#f5b700;font-size:10.5px;">Indeks &rarr;</a>
      </div>
      <div class="wire-list">{wire_html}</div>
    </aside>

    <!-- CENTER 6 COLS: LAPORAN UTAMA + 2x2 MATRIX -->
    <div>
      <article class="lead-box">
        <a class="lead-photo-wrap" style="display:block;" data-nav="/berita/{lead_slug}" href="{lead_href}">
          <img src="{lead_img}" alt="{lead_title}" />
          <div class="lead-badge-bar">
            <span class="badge-red">LAPORAN UTAMA</span>
            <span class="badge-blue">{lead_cat}</span>
          </div>
        </a>
        <div class="lead-deck">
          <a data-nav="/berita/{lead_slug}" href="{lead_href}">
            <h1 class="lead-title">{lead_title}</h1>
          </a>
          <p class="lead-excerpt">{lead_excerpt}</p>
          <div class="lead-footer">
            <span>Oleh <strong style="color:#082567;">{lead_author}</strong> &bull; {lead_dt} &bull; {lead_views} dibaca</span>
            <div class="hero-dots">{dots_html}</div>
          </div>
        </div>
      </article>

      <div class="sub-matrix">{matrix_html}</div>
    </div>

    <!-- RIGHT 3 COLS: OFFICIAL VIDEO BUMPER MONITOR + TOP 5 POPULER -->
    <aside style="display:flex;flex-direction:column;gap:16px;">
      <div class="tv-monitor">
        <div class="desk-card-head red-head">
          <span>📺 Video Bumper Official</span>
          <button type="button" class="btn-sm-blue" data-action="open-bumper" style="padding:3px 8px;">Layar Penuh</button>
        </div>
        <video src="{bumper_src}" poster="{logo_src}" autoplay muted loop playsinline controls></video>
        <div class="tv-bar">
          <div>
            <strong style="display:block;color:#f5b700;">HAI MR B News</strong>
            <span style="font-size:10px;color:#cbd5e1;">PT. Haji Abdullah Iman Cirebon</span>
          </div>
          <button type="button" class="btn-sm-red" data-action="open-bumper">▶ Putar</button>
        </div>
      </div>

      <div class="desk-card">
        <div class="desk-card-head">
          <span>🔥 Berita Populer</span>
          <a data-nav="/kategori/berita-populer" href="{u_pop}" style="color:#f5b700;font-size:10.5px;">Semua &rarr;</a>
        </div>
        <div class="pop-list">{pop_html}</div>
      </div>
    </aside>
  </section>

  <!-- STREAM & PRESS BOX -->
  <section class="stream-grid">
    <div>
      <div class="section-head">
        <h2 class="section-title"><span class="bar"></span> Arus Berita Terbaru &amp; Rubrik</h2>
        <a class="section-more" data-nav="/kategori/berita-baru" href="{u_baru}">Semua Berita Baru &rarr;</a>
      </div>
      <div class="chip-row">{chips_html}</div>
      <div class="feed-list">{stream_rows}</div>
    </div>

    <aside style="display:flex;flex-direction:column;gap:16px;">
      <div class="press-box">
        <div class="press-box-header">
          <img src="{logo_src}" alt="HAI MR B News" />
          <div>
            <div style="font-size:10px;font-weight:900;color:#f5b700;text-transform:uppercase;">Media Multiplatform</div>
            <div style="font-size:14px;font-weight:900;">PT. Haji Abdullah Iman Cirebon</div>
          </div>
        </div>
        <div class="legal-grid">
          <div>AHU: <strong>{ahu}</strong></div>
          <div>NPWP: <strong>{npwp}</strong></div>
          <div>NIB: <strong>{nib}</strong></div>
          <div>KBLI: <strong>{kbli}</strong></div>
        </div>
        <div style="font-size:11.5px;line-height:1.6;margin-bottom:12px;">
          <div>Pemimpin Redaksi: <strong>{leader}</strong></div>
          <div>Hotline WA: <strong style="color:#f5b700;">08138839049 / 08981256242</strong></div>
        </div>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;">
          <a data-nav="/redaksi" href="{u_red}" style="text-align:center;background:#d9141d;color:#fff;padding:8px;border-radius:4px;font-size:11.5px;font-weight:800;">Susunan Redaksi</a>
          <a data-nav="/profil" href="{u_prof}" style="text-align:center;background:#ffffff;color:#082567;padding:8px;border-radius:4px;font-size:11.5px;font-weight:800;">Profil Lengkap</a>
        </div>
      </div>

      <div class="desk-card" style="padding:14px;border-top:3px solid #d9141d;">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
          <strong style="font-size:13px;text-transform:uppercase;color:#082567;">✍ Opini &amp; Profil</strong>
          <a data-nav="/kategori/opini" href="{u_opi}" style="font-size:11px;font-weight:800;color:#d9141d;">Semua &rarr;</a>
        </div>
        {op_html}
      </div>

      {side_ad}
    </aside>
  </section>

  {mid_ad}

  <!-- SPLIT DUAL-COLOR MULTIMEDIA STUDIO (BLUE VIDEO + RED PHOTO) -->
  <section class="studio-split">
    <div class="studio-blue">
      <div class="studio-head">
        <h2>🎬 Berita Video &amp; Bumper</h2>
        <a data-nav="/kategori/berita-video" href="{u_vid}" style="color:#f5b700;font-size:11.5px;font-weight:800;">Semua Video &rarr;</a>
      </div>
      <div class="video-cards-grid">{video_cards}</div>
    </div>
    <div class="studio-red">
      <div class="studio-head">
        <h2>📷 Galeri Berita Foto</h2>
        <a data-nav="/kategori/berita-foto" href="{u_foto}" style="color:#fde68a;font-size:11.5px;font-weight:800;">Semua Foto &rarr;</a>
      </div>
      <div class="photo-mosaic">{photo_cards}</div>
    </div>
  </section>

  <!-- 4-COLUMN MEJA REDAKSI NUSANTARA -->
  <section style="margin-top:26px;">
    <div class="section-head red-top">
      <h2 class="section-title"><span class="bar"></span> Meja Redaksi Nusantara — Seluruh Rubrik</h2>
      <a class="section-more" data-nav="/indeks" href="{u_indeks}">Indeks Lengkap &rarr;</a>
    </div>
    <div class="desk4-grid">{desk4_html}</div>
  </section>

  {bot_ad}
</div>"##,
        u_indeks = esc(&app_url("/indeks")),
        wire_html = wire_html,
        lead_slug = esc(&lead.slug),
        lead_href = esc(&app_url(&format!("/berita/{}", lead.slug))),
        lead_img = esc(&resolve_asset(&lead.thumbnail)),
        lead_title = esc(&lead.title),
        lead_cat = esc(&lead.category_name),
        lead_excerpt = esc(&lead.excerpt),
        lead_author = esc(&lead.author_name),
        lead_dt = esc(&format_date_short(&lead.published_at)),
        lead_views = format_views(lead.views),
        dots_html = dots_html,
        matrix_html = matrix_html,
        bumper_src = esc(&resolve_asset(&bumper.video_url)),
        logo_src = esc(&resolve_asset("/images/logo-haimrb.jpg")),
        u_pop = esc(&app_url("/kategori/berita-populer")),
        pop_html = pop_html,
        u_baru = esc(&app_url("/kategori/berita-baru")),
        chips_html = chips_html,
        stream_rows = stream_rows,
        ahu = esc(&state.db.settings.company_ahu),
        npwp = esc(&state.db.settings.company_npwp),
        nib = esc(&state.db.settings.company_nib),
        kbli = esc(&state.db.settings.company_kbli),
        leader = esc(&state.db.settings.leader_name),
        u_red = esc(&app_url("/redaksi")),
        u_prof = esc(&app_url("/profil")),
        u_opi = esc(&app_url("/kategori/opini")),
        op_html = op_html,
        side_ad = side_ad,
        mid_ad = mid_ad,
        u_vid = esc(&app_url("/kategori/berita-video")),
        video_cards = video_cards,
        u_foto = esc(&app_url("/kategori/berita-foto")),
        photo_cards = photo_cards,
        desk4_html = desk4_html,
        bot_ad = bot_ad,
    )
}
