use crate::store::{app_url, esc, format_date_short, format_time_wib, format_views, resolve_asset, AppState};
use crate::ui::layout::render_ad_slot;

pub fn render_article(state: &AppState, slug: &str) -> String {
    let Some(art) = state
        .db
        .articles
        .iter()
        .find(|a| a.slug == slug)
        .cloned()
    else {
        return format!(
            r#"
<div class="container main-wrap">
  <div class="desk-card" style="padding:40px;text-align:center;">
    <h2>Berita Tidak Ditemukan</h2>
    <p style="color:#64748b;">Artikel mungkin telah dipindahkan atau dihapus oleh redaksi.</p>
    <a class="btn-primary" data-nav="/" href="{home}">&larr; Kembali ke Beranda</a>
  </div>
</div>"#,
            home = esc(&app_url("/")),
        );
    };

    let saved = state.is_bookmarked(&art.slug);
    let comments: Vec<_> = state
        .db
        .comments
        .iter()
        .filter(|c| (c.article_slug == art.slug || c.article_id == art.id) && c.is_approved)
        .collect();

    let mut cm_html = String::new();
    for cm in &comments {
        cm_html.push_str(&format!(
            r#"
<div style="border:1px solid #d8e0ee;border-left:3px solid #0b3c9d;border-radius:4px;padding:12px;margin-bottom:10px;background:#f8fafc;">
  <div style="display:flex;justify-content:space-between;font-size:12px;margin-bottom:4px;">
    <strong style="color:#082567;">{name}</strong>
    <span style="color:#64748b;font-size:11px;">{dt}</span>
  </div>
  <p style="margin:0;font-size:13px;color:#334155;">{txt}</p>
</div>"#,
            name = esc(&cm.name),
            dt = esc(&format_date_short(&cm.created_at)),
            txt = esc(&cm.comment),
        ));
    }
    if cm_html.is_empty() {
        cm_html = r#"<p style="font-size:12px;color:#64748b;text-align:center;">Belum ada komentar. Jadilah yang pertama menanggapi berita ini.</p>"#.to_string();
    }

    let mut tags_html = String::new();
    for t in &art.tags {
        let qhref = app_url(&format!("/cari?q={}", t));
        tags_html.push_str(&format!(
            r#"<a data-nav="/cari?q={t}" href="{href}" style="background:#edf3ff;color:#082567;padding:4px 10px;border-radius:4px;font-size:11px;font-weight:800;border:1px solid #bfdbfe;">#{t}</a>"#,
            t = esc(t),
            href = esc(&qhref),
        ));
    }

    let related: Vec<_> = state
        .published_articles()
        .into_iter()
        .filter(|a| a.category_slug == art.category_slug && a.id != art.id)
        .take(4)
        .collect();
    let mut rel_html = String::new();
    for r in related {
        rel_html.push_str(&format!(
            r#"<a class="desk-col-item" data-nav="/berita/{slug}" href="{href}">{title}</a>"#,
            slug = esc(&r.slug),
            href = esc(&app_url(&format!("/berita/{}", r.slug))),
            title = esc(&r.title),
        ));
    }

    let popular = state.popular_articles(5);
    let mut pop_html = String::new();
    for (i, p) in popular.iter().enumerate() {
        pop_html.push_str(&format!(
            r#"<div class="pop-item"><div class="pop-num">0{rank}</div><div><a class="pop-title" data-nav="/berita/{slug}" href="{href}">{t}</a><div class="pop-meta">{cat} &bull; {v} dibaca</div></div></div>"#,
            rank = i + 1,
            slug = esc(&p.slug),
            href = esc(&app_url(&format!("/berita/{}", p.slug))),
            t = esc(&p.title),
            cat = esc(&p.category_name),
            v = format_views(p.views),
        ));
    }

    let body_html = if art.content.contains('<') {
        art.content.clone()
    } else {
        art.content
            .split("\n\n")
            .map(|p| format!("<p>{}</p>", esc(p)))
            .collect::<Vec<_>>()
            .join("")
    };

    let side_ad = render_ad_slot(state, "sidebar");
    let mid_ad = render_ad_slot(state, "article_middle");

    format!(
        r##"
<div class="container main-wrap">
  <div class="article-detail-layout">
    <article class="article-paper">
      <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;font-size:12px;">
        <div>
          <a data-nav="/" href="{home}" style="color:#64748b;font-weight:700;">Beranda</a> /
          <a data-nav="/kategori/{cslug}" href="{chref}" class="badge-red" style="display:inline-block;">{cname}</a>
        </div>
        <div style="display:flex;gap:4px;">
          <button type="button" class="btn-sm-blue" data-action="font-dec">A-</button>
          <button type="button" class="btn-sm-blue" data-action="font-inc">A+</button>
        </div>
      </div>

      <h1 class="article-headline">{title}</h1>

      <div style="display:flex;flex-wrap:wrap;gap:12px;font-size:12px;color:#475569;padding-bottom:12px;border-bottom:1px solid #e2e8f0;">
        <span>🗓 {dt} ({wib})</span>
        <span style="color:#d9141d;font-weight:800;">⏱ {rt}</span>
        <span>👁 {views} dibaca</span>
      </div>

      <div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;padding:12px 0;border-bottom:1px solid #e2e8f0;margin-bottom:16px;">
        <div style="font-size:12px;">
          <strong style="color:#082567;display:block;">{author}</strong>
          <span style="color:#64748b;">Redaksi HAI Mr B.id ({role}) {ed}</span>
        </div>
        <div style="display:flex;gap:6px;flex-wrap:wrap;">
          <button type="button" class="bookmark-btn {bm_cls}" data-bookmark="{slug}">🔖 {bm_txt}</button>
          <button type="button" class="btn-sm-blue" data-action="share-wa" data-title="{title}">WhatsApp</button>
          <button type="button" class="btn-sm-red" data-action="copy-link">Salin Link</button>
        </div>
      </div>

      <figure style="margin:0 0 18px;">
        <img src="{thumb}" alt="{title}" style="width:100%;aspect-ratio:16/10;object-fit:cover;border-radius:6px;" />
        <figcaption style="font-size:11.5px;color:#64748b;font-style:italic;margin-top:6px;">{cap}</figcaption>
      </figure>

      <div class="article-prose" style="font-size:{fsize}px;">{body_html}</div>

      {mid_ad}

      <div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center;margin-top:20px;padding-top:14px;border-top:1px solid #e2e8f0;">
        <strong style="font-size:11px;color:#64748b;text-transform:uppercase;">Tag:</strong>
        {tags_html}
      </div>

      <section style="margin-top:26px;padding-top:20px;border-top:2px solid #0b3c9d;">
        <h3 style="margin:0 0 12px;color:#082567;font-size:15px;text-transform:uppercase;">💬 Komentar Pembaca ({cm_count})</h3>
        <form data-form="comment" data-slug="{slug}" style="background:#f2f5fa;padding:14px;border-radius:6px;border:1px solid #d8e0ee;margin-bottom:16px;">
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:10px;">
            <input type="text" id="cm-name" class="form-input" required placeholder="Nama Anda *" />
            <input type="email" id="cm-email" class="form-input" placeholder="Email (opsional)" />
          </div>
          <textarea id="cm-text" class="form-textarea" rows="3" required placeholder="Tulis komentar yang santun dan konstruktif..."></textarea>
          <div style="margin-top:10px;text-align:right;">
            <button type="submit" class="btn-primary">Kirim Komentar</button>
          </div>
        </form>
        {cm_html}
      </section>
    </article>

    <aside style="display:flex;flex-direction:column;gap:16px;">
      {side_ad}
      <div class="desk-card">
        <div class="desk-card-head"><span>🔥 Berita Populer</span></div>
        <div class="pop-list">{pop_html}</div>
      </div>
      <div class="desk-card" style="padding:14px;border-top:3px solid #d9141d;">
        <strong style="font-size:13px;text-transform:uppercase;color:#082567;display:block;margin-bottom:8px;">Berita Terkait</strong>
        {rel_html}
      </div>
    </aside>
  </div>
</div>"##,
        home = esc(&app_url("/")),
        cslug = esc(&art.category_slug),
        chref = esc(&app_url(&format!("/kategori/{}", art.category_slug))),
        cname = esc(&art.category_name),
        title = esc(&art.title),
        dt = esc(&format_date_short(&art.published_at)),
        wib = esc(&format_time_wib(&art.published_at)),
        rt = esc(&art.read_time),
        views = format_views(art.views),
        author = esc(&art.author_name),
        role = esc(&art.author_role),
        ed = if art.editor_name.is_empty() {
            String::new()
        } else {
            format!("• Editor: {}", esc(&art.editor_name))
        },
        bm_cls = if saved { "saved" } else { "" },
        bm_txt = if saved { "Tersimpan" } else { "Simpan" },
        slug = esc(&art.slug),
        thumb = esc(&resolve_asset(&art.thumbnail)),
        cap = esc(&art.caption),
        fsize = state.article_font_px,
        body_html = body_html,
        mid_ad = mid_ad,
        tags_html = tags_html,
        cm_count = comments.len(),
        cm_html = cm_html,
        side_ad = side_ad,
        pop_html = pop_html,
        rel_html = rel_html,
    )
}
