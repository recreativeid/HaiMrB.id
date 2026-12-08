use crate::store::{app_url, esc, local_phone, normalize_whatsapp, resolve_asset, AppState};

pub fn contact_links(state: &AppState) -> String {
    let s = &state.db.settings;
    let mut links = String::new();
    for number in [&s.whatsapp_number, &s.whatsapp_number_2, &s.whatsapp_number_3] {
        let international = normalize_whatsapp(number);
        if international.is_empty() { continue; }
        let label = local_phone(&international);
        links.push_str(&format!(r#"<a class="contact-number" href="https://wa.me/{number}" target="_blank" rel="noopener noreferrer">{label}</a>"#, number = esc(&international), label = esc(&label)));
    }
    links
}

pub fn social_channels(state: &AppState) -> String {
    let s = &state.db.settings;
    let mut channels = String::new();
    for (name, url) in [("YouTube", &s.youtube_url), ("Instagram", &s.instagram_url), ("Facebook", &s.facebook_url), ("TikTok", &s.tiktok_url), ("X", &s.twitter_url)] {
        if url.starts_with("https://") || url.starts_with("http://") {
            channels.push_str(&format!(r#"<a href="{url}" target="_blank" rel="noopener noreferrer">{name} ↗</a>"#, url = esc(url)));
        } else { channels.push_str(&format!(r#"<span>{name}</span>"#)); }
    }
    format!(r#"<div class="profile-socials" aria-label="Platform media sosial">{channels}</div>"#)
}

pub fn render_profile_video(state: &AppState) -> String {
    let s = &state.db.settings;
    let bumper = state.official_bumper_video();
    format!(r#"
<section class="profile-video-card" aria-label="Video profil HAI Mr B.id">
  <div class="profile-video-player"><div class="profile-video-label"><span class="profile-live-dot"></span> VIDEO PROFIL · HAI MR B NEWS</div>
    <video data-profile-video="true" src="{source}" poster="{poster}" controls autoplay muted loop playsinline preload="metadata" aria-label="Video profil Media Multiplatform HAI MR B News"><a href="{source}">Putar video profil HAI Mr B.id</a></video>
  </div>
  <div class="profile-video-copy"><span class="eyebrow">Media Multiplatform</span><h2>HAI Mr B<span>.id</span></h2><p>Dikelola oleh <strong>{company}</strong>.</p><p class="profile-video-intro">Portal berita daerah dan nasional, seni, budaya, serta informasi publik dalam satu jaringan media.</p><div class="profile-leader">Pemimpin Perusahaan / Redaksi <strong>{leader}</strong></div><div class="profile-video-actions"><a class="btn-primary" data-nav="/profil" href="{profile}">Profil &amp; Legalitas →</a><button type="button" class="btn-outline" data-action="open-bumper">Perbesar Video ↗</button></div><small>Video diputar tanpa suara. Aktifkan suara melalui kontrol pemutar.</small></div>
</section>"#,
        source = esc(&resolve_asset(&bumper.video_url)), poster = esc(&resolve_asset(&bumper.thumbnail)),
        company = esc(&s.company_name), leader = esc(&s.leader_name), profile = esc(&app_url("/profil")))
}
