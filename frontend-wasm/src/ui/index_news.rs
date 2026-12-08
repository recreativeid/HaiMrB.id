use crate::store::{app_url, esc, format_date_short, format_time_wib, format_views, resolve_asset, AppState};

pub fn render_index_news(state: &AppState, cat: &str, q: &str, date: &str) -> String {
    let ql = q.trim().to_lowercase();
    let list: Vec<_> = state
        .published_articles()
        .into_iter()
        .filter(|a| {
            let cat_ok = cat.is_empty() || cat == "all" || a.category_slug == cat;
            let q_ok = ql.is_empty()
                || a.title.to_lowercase().contains(&ql)
                || a.author_name.to_lowercase().contains(&ql);
            let date_ok = date.is_empty() || a.published_at.starts_with(date);
            cat_ok && q_ok && date_ok
        })
        .collect();

    let mut cat_opts = String::from(r#"<option value="all">Semua Rubrik</option>"#);
    for c in &state.db.categories {
        let sel = if c.slug == cat { "selected" } else { "" };
        cat_opts.push_str(&format!(
            r#"<option value="{slug}" {sel}>{name}</option>"#,
            slug = esc(&c.slug),
            sel = sel,
            name = esc(&c.name),
        ));
    }

    let mut rows = String::new();
    for art in &list {
        rows.push_str(&format!(
            r#"
<article class="feed-row">
  <a class="feed-thumb" data-nav="/berita/{slug}" href="{href}">
    <img src="{img}" alt="{title}" />
  </a>
  <div class="feed-body">
    <div>
      <div class="feed-cat-row">
        <span class="feed-cat">{cat} &bull; {wib} &bull; {dt}</span>
      </div>
      <a data-nav="/berita/{slug}" href="{href}"><h3 class="feed-title">{title}</h3></a>
      <p class="feed-excerpt">{excerpt}</p>
    </div>
    <div class="feed-meta">
      <span>Wartawan: <strong>{author}</strong></span>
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
            wib = esc(&format_time_wib(&art.published_at)),
            dt = esc(&format_date_short(&art.published_at)),
            excerpt = esc(&art.excerpt),
            author = esc(&art.author_name),
            views = format_views(art.views),
        ));
    }
    if rows.is_empty() {
        rows = r#"<div style="padding:32px;text-align:center;color:#64748b;">Tidak ada berita untuk filter tersebut.</div>"#.to_string();
    }

    format!(
        r#"
<div class="container main-wrap">
  <div class="page-banner">
    <div style="font-size:11px;font-weight:900;color:#e2e8f0;text-transform:uppercase;">Arsip Publikasi HAI Mr B.id</div>
    <h1>INDEKS BERITA ({count} Artikel)</h1>
    <p style="margin:0;font-size:13px;color:#dbeafe;">Telusuri seluruh arsip berita terbit berdasarkan tanggal, rubrikasi, dan kata kunci.</p>
  </div>

  <div class="desk-card" style="padding:16px;margin-bottom:18px;">
    <form data-form="index-filter" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:10px;align-items:end;">
      <div>
        <label style="font-size:11px;font-weight:800;display:block;margin-bottom:4px;">Tanggal Terbit</label>
        <input type="date" id="idx-date" class="form-input" value="{date}" />
      </div>
      <div>
        <label style="font-size:11px;font-weight:800;display:block;margin-bottom:4px;">Rubrik Berita</label>
        <select id="idx-cat" class="form-select">{cat_opts}</select>
      </div>
      <div>
        <label style="font-size:11px;font-weight:800;display:block;margin-bottom:4px;">Kata Kunci / Wartawan</label>
        <input type="text" id="idx-q" class="form-input" value="{q}" placeholder="Filter judul atau reporter..." />
      </div>
      <div style="display:flex;gap:8px;">
        <button type="submit" class="btn-primary" style="flex:1;">Terapkan</button>
        <a data-nav="/indeks" href="{u_idx}" class="btn-danger" style="text-align:center;">Reset</a>
      </div>
    </form>
  </div>

  <div class="feed-list">{rows}</div>
</div>"#,
        count = list.len(),
        date = esc(date),
        cat_opts = cat_opts,
        q = esc(q),
        u_idx = esc(&app_url("/indeks")),
        rows = rows,
    )
}
