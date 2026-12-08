use crate::store::{app_url, esc, resolve_asset, AppState};
use crate::ui::layout::{render_ad_slot, render_article_card_grid};

pub fn render_category(state: &AppState, slug: &str) -> String {
    let s = slug.to_lowercase();
    let is_video = s == "berita-video" || s == "video";
    let is_popular = s == "berita-populer" || s == "terpopuler";

    let (title, desc) = match s.as_str() {
        "breaking-news" => (
            "Breaking News".to_string(),
            "Laporan cepat dan peristiwa mendesak paling aktual dari redaksi HAI Mr B.id.".to_string(),
        ),
        "berita-baru" | "terbaru" => (
            "Berita Baru".to_string(),
            "Arsip kronologis berita terbaru PT. Haji Abdullah Iman Cirebon (HAI MR B News).".to_string(),
        ),
        "berita-populer" | "terpopuler" => (
            "Berita Populer".to_string(),
            "Daftar berita paling banyak dibaca dan menjadi sorotan publik di HAI Mr B.id.".to_string(),
        ),
        "berita-foto" | "foto" => (
            "Berita Foto".to_string(),
            "Galeri visual jurnalisme foto peristiwa daerah dan nasional HAI MR B News.".to_string(),
        ),
        "berita-video" | "video" => (
            "Berita Video".to_string(),
            "Tayangan Video Bumper Official serta liputan audio-visual multiplatform HAI MR B News.".to_string(),
        ),
        _ => {
            if let Some(cat) = state.db.categories.iter().find(|c| c.slug == s) {
                (cat.name.clone(), cat.description.clone())
            } else {
                (s.replace('-', " ").to_uppercase(), format!("Kumpulan liputan kanal {} HAI Mr B.id.", s))
            }
        }
    };

    let all = state.filter_category_articles(&s, &state.category_sort);
    let per_page = 12usize;
    let total = all.len();
    let total_pages = std::cmp::max(1, (total + per_page - 1) / per_page);
    let page = std::cmp::min(std::cmp::max(1, state.category_page), total_pages);
    let start = (page - 1) * per_page;
    let paged = all.into_iter().skip(start).take(per_page);

    let sort_buttons = if !is_popular {
        format!(
            r#"<div style="display:flex;gap:8px;">
  <button type="button" data-cat-sort="latest" class="{c1}">🕒 Terbaru</button>
  <button type="button" data-cat-sort="popular" class="{c2}">🔥 Terpopuler</button>
</div>"#,
            c1 = if state.category_sort == "latest" { "btn-sm-red" } else { "btn-sm-blue" },
            c2 = if state.category_sort == "popular" { "btn-sm-red" } else { "btn-sm-blue" },
        )
    } else {
        String::new()
    };

    let mut video_grid = String::new();
    if is_video && !state.db.videos.is_empty() {
        let mut tiles = String::new();
        for vid in &state.db.videos {
            let thumb = if !vid.youtube_id.is_empty() {
                format!("https://img.youtube.com/vi/{}/hqdefault.jpg", vid.youtube_id)
            } else {
                resolve_asset(if vid.thumbnail.is_empty() {
                    "/images/logo-haimrb.jpg"
                } else {
                    &vid.thumbnail
                })
            };
            tiles.push_str(&format!(
                r#"
<button type="button" class="desk-card" style="text-align:left;cursor:pointer;padding:0;border-top:3px solid #c8102e;" data-video-id="{id}">
  <div class="video-tile-thumb">
    <img src="{thumb}" alt="{t}" />
    <div class="play-overlay"><span class="play-circle">▶</span></div>
  </div>
  <div style="padding:12px;">
    <span class="badge-blue" style="display:inline-block;margin-bottom:5px;">{badge}</span>
    <div style="font-size:13.5px;font-weight:800;color:#0f172a;">{t}</div>
    <p style="font-size:11.5px;color:#64748b;margin:5px 0 0;">{cap}</p>
  </div>
</button>"#,
                id = vid.id,
                thumb = esc(&thumb),
                t = esc(&vid.title),
                badge = if vid.is_official_bumper {
                    "Official Bumper MP4"
                } else {
                    &vid.category_name
                },
                cap = esc(&vid.caption),
            ));
        }
        video_grid = format!(
            r#"<div style="margin-bottom:24px;">
  <div class="section-head red-top"><h2 class="section-title"><span class="bar"></span> Tayangan Multiplatform &amp; Video Bumper Official</h2></div>
  <div class="cards-grid-3">{tiles}</div>
</div>"#,
            tiles = tiles
        );
    }

    let mut cards = String::new();
    for art in paged {
        cards.push_str(&render_article_card_grid(state, &art));
    }
    if cards.is_empty() && !is_video {
        cards = format!(
            r#"<div class="desk-card" style="padding:36px;text-align:center;">Belum ada berita di rubrik ini. <a data-nav="/" href="{home}" style="color:#c8102e;font-weight:800;">Kembali ke Beranda</a></div>"#,
            home = esc(&app_url("/"))
        );
    }

    let pagination = if total_pages > 1 {
        format!(
            r#"<div style="display:flex;justify-content:center;gap:10px;margin-top:20px;">
  <button type="button" class="btn-sm-blue" data-cat-page="{prev}" {p_dis}>&lsaquo; Sebelumnya</button>
  <span style="padding:5px 12px;font-size:12px;font-weight:800;background:#fff;border:1px solid #e2e8f0;border-radius:4px;">Halaman {page} / {tp}</span>
  <button type="button" class="btn-sm-blue" data-cat-page="{next}" {n_dis}>Selanjutnya &rsaquo;</button>
</div>"#,
            prev = page.saturating_sub(1),
            p_dis = if page <= 1 { "disabled" } else { "" },
            page = page,
            tp = total_pages,
            next = std::cmp::min(total_pages, page + 1),
            n_dis = if page >= total_pages { "disabled" } else { "" },
        )
    } else {
        String::new()
    };

    let bot_ad = render_ad_slot(state, "home_bottom");

    format!(
        r#"
<div class="container main-wrap">
  <div class="page-banner">
    <div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:flex-end;gap:12px;">
      <div>
        <div style="font-size:11px;font-weight:900;color:#e2e8f0;text-transform:uppercase;letter-spacing:0.08em;">
          Kanal HAI Mr B.id &bull; {total} Berita
        </div>
        <h1>{title}</h1>
        <p style="margin:0;font-size:13px;color:#dbeafe;max-width:680px;">{desc}</p>
      </div>
      {sort_buttons}
    </div>
  </div>
  {video_grid}
  <div class="cards-grid-3">{cards}</div>
  {pagination}
  {bot_ad}
</div>"#,
        total = total,
        title = esc(&title),
        desc = esc(&desc),
        sort_buttons = sort_buttons,
        video_grid = video_grid,
        cards = cards,
        pagination = pagination,
        bot_ad = bot_ad,
    )
}
