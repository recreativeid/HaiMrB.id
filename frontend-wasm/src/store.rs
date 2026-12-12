use crate::models::{
    Ad, AdminUser, Article, BookmarkItem, Category, Comment, EditorialMember, SeedDatabase,
    SessionUser, Video,
};
use crate::router::Route;
use js_sys::Date;

const SEED_JSON: &str = include_str!("../../data/seedData.json");
const STORE_KEY: &str = "haimrb_live_store_v2";
const PROFILE_REVISION_KEY: &str = "haimrb_profile_revision";
const PROFILE_REVISION: &str = "20261208-order-profile-v1";
const BOOKMARKS_KEY: &str = "haimrb_bookmarks";
const TOKEN_KEY: &str = "haimrb_token";
const EXPIRES_KEY: &str = "haimrb_expires_at";
const USER_KEY: &str = "haimrb_user";
const SESSION_MS: f64 = 20.0 * 60.0 * 1000.0;

#[derive(Clone)]
pub struct Toast {
    pub msg: String,
    pub is_error: bool,
}

pub struct AppState {
    pub db: SeedDatabase,
    pub bookmarks: Vec<BookmarkItem>,
    pub user: Option<SessionUser>,
    pub route: Route,
    pub hero_index: usize,
    pub active_filter: String,
    pub category_sort: String,
    pub category_page: usize,
    pub article_font_px: u32,
    pub mega_open: bool,
    pub drawer_open: bool,
    pub admin_sidebar_open: bool,
    pub bookmarks_open: bool,
    pub search_modal_open: bool,
    pub video_modal: Option<Video>,
    pub photo_modal: Option<Article>,
    pub toast: Option<Toast>,
    pub admin_edit_article_id: Option<u64>,
    pub admin_edit_category_id: Option<u64>,
    pub admin_edit_video_id: Option<u64>,
    pub admin_edit_live_id: Option<u64>,
    pub admin_edit_editorial_id: Option<u64>,
    pub admin_edit_ad_id: Option<u64>,
    pub admin_error: String,
}

impl AppState {
    pub fn init() -> Self {
        let db = load_store();
        let bookmarks = load_bookmarks();
        let user = load_session_user();
        let route = Route::from_browser();
        Self {
            db,
            bookmarks,
            user,
            route,
            hero_index: 0,
            active_filter: "all".to_string(),
            category_sort: "latest".to_string(),
            category_page: 1,
            article_font_px: 16,
            mega_open: false,
            drawer_open: false,
            admin_sidebar_open: false,
            bookmarks_open: false,
            search_modal_open: false,
            video_modal: None,
            photo_modal: None,
            toast: None,
            admin_edit_article_id: None,
            admin_edit_category_id: None,
            admin_edit_video_id: None,
            admin_edit_live_id: None,
            admin_edit_editorial_id: None,
            admin_edit_ad_id: None,
            admin_error: String::new(),
        }
    }

    pub fn save(&self) {
        if let Some(storage) = get_storage() {
            if let Ok(json) = serde_json::to_string(&self.db) {
                let _ = storage.set_item(STORE_KEY, &json);
            }
        }
    }

    pub fn save_bookmarks(&self) {
        if let Some(storage) = get_storage() {
            if let Ok(json) = serde_json::to_string(&self.bookmarks) {
                let _ = storage.set_item(BOOKMARKS_KEY, &json);
            }
        }
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toast = Some(Toast {
            msg: msg.into(),
            is_error,
        });
    }

    pub fn is_authenticated(&mut self) -> bool {
        if self.user.is_none() {
            return false;
        }
        if is_session_expired() {
            self.logout();
            return false;
        }
        true
    }

    pub fn login(&mut self, ident_raw: &str, pass: &str) -> Result<(), String> {
        let ident = ident_raw.trim().to_lowercase();
        if ident.is_empty() || pass.is_empty() {
            return Err("Username/email dan kata sandi wajib diisi.".to_string());
        }
        let found = self.db.users.iter().find(|u| {
            let ue = u.email.to_lowercase();
            let un = u.name.to_lowercase();
            ue == ident
                || un == ident
                || (ident == "admin"
                    && (u.role == "Administrator"
                        || ue.starts_with("haimrb")
                        || ue.starts_with("admin")))
                || (ident == "editor" && (u.role == "Editor" || ue.starts_with("redaksi")))
                || (ident == "reporter" && (u.role == "Reporter" || ue.starts_with("reporter")))
        });

        let Some(u) = found.cloned() else {
            return Err("Akun redaksi tidak ditemukan.".to_string());
        };
        let is_default = pass == "admin123";
        let is_custom = u
            .plain_password
            .as_deref()
            .map(|p| p == pass)
            .unwrap_or(false);
        if !is_default && !is_custom {
            return Err("Kata sandi tidak sesuai.".to_string());
        }

        let session_user = SessionUser {
            id: u.id,
            name: u.name,
            email: u.email,
            role: u.role,
        };
        if let Some(storage) = get_storage() {
            let token = format!("haimrb_{}", Date::now() as u64);
            let exp = Date::now() + SESSION_MS;
            let _ = storage.set_item(TOKEN_KEY, &token);
            let _ = storage.set_item(EXPIRES_KEY, &format!("{}", exp as u64));
            if let Ok(ujson) = serde_json::to_string(&session_user) {
                let _ = storage.set_item(USER_KEY, &ujson);
            }
        }
        self.user = Some(session_user);
        self.admin_error.clear();
        Ok(())
    }

    pub fn logout(&mut self) {
        if let Some(storage) = get_storage() {
            let _ = storage.remove_item(TOKEN_KEY);
            let _ = storage.remove_item(EXPIRES_KEY);
            let _ = storage.remove_item(USER_KEY);
        }
        self.user = None;
    }

    pub fn toggle_bookmark(&mut self, slug: &str) {
        if let Some(pos) = self.bookmarks.iter().position(|b| b.slug == slug) {
            self.bookmarks.remove(pos);
            self.save_bookmarks();
            self.show_toast("Dihapus dari daftar simpan.", false);
        } else if let Some(art) = self.db.articles.iter().find(|a| a.slug == slug).cloned() {
            self.bookmarks.insert(
                0,
                BookmarkItem {
                    id: art.id,
                    slug: art.slug,
                    title: art.title,
                    thumbnail: art.thumbnail,
                    category_name: art.category_name,
                    published_at: art.published_at,
                    read_time: art.read_time,
                },
            );
            self.save_bookmarks();
            self.show_toast("Berita disimpan ke daftar baca.", false);
        }
    }

    pub fn is_bookmarked(&self, slug: &str) -> bool {
        self.bookmarks.iter().any(|b| b.slug == slug)
    }

    pub fn published_articles(&self) -> Vec<Article> {
        let mut list: Vec<Article> = self
            .db
            .articles
            .iter()
            .filter(|a| a.status.is_empty() || a.status == "published")
            .cloned()
            .collect();
        list.sort_by(|a, b| b.published_at.cmp(&a.published_at));
        list
    }

    pub fn hero_slides(&self) -> Vec<Article> {
        let all = self.published_articles();
        let featured: Vec<Article> = all
            .iter()
            .filter(|a| a.is_featured || a.is_headline)
            .cloned()
            .collect();
        if featured.len() >= 3 {
            featured.into_iter().take(5).collect()
        } else {
            all.into_iter().take(5).collect()
        }
    }

    pub fn breaking_articles(&self) -> Vec<Article> {
        let all = self.published_articles();
        let br: Vec<Article> = all.iter().filter(|a| a.is_breaking).cloned().collect();
        if br.is_empty() {
            all.into_iter().take(6).collect()
        } else {
            br.into_iter().take(8).collect()
        }
    }

    pub fn popular_articles(&self, limit: usize) -> Vec<Article> {
        let mut all = self.published_articles();
        all.sort_by(|a, b| b.views.cmp(&a.views));
        all.into_iter().take(limit).collect()
    }

    pub fn filter_category_articles(&self, slug: &str, sort: &str) -> Vec<Article> {
        let all = self.published_articles();
        let s = slug.to_lowercase();
        let mut list: Vec<Article> = match s.as_str() {
            "breaking-news" => {
                let br: Vec<Article> = all.iter().filter(|a| a.is_breaking).cloned().collect();
                if br.is_empty() { all } else { br }
            }
            "berita-baru" | "terbaru" | "berita-populer" | "terpopuler" => all,
            "berita-foto" | "foto" => all
                .into_iter()
                .filter(|a| a.category_slug == "berita-foto" || a.category_slug == "foto")
                .collect(),
            "berita-video" | "video" => all
                .into_iter()
                .filter(|a| a.category_slug == "berita-video" || a.category_slug == "video")
                .collect(),
            _ => all
                .into_iter()
                .filter(|a| a.category_slug == s)
                .collect(),
        };

        if sort == "popular" || s == "berita-populer" || s == "terpopuler" {
            list.sort_by(|a, b| b.views.cmp(&a.views));
        } else {
            list.sort_by(|a, b| b.published_at.cmp(&a.published_at));
        }
        list
    }

    pub fn increment_article_view(&mut self, slug: &str) {
        if let Some(art) = self.db.articles.iter_mut().find(|a| a.slug == slug) {
            art.views += 1;
            self.save();
        }
    }

    pub fn add_comment(&mut self, slug: &str, name: &str, email: &str, text: &str) {
        let art = self.db.articles.iter().find(|a| a.slug == slug).cloned();
        self.db.next_ids.comments += 1;
        let id = self.db.next_ids.comments;
        self.db.comments.insert(
            0,
            Comment {
                id,
                article_id: art.as_ref().map(|a| a.id).unwrap_or(1),
                article_slug: slug.to_string(),
                article_title: art
                    .as_ref()
                    .map(|a| a.title.clone())
                    .unwrap_or_else(|| "Berita HAI Mr B.id".to_string()),
                name: name.trim().to_string(),
                email: email.trim().to_string(),
                comment: text.trim().to_string(),
                status: "approved".to_string(),
                is_approved: true,
                created_at: now_iso(),
            },
        );
        self.save();
        self.show_toast("Komentar Anda berhasil dikirim!", false);
    }

    pub fn official_bumper_video(&self) -> Video {
        let mut video = self.db
            .videos
            .iter()
            .find(|v| v.is_official_bumper)
            .or_else(|| self.db.videos.iter().find(|v| !v.video_url.is_empty()))
            .cloned()
            .unwrap_or_else(|| Video {
                id: 1,
                title: "Video Bumper Official — Media Multiplatform HAI MR B News (HAI Mr B.id)"
                    .to_string(),
                video_url: "/videos/bumper-official.mp4".to_string(),
                youtube_url: String::new(),
                youtube_id: String::new(),
                thumbnail: "/images/logo-haimrb.jpg".to_string(),
                duration: "Official Bumper".to_string(),
                category_name: "Berita Video".to_string(),
                caption: "Identitas resmi Media Multiplatform HAI MR B News — PT. Haji Abdullah Iman Cirebon.".to_string(),
                is_official_bumper: true,
                is_active: true,
                created_at: String::new(),
            });
        if !self.db.settings.bumper_video_url.trim().is_empty() {
            video.video_url = self.db.settings.bumper_video_url.clone();
        }
        if video.video_url.trim().is_empty() { video.video_url = "/videos/bumper-official.mp4".into(); }
        if video.thumbnail.is_empty() { video.thumbnail = "/images/logo-haimrb.jpg".into(); }
        video
    }

    pub fn active_ads(&self, position: &str) -> Vec<Ad> {
        self.db
            .ads
            .iter()
            .filter(|a| a.is_active && a.position == position)
            .cloned()
            .collect()
    }

    pub fn sorted_editorial(&self) -> Vec<EditorialMember> {
        let mut list = self.db.editorial_team.clone();
        list.sort_by_key(|m| if m.sort_order == 0 { 999 } else { m.sort_order });
        list
    }

    pub fn clear_all_articles(&mut self) {
        self.db.articles.clear();
        self.db.comments.clear();
        self.db.next_ids.articles = 1;
        self.db.next_ids.comments = 1;
        self.save();
        self.show_toast("Semua postingan berita dikosongkan.", false);
    }

    pub fn reset_seed_data(&mut self) {
        if let Ok(fresh) = serde_json::from_str::<SeedDatabase>(SEED_JSON) {
            self.db = fresh;
            self.save();
            self.show_toast("Data portal dikembalikan ke bawaan awal HAI Mr B.id.", false);
        }
    }
}

pub fn normalize_whatsapp(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix('0') { format!("62{}", rest) } else { digits }
}

pub fn local_phone(number: &str) -> String {
    number.strip_prefix("62").map(|n| format!("0{}", n)).unwrap_or_else(|| number.to_string())
}

fn get_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn load_store() -> SeedDatabase {
    if let Some(storage) = get_storage() {
        if let Ok(Some(raw)) = storage.get_item(STORE_KEY) {
            if let Ok(mut parsed) = serde_json::from_str::<SeedDatabase>(&raw) {
                if !parsed.categories.is_empty() {
                    if storage.get_item(PROFILE_REVISION_KEY).ok().flatten().as_deref() != Some(PROFILE_REVISION) {
                        // Update the supplied contact brief once; keep articles, accounts, and custom settings.
                        if parsed.settings.whatsapp_number_3.is_empty() {
                            parsed.settings.whatsapp_number_3 = "628891256242".into();
                        }
                        if ["0813-8839-049 / 0898-1256-242", "08138839049 / 08981256242"].contains(&parsed.settings.hotline_phone.as_str()) {
                            parsed.settings.hotline_phone = "08138839049 / 08981256242 / 08891256242".into();
                        }
                        if parsed.settings.office_address == "Jl. Blok V RT.003 RW.012 Desa Gegesik Kidul, Kecamatan Gegesik, Kabupaten Cirebon 45164" {
                            parsed.settings.office_address = "Jl. Blok V RT.003 RW.012 Desa Gegesik Kidul Kecamatan Gegesik Kabupaten Cirebon 45164".into();
                        }
                        if let Ok(updated) = serde_json::to_string(&parsed) { let _ = storage.set_item(STORE_KEY, &updated); }
                        let _ = storage.set_item(PROFILE_REVISION_KEY, PROFILE_REVISION);
                    }
                    return parsed;
                }
            }
        }
    }
    let seed: SeedDatabase = serde_json::from_str(SEED_JSON).unwrap_or_default();
    if let Some(storage) = get_storage() {
        if let Ok(json) = serde_json::to_string(&seed) {
            let _ = storage.set_item(STORE_KEY, &json);
            let _ = storage.set_item(PROFILE_REVISION_KEY, PROFILE_REVISION);
        }
    }
    seed
}

fn load_bookmarks() -> Vec<BookmarkItem> {
    if let Some(storage) = get_storage() {
        if let Ok(Some(raw)) = storage.get_item(BOOKMARKS_KEY) {
            if let Ok(list) = serde_json::from_str::<Vec<BookmarkItem>>(&raw) {
                return list;
            }
        }
    }
    vec![]
}

fn is_session_expired() -> bool {
    let Some(storage) = get_storage() else {
        return true;
    };
    let tok = storage.get_item(TOKEN_KEY).ok().flatten().unwrap_or_default();
    if tok.is_empty() {
        return true;
    }
    let exp = storage
        .get_item(EXPIRES_KEY)
        .ok()
        .flatten()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    if exp <= 0.0 {
        return true;
    }
    Date::now() >= exp
}

fn load_session_user() -> Option<SessionUser> {
    if is_session_expired() {
        return None;
    }
    let storage = get_storage()?;
    let raw = storage.get_item(USER_KEY).ok()??;
    serde_json::from_str::<SessionUser>(&raw).ok()
}

pub fn runtime_base() -> String {
    if let Some(win) = web_sys::window() {
        let loc = win.location();
        let host = loc.hostname().unwrap_or_default().to_lowercase();
        let path = loc.pathname().unwrap_or_else(|_| "/".to_string());
        if host.ends_with(".github.io") {
            let trimmed = path.trim_start_matches('/');
            if let Some(first) = trimmed.split('/').next() {
                if !first.is_empty() {
                    return format!("/{}/", first);
                }
            }
        }
        let lower = path.to_lowercase();
        for prefix in ["/hai%20mr%20b.id", "/hai mr b.id", "/haimrb.id", "/hai"] {
            if lower == prefix || lower.starts_with(&format!("{}/", prefix)) {
                let actual = &path[..prefix.len()];
                return format!("{}/", actual);
            }
        }
    }
    "/".to_string()
}

pub fn resolve_asset(src: &str) -> String {
    let base = runtime_base();
    if src.is_empty() {
        return format!("{}images/logo-haimrb.jpg", base);
    }
    if src.starts_with("http://")
        || src.starts_with("https://")
        || src.starts_with("data:")
        || src.starts_with("mailto:")
        || src.starts_with("tel:")
        || src == "#"
    {
        return src.to_string();
    }
    let clean = src.trim_start_matches('/');
    format!("{}{}", base, clean)
}

pub fn app_url(path: &str) -> String {
    let base = runtime_base();
    if path == "/" || path.is_empty() {
        return base;
    }
    let clean = path.trim_start_matches('/');
    format!("{}{}", base, clean)
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in s.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

pub fn extract_youtube_id(input: &str) -> String {
    let s = input.trim();
    if s.len() == 11 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return s.to_string();
    }
    for marker in ["v=", "youtu.be/", "/embed/", "/shorts/"] {
        if let Some(pos) = s.find(marker) {
            let rest = &s[pos + marker.len()..];
            let id: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if id.len() >= 11 {
                return id[..11].to_string();
            }
        }
    }
    String::new()
}

pub fn format_views(n: u64) -> String {
    let s = n.to_string();
    let mut res = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            res.push('.');
        }
        res.push(ch);
    }
    res.chars().rev().collect()
}

pub fn format_time_wib(iso: &str) -> String {
    if iso.len() >= 16 {
        if let Some(t) = iso.split('T').nth(1) {
            if t.len() >= 5 {
                return format!("{} WIB", &t[..5]);
            }
        }
    }
    "Terkini".to_string()
}

pub fn format_date_short(iso: &str) -> String {
    if iso.len() >= 10 {
        let parts: Vec<&str> = iso[..10].split('-').collect();
        if parts.len() == 3 {
            let month = match parts[1] {
                "01" => "Jan",
                "02" => "Feb",
                "03" => "Mar",
                "04" => "Apr",
                "05" => "Mei",
                "06" => "Jun",
                "07" => "Jul",
                "08" => "Agu",
                "09" => "Sep",
                "10" => "Okt",
                "11" => "Nov",
                "12" => "Des",
                _ => parts[1],
            };
            return format!("{} {} {}", parts[2].trim_start_matches('0'), month, parts[0]);
        }
    }
    iso.to_string()
}

pub fn today_id_label() -> String {
    let d = Date::new_0();
    let days = ["Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"];
    let months = [
        "Januari", "Februari", "Maret", "April", "Mei", "Juni",
        "Juli", "Agustus", "September", "Oktober", "November", "Desember",
    ];
    let wd = days.get(d.get_day() as usize).copied().unwrap_or("Hari Ini");
    let day = d.get_date();
    let mo = months.get(d.get_month() as usize).copied().unwrap_or("");
    let yr = d.get_full_year();
    format!("{}, {} {} {}", wd, day, mo, yr)
}

pub fn now_iso() -> String {
    let d = Date::new_0();
    let yr = d.get_full_year();
    let mo = d.get_month() + 1;
    let day = d.get_date();
    let hr = d.get_hours();
    let min = d.get_minutes();
    let sec = d.get_seconds();
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}+07:00", yr, mo, day, hr, min, sec)
}

pub fn upsert_category_ref<'a>(cats: &'a [Category], id: u64) -> Option<&'a Category> {
    cats.iter().find(|c| c.id == id)
}

pub fn next_article_id(db: &mut SeedDatabase) -> u64 {
    db.next_ids.articles += 1;
    db.next_ids.articles
}

pub fn next_cat_id(db: &mut SeedDatabase) -> u64 {
    db.next_ids.categories += 1;
    db.next_ids.categories
}

pub fn next_video_id(db: &mut SeedDatabase) -> u64 {
    db.next_ids.videos += 1;
    db.next_ids.videos
}

pub fn next_editorial_id(db: &mut SeedDatabase) -> u64 {
    db.next_ids.editorial_team += 1;
    db.next_ids.editorial_team
}

pub fn next_ad_id(db: &mut SeedDatabase) -> u64 {
    db.next_ids.ads += 1;
    db.next_ids.ads
}

pub fn next_live_id(db: &mut SeedDatabase) -> u64 {
    db.next_ids.live_streams += 1;
    db.next_ids.live_streams
}

pub fn youtube_thumbnail(yt_id: &str) -> String {
    if yt_id.is_empty() {
        String::new()
    } else {
        format!("https://img.youtube.com/vi/{yt_id}/hqdefault.jpg")
    }
}

pub fn now_local_iso() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date(),
        d.get_hours(),
        d.get_minutes()
    )
}

pub fn unused_user_check(_u: &AdminUser) {}
