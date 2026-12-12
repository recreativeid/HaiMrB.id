use serde::{Deserialize, Deserializer, Serialize};

fn deserialize_tags<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = serde_json::Value::deserialize(deserializer)?;
    match v {
        serde_json::Value::Array(arr) => Ok(arr
            .into_iter()
            .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect()),
        serde_json::Value::String(s) => Ok(s
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect()),
        _ => Ok(vec![]),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NextIds {
    #[serde(default = "one")]
    pub ads: u64,
    #[serde(default = "one")]
    pub articles: u64,
    #[serde(default = "one")]
    pub categories: u64,
    #[serde(default = "one")]
    pub comments: u64,
    #[serde(default = "one")]
    pub editorial_team: u64,
    #[serde(default = "one")]
    pub users: u64,
    #[serde(default = "one")]
    pub videos: u64,
    #[serde(default = "one")]
    pub live_streams: u64,
}

fn one() -> u64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdminUser {
    pub id: u64,
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub bio: String,
    #[serde(default)]
    pub password_hash: String,
    #[serde(default)]
    pub plain_password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub sort_order: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Article {
    pub id: u64,
    pub title: String,
    pub slug: String,
    #[serde(default)]
    pub excerpt: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub thumbnail: String,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub category_id: u64,
    #[serde(default)]
    pub category_name: String,
    #[serde(default)]
    pub category_slug: String,
    #[serde(default)]
    pub author_name: String,
    #[serde(default)]
    pub author_role: String,
    #[serde(default)]
    pub editor_name: String,
    #[serde(default = "default_pub")]
    pub status: String,
    #[serde(default)]
    pub is_headline: bool,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default)]
    pub is_popular: bool,
    #[serde(default)]
    pub is_breaking: bool,
    #[serde(default)]
    pub views: u64,
    #[serde(default = "default_rt")]
    pub read_time: String,
    #[serde(default, deserialize_with = "deserialize_tags")]
    pub tags: Vec<String>,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

fn default_pub() -> String {
    "published".to_string()
}

fn default_rt() -> String {
    "3 mnt".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Video {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub video_url: String,
    #[serde(default)]
    pub youtube_url: String,
    #[serde(default)]
    pub youtube_id: String,
    #[serde(default)]
    pub thumbnail: String,
    #[serde(default)]
    pub duration: String,
    #[serde(default)]
    pub category_name: String,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub is_official_bumper: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub created_at: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EditorialMember {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub position: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub division: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub sort_order: u64,
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Ad {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub position: String,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub target_url: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Comment {
    pub id: u64,
    pub article_id: u64,
    #[serde(default)]
    pub article_slug: String,
    #[serde(default)]
    pub article_title: String,
    pub name: String,
    #[serde(default)]
    pub email: String,
    pub comment: String,
    #[serde(default = "default_approved")]
    pub status: String,
    #[serde(default = "default_true")]
    pub is_approved: bool,
    #[serde(default)]
    pub created_at: String,
}

fn default_approved() -> String {
    "approved".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Settings {
    #[serde(default)]
    pub site_title: String,
    #[serde(default)]
    pub site_brand_name: String,
    #[serde(default)]
    pub site_subtitle: String,
    #[serde(default)]
    pub site_tagline: String,
    #[serde(default)]
    pub site_description: String,
    #[serde(default)]
    pub company_name: String,
    #[serde(default)]
    pub company_ahu: String,
    #[serde(default)]
    pub company_npwp: String,
    #[serde(default)]
    pub company_nib: String,
    #[serde(default)]
    pub company_kbli: String,
    #[serde(default)]
    pub leader_name: String,
    #[serde(default)]
    pub hotline_phone: String,
    #[serde(default)]
    pub whatsapp_number: String,
    #[serde(default)]
    pub whatsapp_number_2: String,
    #[serde(default)]
    pub whatsapp_number_3: String,
    #[serde(default)]
    pub redaksi_email: String,
    #[serde(default)]
    pub office_address: String,
    #[serde(default)]
    pub youtube_url: String,
    #[serde(default)]
    pub instagram_url: String,
    #[serde(default)]
    pub facebook_url: String,
    #[serde(default)]
    pub tiktok_url: String,
    #[serde(default)]
    pub twitter_url: String,
    #[serde(default)]
    pub bumper_video_url: String,
    #[serde(default)]
    pub footer_banner_subtitle: String,
    #[serde(default)]
    pub footer_banner_title: String,
    #[serde(default)]
    pub footer_banner_tagline: String,
    #[serde(default)]
    pub footer_copyright_prefix: String,
    #[serde(default)]
    pub footer_copyright: String,
    #[serde(default)]
    pub footer_copyright_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SeedDatabase {
    #[serde(default)]
    pub next_ids: NextIds,
    #[serde(default)]
    pub users: Vec<AdminUser>,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub articles: Vec<Article>,
    #[serde(default)]
    pub videos: Vec<Video>,
    #[serde(default)]
    pub live_streams: Vec<LiveStream>,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default)]
    pub editorial_team: Vec<EditorialMember>,
    #[serde(default)]
    pub ads: Vec<Ad>,
    #[serde(default)]
    pub settings: Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LiveStream {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub youtube_url: String,
    #[serde(default)]
    pub youtube_id: String,
    #[serde(default)]
    pub thumbnail: String,
    #[serde(default)]
    pub scheduled_at: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookmarkItem {
    pub id: u64,
    pub slug: String,
    pub title: String,
    pub thumbnail: String,
    pub category_name: String,
    pub published_at: String,
    pub read_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionUser {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
}
