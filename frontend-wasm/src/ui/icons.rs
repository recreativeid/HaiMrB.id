pub fn icon(name: &str) -> String {
    let path = match name {
        "search" => r#"<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5"/>"#,
        "menu" => r#"<path d="M4 6h16M4 12h16M4 18h16"/>"#,
        "close" => r#"<path d="m6 6 12 12M6 18 18 6"/>"#,
        "home" => r#"<path d="m3 10 9-7 9 7v10H4V10m5 10v-7h6v7"/>"#,
        "news" => r#"<rect x="3" y="4" width="18" height="17" rx="2"/><path d="M7 8h10M7 12h4v5H7zM14 12h3M14 16h3"/>"#,
        "tag" => r#"<path d="M3 3h8l10 10-8 8L3 11z"/><circle cx="7.5" cy="7.5" r=".75"/>"#,
        "video" => r#"<rect x="3" y="5" width="13" height="14" rx="2"/><path d="m16 10 5-3v10l-5-3"/>"#,
        "users" => r#"<circle cx="9" cy="7" r="3"/><path d="M3 21v-3a6 6 0 0 1 12 0v3m2-17a3 3 0 0 1 0 6m1 5a5 5 0 0 1 3 5"/>"#,
        "comment" => r#"<path d="M21 11a9 8 0 0 1-9 8 10 10 0 0 1-4-.8L3 21l1-6a7 7 0 0 1-1-4 9 8 0 0 1 18 0Z"/><path d="M8 11h8"/>"#,
        "ad" => r#"<path d="m4 9 16-5v16L4 15V9m3 7 2 5h4l-2-6M1 10v4"/>"#,
        "settings" => r#"<path d="M4 6h16M4 12h16M4 18h16"/><circle cx="8" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="10" cy="18" r="2"/>"#,
        "lock" => r#"<rect x="5" y="10" width="14" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3m-4 5v2"/>"#,
        "mail" => r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="m3 6 9 7 9-7"/>"#,
        "eye" => r#"<path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/>"#,
        "logout" => r#"<path d="M9 4H4v16h5m5-13 5 5-5 5m-6-5h13"/>"#,
        "arrow" => r#"<path d="M4 12h16m-6-6 6 6-6 6"/>"#,
        "back" => r#"<path d="M20 12H4m6-6-6 6 6 6"/>"#,
        "bookmark" => r#"<path d="M6 3h12v18l-6-4-6 4z"/>"#,
        "chart" => r#"<path d="M4 3v18h17M8 16v-5m5 5V6m5 10v-8"/>"#,
        "clock" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
        "image" => r#"<rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8" cy="8" r="1.5"/><path d="m3 18 6-6 4 4 3-4 5 6"/>"#,
        _ => r#"<circle cx="12" cy="12" r="9"/><path d="M12 8v5m0 3h.01"/>"#,
    };
    format!(r#"<svg class="ui-icon" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{path}</svg>"#)
}
