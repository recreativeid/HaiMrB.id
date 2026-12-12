use crate::models::{Article, LiveStream};
use crate::store::{app_url, esc, extract_youtube_id, format_date_short, format_views, now_local_iso, resolve_asset, youtube_thumbnail, AppState};
use crate::ui::icons::icon;
use crate::ui::layout::render_ad_slot;
use crate::ui::profile::render_profile_video;

fn heading(title: &str, path: &str) -> String {
    format!(r#"<div class="section-head"><h2 class="section-title"><span class="bar"></span>{title}</h2><a class="section-more" data-nav="{path}" href="{href}">Lihat Semua →</a></div>"#, href = esc(&app_url(path)))
}

fn news_row(state: &AppState, art: &Article, rank: Option<usize>) -> String {
    let rank_html = rank.map(|n| format!(r#"<span class="popular-rank">{n:02}</span>"#)).unwrap_or_default();
    let saved = state.is_bookmarked(&art.slug);
    format!(r#"<article class="news-row {class}">{rank_html}<a class="news-row-image" data-nav="/berita/{slug}" href="{href}"><img src="{image}" alt="{title}" loading="lazy" /></a><div class="news-row-content"><span class="news-row-category">{category}</span><h3><a data-nav="/berita/{slug}" href="{href}">{title}</a></h3><div class="news-row-meta"><time>{date}</time><span>• {views} dibaca</span></div></div>{bookmark}</article>"#,
        class = if rank.is_some() { "popular-row" } else { "latest-row" },
        slug = esc(&art.slug), href = esc(&app_url(&format!("/berita/{}", art.slug))),
        image = esc(&resolve_asset(&art.thumbnail)), title = esc(&art.title), category = esc(&art.category_name),
        date = esc(&format_date_short(&art.published_at)), views = format_views(art.views),
        bookmark = if rank.is_none() { format!(r#"<button type="button" class="news-save {active}" data-bookmark="{slug}" aria-label="{label}">{icon}</button>"#,
            active = if saved { "saved" } else { "" }, slug = esc(&art.slug),
            label = if saved { "Hapus dari simpanan" } else { "Simpan berita" }, icon = icon("bookmark")) } else { String::new() },
    )
}

fn feature_card(art: &Article) -> String {
    format!(r#"<article class="media-card"><a class="category-cover" data-nav="/berita/{slug}" href="{href}"><img src="{image}" alt="{title}" loading="lazy" /></a><div class="media-card-body"><span class="eyebrow">{category}</span><h3><a data-nav="/berita/{slug}" href="{href}">{title}</a></h3><p>{excerpt}</p><div class="news-row-meta">{date}</div></div></article>"#,
        slug = esc(&art.slug), href = esc(&app_url(&format!("/berita/{}", art.slug))), image = esc(&resolve_asset(&art.thumbnail)),
        title = esc(&art.title), category = esc(&art.category_name), excerpt = esc(&art.excerpt), date = esc(&format_date_short(&art.published_at)))
}

fn render_live_stream_box(state: &AppState) -> String {
    let now = now_local_iso();
    let is_live_now = |s: &&LiveStream| {
        s.status == "live" || (s.status == "scheduled" && !s.scheduled_at.is_empty() && s.scheduled_at <= now)
    };
    let chosen = state.db.live_streams.iter().find(is_live_now)
        .or_else(|| state.db.live_streams.iter().find(|s| s.status == "scheduled"))
        .or_else(|| state.db.live_streams.iter().find(|s| s.status == "replay"));

    let body = match chosen {
        Some(stream) => {
            let yt_id = if stream.youtube_id.is_empty() { extract_youtube_id(&stream.youtube_url) } else { stream.youtube_id.clone() };
            let thumb = if stream.thumbnail.is_empty() { youtube_thumbnail(&yt_id) } else { stream.thumbnail.clone() };
            let live_active = is_live_now(&stream);
            let is_replay = stream.status == "replay";
            let (badge_cls, badge_txt) = if live_active {
                ("live-badge-on", "● LIVE SEKARANG")
            } else if is_replay {
                ("live-badge-replay", "SIARAN ULANG")
            } else {
                ("live-badge-sched", "TERJADWAL")
            };
            let media = if (live_active || is_replay) && !yt_id.is_empty() {
                format!(
                    r#"<div class="live-player-wrap"><iframe src="https://www.youtube.com/embed/{id}?rel=0" title="{title}" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture" allowfullscreen loading="lazy"></iframe></div>"#,
                    id = esc(&yt_id), title = esc(&stream.title)
                )
            } else if !thumb.is_empty() {
                format!(
                    r#"<div class="live-thumb-wrap"><img src="{thumb}" alt="{title}" loading="lazy"/><div class="live-thumb-overlay"><span class="live-play-pill">{play} Nantikan Siaran</span></div></div>"#,
                    thumb = esc(&thumb), title = esc(&stream.title), play = icon("video")
                )
            } else {
                String::new()
            };
            let sched_info = if !stream.scheduled_at.is_empty() {
                format!(r#"<span class="live-sched-time">Jadwal: {}</span>"#, esc(&stream.scheduled_at.replace('T', " ")))
            } else {
                String::new()
            };
            let desc_html = if !stream.description.is_empty() {
                format!(r#"<p class="live-desc">{}</p>"#, esc(&stream.description))
            } else {
                String::new()
            };
            format!(
                r#"{media}<div class="live-meta-bar"><div class="live-meta-top"><span class="live-badge {badge_cls}">{badge_txt}</span>{sched_info}</div><h3 class="live-title">{title}</h3>{desc_html}</div>"#,
                title = esc(&stream.title)
            )
        }
        None => format!(
            r#"<div class="live-empty-box"><div class="live-empty-icon">{vid}</div><div><span class="live-badge live-badge-off">OFFLINE</span><h3>Layar Live Streaming &amp; Podcast</h3><p>Belum ada jadwal siaran langsung yang ditautkan saat ini. Nantikan podcast dan liputan langsung HAI Mr B.id.</p></div></div>"#,
            vid = icon("video")
        ),
    };

    format!(
        r#"<section class="desk-card home-live-box" aria-label="Live Streaming dan Podcast"><div class="section-head"><h2 class="section-title"><span class="bar"></span>Live Streaming &amp; Podcast</h2><a class="section-more" data-nav="/kategori/berita-video" href="{vid_url}">Kanal Video →</a></div>{body}</section>"#,
        vid_url = esc(&app_url("/kategori/berita-video"))
    )
}

pub fn render_home(state: &AppState) -> String {
    let all = state.published_articles();
    if all.is_empty() {
        return format!(r#"<div class="container main-wrap home-page">{video}<div class="desk-card portal-empty"><h1>HAI Mr B.id</h1><p>Berita terbaru akan hadir di sini. Kunjungi kembali untuk mengikuti informasi dari redaksi kami.</p><a class="btn-outline" data-nav="/profil" href="{profile}">Tentang Kami →</a></div></div>"#,
            video = render_profile_video(state), profile = esc(&app_url("/profil")));
    }
    let slides = state.hero_slides();
    let index = if slides.is_empty() { 0 } else { state.hero_index % slides.len() };
    let lead = slides.get(index).unwrap_or(&all[0]);
    let mut dots = String::new();
    for i in 0..slides.len() {
        dots.push_str(&format!(r#"<button type="button" class="hero-dot {active}" data-hero-idx="{i}" aria-label="Headline {number}" aria-pressed="{pressed}"></button>"#,
            active = if i == index { "active" } else { "" }, number = i + 1, pressed = i == index));
    }
    let mut popular_rows = String::new();
    for (i, art) in state.popular_articles(6).iter().filter(|a| a.id != lead.id).take(5).enumerate() {
        popular_rows.push_str(&news_row(state, art, Some(i + 1)));
    }
    if popular_rows.is_empty() { popular_rows = news_row(state, lead, Some(1)); }
    let mut filters = String::new();
    for (slug, label) in [("all", "Semua"), ("daerah", "Daerah"), ("nasional", "Nasional"), ("hukum", "Hukum"),
        ("politik", "Politik"), ("ekonomi", "Ekonomi"), ("budaya", "Budaya"), ("olahraga", "Olahraga")] {
        filters.push_str(&format!(r#"<button type="button" class="chip-btn {active}" data-home-filter="{slug}" aria-pressed="{pressed}">{label}</button>"#,
            active = if state.active_filter == slug { "active" } else { "" }, pressed = state.active_filter == slug));
    }
    let mut latest_rows = String::new();
    for art in all.iter().filter(|a| state.active_filter == "all" || a.category_slug == state.active_filter).take(10) {
        latest_rows.push_str(&news_row(state, art, None));
    }
    if latest_rows.is_empty() { latest_rows = r#"<p class="empty-state">Belum ada berita pada rubrik ini.</p>"#.into(); }
    let editorial = all.iter().find(|a| a.category_slug == "opini" || a.category_slug == "profil").unwrap_or(lead);
    let mut video_cards = String::new();
    for vid in state.db.videos.iter().filter(|v| v.is_active).take(2) {
        let image = if vid.youtube_id.is_empty() { resolve_asset(&vid.thumbnail) } else { format!("https://img.youtube.com/vi/{}/hqdefault.jpg", vid.youtube_id) };
        video_cards.push_str(&format!(r#"<button type="button" class="media-video" data-video-id="{id}"><span class="media-video-image"><img src="{image}" alt="{title}" loading="lazy"/><span class="play-circle">▶</span><span class="video-duration">{duration}</span></span><span class="media-card-body"><strong>{title}</strong><span class="news-row-meta">{category}</span></span></button>"#,
            id = vid.id, title = esc(&vid.title), category = esc(&vid.category_name), duration = esc(&vid.duration)));
    }
    if video_cards.is_empty() { video_cards = r#"<div class="media-card empty-state">Belum ada video tersedia.</div>"#.into(); }
    let mut photo_cards = String::new();
    for art in all.iter().filter(|a| a.category_slug == "berita-foto").take(2) {
        photo_cards.push_str(&format!(r#"<button type="button" class="media-photo" data-photo-slug="{slug}"><img src="{image}" alt="{title}" loading="lazy"/><span class="photo-caption"><span class="photo-label">{icon} BERITA FOTO</span><strong>{title}</strong></span></button>"#,
            slug = esc(&art.slug), image = esc(&resolve_asset(&art.thumbnail)), title = esc(&art.title), icon = icon("image")));
    }
    if photo_cards.is_empty() { photo_cards = r#"<div class="media-card empty-state">Liputan foto akan hadir di sini.</div>"#.into(); }
    let mut category_blocks = String::new();
    for slug in ["daerah", "nasional", "hukum", "ekonomi", "seni", "budaya", "pendidikan", "olahraga"] {
        let articles: Vec<_> = all.iter().filter(|a| a.category_slug == slug).take(3).collect();
        if let Some(first) = articles.first() {
            let mut links = String::new();
            for extra in articles.iter().skip(1) {
                links.push_str(&format!(r#"<a class="category-story" data-nav="/berita/{slug}" href="{href}">{title}</a>"#,
                    slug = esc(&extra.slug), href = esc(&app_url(&format!("/berita/{}", extra.slug))), title = esc(&extra.title)));
            }
            category_blocks.push_str(&format!(r#"<section class="category-block">{heading}{card}<div class="category-links">{links}</div></section>"#,
                heading = heading(&esc(&first.category_name), &format!("/kategori/{}", slug)), card = feature_card(first)));
        }
    }
    format!(r#"
<div class="container main-wrap home-page">
  <section class="newsroom-hero-2col" aria-label="Berita utama">
    <div class="hero-main-col" style="display:flex;flex-direction:column;gap:18px;min-width:0;">
      <article class="jp-hero-card"><a class="jp-hero-link" data-nav="/berita/{slug}" href="{href}"><img src="{image}" alt="{title}" fetchpriority="high"/><div class="jp-hero-grad"></div><div class="jp-hero-content"><span class="badge-red">{category}</span><h1 class="jp-hero-title">{title}</h1><p class="jp-hero-excerpt">{excerpt}</p><div class="jp-hero-meta">{date} <span>•</span> {read_time}</div></div></a><div class="jp-hero-dots">{dots}</div><button type="button" class="hero-arrow hero-prev" data-action="hero-prev" aria-label="Headline sebelumnya">‹</button><button type="button" class="hero-arrow hero-next" data-action="hero-next" aria-label="Headline selanjutnya">›</button></article>
      {live_box}
    </div>
    <aside class="home-side-rail" style="display:flex;flex-direction:column;gap:18px;">{profile_video}<section class="home-popular">{popular_heading}<div class="popular-news-list">{popular_rows}</div></section></aside>
  </section>
  <section class="home-latest">{latest_heading}<div class="chip-row">{filters}</div><div class="latest-news-grid">{latest_rows}</div><div class="news-more"><a class="btn-outline" data-nav="/kategori/berita-baru" href="{latest_url}">Lihat Semua Berita Terbaru →</a></div></section>
  {middle_ad}
  <section class="home-media-grid"><section>{editorial_heading}{editorial_card}</section><section>{video_heading}<div class="media-stack">{video_cards}</div></section><section>{photo_heading}<div class="media-stack">{photo_cards}</div></section></section>
  <nav class="mobile-feature-links" aria-label="Rubrik khusus"><a data-nav="/kategori/berita-foto" href="{photos_url}">{photo_icon}<strong>Berita Foto</strong><span>Lensa Peristiwa →</span></a><a data-nav="/kategori/berita-video" href="{videos_url}">{video_icon}<strong>Berita Video</strong><span>Tonton Liputan →</span></a><a data-nav="/kategori/opini" href="{editorial_url}">{news_icon}<strong>Editorial</strong><span>Sudut Pandang →</span></a></nav>
  <div class="home-category-grid">{category_blocks}</div>{bottom_ad}
</div>"#,
        profile_video = render_profile_video(state),
        live_box = render_live_stream_box(state),
        slug = esc(&lead.slug), href = esc(&app_url(&format!("/berita/{}", lead.slug))), image = esc(&resolve_asset(&lead.thumbnail)),
        title = esc(&lead.title), category = esc(&lead.category_name), excerpt = esc(&lead.excerpt), date = esc(&format_date_short(&lead.published_at)), read_time = esc(&lead.read_time),
        popular_heading = heading("Terpopuler", "/kategori/berita-populer"), latest_heading = heading("Berita Terbaru", "/kategori/berita-baru"),
        editorial_heading = heading("Editorial", "/kategori/opini"), editorial_card = feature_card(editorial),
        video_heading = heading("Berita Video", "/kategori/berita-video"), photo_heading = heading("Berita Foto", "/kategori/berita-foto"),
        photos_url = esc(&app_url("/kategori/berita-foto")), videos_url = esc(&app_url("/kategori/berita-video")), editorial_url = esc(&app_url("/kategori/opini")),
        photo_icon = icon("image"), video_icon = icon("video"), news_icon = icon("news"),
        latest_url = esc(&app_url("/kategori/berita-baru")), middle_ad = render_ad_slot(state, "home_middle"), bottom_ad = render_ad_slot(state, "home_bottom"),
    )
}
