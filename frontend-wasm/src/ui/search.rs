use crate::store::{esc, AppState};
use crate::ui::layout::render_article_card_grid;

pub fn render_search(state: &AppState, q: &str, cat: &str) -> String {
    let ql = q.trim().to_lowercase();
    let results: Vec<_> = state
        .published_articles()
        .into_iter()
        .filter(|a| {
            let cat_ok = cat.is_empty() || cat == "all" || a.category_slug == cat;
            let q_ok = ql.is_empty()
                || a.title.to_lowercase().contains(&ql)
                || a.excerpt.to_lowercase().contains(&ql)
                || a.content.to_lowercase().contains(&ql)
                || a.tags.iter().any(|t| t.to_lowercase().contains(&ql));
            cat_ok && q_ok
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

    let mut cards = String::new();
    for art in &results {
        cards.push_str(&render_article_card_grid(state, art));
    }
    if cards.is_empty() {
        cards = r#"<div class="desk-card" style="padding:36px;text-align:center;color:#64748b;">Tidak ada berita yang cocok dengan kata kunci tersebut.</div>"#.to_string();
    }

    format!(
        r#"
<div class="container main-wrap">
  <div class="desk-card" style="padding:20px;border-top:4px solid #c8102e;margin-bottom:20px;">
    <h1 style="margin:0 0 12px;font-size:20px;color:#0f172a;">🔍 Pencarian Berita HAI Mr B.id</h1>
    <form data-form="page-search" style="display:flex;flex-wrap:wrap;gap:10px;">
      <input type="text" id="pg-search-q" class="form-input" style="flex:1;min-width:220px;" value="{q}" placeholder="Masukkan kata kunci peristiwa, tokoh, atau daerah..." />
      <select id="pg-search-cat" class="form-select" style="width:190px;">{cat_opts}</select>
      <button type="submit" class="btn-primary">Cari Berita</button>
    </form>
    <div style="font-size:12px;color:#64748b;margin-top:10px;">
      Menampilkan <strong style="color:#0f172a;">{count}</strong> hasil berita.
    </div>
  </div>
  <div class="cards-grid-3">{cards}</div>
</div>"#,
        q = esc(q),
        cat_opts = cat_opts,
        count = results.len(),
        cards = cards,
    )
}
