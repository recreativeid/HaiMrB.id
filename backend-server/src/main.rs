use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{net::SocketAddr, path::PathBuf, sync::Arc};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};

const EMBEDDED_SEED: &str = include_str!("../../data/seedData.json");

#[derive(Clone)]
struct AppState {
    db: Arc<Value>,
}

#[derive(Deserialize, Default)]
struct ArticleQuery {
    category: Option<String>,
    q: Option<String>,
    breaking: Option<bool>,
    popular: Option<bool>,
}

fn load_seed_database() -> Value {
    let candidates = [
        PathBuf::from("data/seedData.json"),
        PathBuf::from("../data/seedData.json"),
    ];
    for path in candidates {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<Value>(&raw) {
                return parsed;
            }
        }
    }
    serde_json::from_str(EMBEDDED_SEED).unwrap_or_else(|_| json!({}))
}

fn resolve_static_dir() -> PathBuf {
    for candidate in ["dist", "../dist", "."] {
        let p = PathBuf::from(candidate);
        if p.join("index.html").exists() && p.join("assets").exists() {
            return p;
        }
    }
    PathBuf::from(".")
}

async fn api_health() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "HAI Mr B.id News Portal API",
        "company": "PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)",
        "runtime": "Rust / Axum + WASM"
    }))
}

async fn api_settings(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.db.get("settings").cloned().unwrap_or_else(|| json!({})))
}

async fn api_categories(State(state): State<AppState>) -> impl IntoResponse {
    Json(
        state
            .db
            .get("categories")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )
}

async fn api_videos(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.db.get("videos").cloned().unwrap_or_else(|| json!([])))
}

async fn api_redaksi(State(state): State<AppState>) -> impl IntoResponse {
    Json(
        state
            .db
            .get("editorial_team")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )
}

async fn api_ads(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.db.get("ads").cloned().unwrap_or_else(|| json!([])))
}

async fn api_articles(
    State(state): State<AppState>,
    Query(params): Query<ArticleQuery>,
) -> impl IntoResponse {
    let items = state
        .db
        .get("articles")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let cat_filter = params.category.as_deref().map(|s| s.to_lowercase());
    let query_filter = params.q.as_deref().map(|s| s.to_lowercase());

    let filtered: Vec<Value> = items
        .into_iter()
        .filter(|a| {
            let status = a
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("published");
            if status != "published" {
                return false;
            }
            if let Some(ref cat) = cat_filter {
                let slug = a
                    .get("category_slug")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                let name = a
                    .get("category_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                if slug != *cat && name != *cat {
                    return false;
                }
            }
            if params.breaking == Some(true)
                && !a
                    .get("is_breaking")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
            {
                return false;
            }
            if params.popular == Some(true)
                && !a
                    .get("is_popular")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
            {
                return false;
            }
            if let Some(ref q) = query_filter {
                let hay = format!(
                    "{} {} {} {}",
                    a.get("title").and_then(|v| v.as_str()).unwrap_or(""),
                    a.get("excerpt").and_then(|v| v.as_str()).unwrap_or(""),
                    a.get("category_name").and_then(|v| v.as_str()).unwrap_or(""),
                    a.get("author_name").and_then(|v| v.as_str()).unwrap_or("")
                )
                .to_lowercase();
                if !hay.contains(q) {
                    return false;
                }
            }
            true
        })
        .collect();

    Json(json!({ "items": filtered }))
}

async fn api_article_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    let items = state
        .db
        .get("articles")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    for item in items {
        if item.get("slug").and_then(|v| v.as_str()) == Some(slug.as_str()) {
            return (StatusCode::OK, Json(item)).into_response();
        }
    }
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "Artikel tidak ditemukan" })),
    )
        .into_response()
}

#[tokio::main]
async fn main() {
    let db = Arc::new(load_seed_database());
    let static_dir = resolve_static_dir();
    let index_file = static_dir.join("index.html");
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let spa_service = ServeDir::new(&static_dir).fallback(ServeFile::new(index_file));

    let app = Router::new()
        .route("/api/health", get(api_health))
        .route("/api/settings", get(api_settings))
        .route("/api/categories", get(api_categories))
        .route("/api/articles", get(api_articles))
        .route("/api/articles/:slug", get(api_article_by_slug))
        .route("/api/videos", get(api_videos))
        .route("/api/redaksi", get(api_redaksi))
        .route("/api/ads", get(api_ads))
        .fallback_service(spa_service)
        .layer(
            CorsLayer::permissive()
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]),
        )
        .with_state(AppState { db });

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!(
        "HAI Mr B.id Rust Server listening on http://localhost:{} (serving {})",
        port,
        static_dir.display()
    );
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind port");
    axum::serve(listener, app).await.expect("Server error");
}
