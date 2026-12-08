use crate::store::runtime_base;

#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    Home,
    Category { slug: String },
    Article { slug: String },
    Search { q: String, cat: String },
    IndexNews { cat: String, q: String, date: String },
    Institutional { tab: String },
    AdminLogin,
    Admin { section: String },
}

impl Route {
    pub fn from_browser() -> Self {
        let Some(win) = web_sys::window() else {
            return Route::Home;
        };
        let loc = win.location();
        let path = loc.pathname().unwrap_or_else(|_| "/".to_string());
        let search = loc.search().unwrap_or_default();
        Self::parse(&path, &search)
    }

    pub fn parse(full_path: &str, search: &str) -> Self {
        let base = runtime_base();
        let base_trim = base.trim_end_matches('/');
        let rel = if !base_trim.is_empty()
            && full_path
                .to_lowercase()
                .starts_with(&base_trim.to_lowercase())
        {
            &full_path[base_trim.len()..]
        } else {
            full_path
        };

        let clean = rel.trim_matches('/');
        let params = parse_query(search);

        if clean.is_empty() {
            return Route::Home;
        }

        if clean == "admin/login" {
            return Route::AdminLogin;
        }

        if clean == "admin" || clean.starts_with("admin/") {
            let section = clean.strip_prefix("admin").unwrap_or("").trim_matches('/');
            return Route::Admin {
                section: if section.is_empty() {
                    "dashboard".to_string()
                } else {
                    section.to_string()
                },
            };
        }

        if let Some(slug) = clean.strip_prefix("kategori/") {
            return Route::Category {
                slug: decode_component(slug.trim_end_matches('/')),
            };
        }

        if let Some(slug) = clean.strip_prefix("berita/") {
            return Route::Article {
                slug: decode_component(slug.trim_end_matches('/')),
            };
        }

        if clean == "cari" {
            return Route::Search {
                q: params.get("q").cloned().unwrap_or_default(),
                cat: params
                    .get("cat")
                    .cloned()
                    .unwrap_or_else(|| "all".to_string()),
            };
        }

        if clean == "indeks" {
            return Route::IndexNews {
                cat: params
                    .get("cat")
                    .cloned()
                    .unwrap_or_else(|| "all".to_string()),
                q: params.get("q").cloned().unwrap_or_default(),
                date: params.get("date").cloned().unwrap_or_default(),
            };
        }

        match clean {
            "profil" | "tentang" | "tentang-kami" | "kontak" => Route::Institutional {
                tab: "profil".to_string(),
            },
            "redaksi" => Route::Institutional {
                tab: "redaksi".to_string(),
            },
            "kode-etik" => Route::Institutional {
                tab: "kode-etik".to_string(),
            },
            "pedoman-media-siber" => Route::Institutional {
                tab: "pedoman".to_string(),
            },
            "privacy-policy" | "kebijakan-privasi" => Route::Institutional {
                tab: "privacy".to_string(),
            },
            "disclaimer" => Route::Institutional {
                tab: "disclaimer".to_string(),
            },
            "dewan-pers" => Route::Institutional {
                tab: "dewan-pers".to_string(),
            },
            _ => Route::Home,
        }
    }

    pub fn page_title(&self, site_title: &str) -> String {
        match self {
            Route::Home => format!(
                "{} — Media Multiplatform HAI MR B News | PT. Haji Abdullah Iman Cirebon",
                site_title
            ),
            Route::Category { slug } => format!("Kanal {} — {}", slug.replace('-', " ").to_uppercase(), site_title),
            Route::Article { slug } => format!("{} — {}", slug.replace('-', " "), site_title),
            Route::Search { q, .. } => {
                if q.is_empty() {
                    format!("Pencarian Berita — {}", site_title)
                } else {
                    format!("Cari: {} — {}", q, site_title)
                }
            }
            Route::IndexNews { .. } => format!("Indeks Berita — {}", site_title),
            Route::Institutional { tab } => format!("{} — {}", tab.to_uppercase(), site_title),
            Route::AdminLogin => format!("Login Redaksi — {}", site_title),
            Route::Admin { .. } => format!("Panel CMS Redaksi — {}", site_title),
        }
    }
}

fn parse_query(search: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let trimmed = search.trim_start_matches('?');
    if trimmed.is_empty() {
        return map;
    }
    for pair in trimmed.split('&') {
        let mut it = pair.splitn(2, '=');
        if let Some(k) = it.next() {
            let v = it.next().unwrap_or("");
            map.insert(decode_component(k), decode_component(v));
        }
    }
    map
}

fn decode_component(s: &str) -> String {
    let plus_fixed = s.replace('+', " ");
    let bytes = plus_fixed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
