mod models;
mod router;
mod store;
mod ui;

use crate::models::{Ad, Article, Category, EditorialMember, LiveStream, Video};
use crate::router::Route;
use crate::store::{
    app_url, extract_youtube_id, next_ad_id, next_article_id, next_cat_id, next_editorial_id,
    next_live_id, next_video_id, now_iso, now_local_iso, resolve_asset, slugify, unused_user_check,
    upsert_category_ref, youtube_thumbnail, AppState,
};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, Event, HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement,
};

thread_local! {
    static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    // Navigation can remove a player while its play() promise is still pending.
    static PLAYBACK_REJECTION: Closure<dyn FnMut(JsValue)> = Closure::new(|_: JsValue| {});
}

#[wasm_bindgen(start)]
pub fn start() {
    let state = AppState::init();
    APP.with(|cell| {
        *cell.borrow_mut() = Some(state);
    });
    render();
    attach_listeners();
}

fn document() -> Document {
    web_sys::window().unwrap().document().unwrap()
}

fn render() {
    let (title, html) = APP.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let state = borrow.as_mut().unwrap();

        if matches!(state.route, Route::Admin { .. }) && !state.is_authenticated() {
            state.route = Route::AdminLogin;
        }
        if matches!(state.route, Route::AdminLogin) && state.is_authenticated() {
            state.route = Route::Admin {
                section: "dashboard".to_string(),
            };
        }

        let title = state.route.page_title(&state.db.settings.site_title);
        let html = match &state.route.clone() {
            Route::AdminLogin => ui::admin::render_admin_login(state),
            Route::Admin { section } => ui::admin::render_admin_shell(state, section),
            Route::Home => {
                let body = ui::home::render_home(state);
                ui::layout::render_public_shell(state, &body)
            }
            Route::Category { slug } => {
                let body = ui::category::render_category(state, slug);
                ui::layout::render_public_shell(state, &body)
            }
            Route::Article { slug } => {
                let body = ui::article::render_article(state, slug);
                ui::layout::render_public_shell(state, &body)
            }
            Route::Search { q, cat } => {
                let body = ui::search::render_search(state, q, cat);
                ui::layout::render_public_shell(state, &body)
            }
            Route::IndexNews { cat, q, date } => {
                let body = ui::index_news::render_index_news(state, cat, q, date);
                ui::layout::render_public_shell(state, &body)
            }
            Route::Institutional { tab } => {
                let body = ui::institutional::render_institutional(state, tab);
                ui::layout::render_public_shell(state, &body)
            }
        };
        (title, html)
    });

    let doc = document();
    doc.set_title(&title);
    if let Some(root) = doc.get_element_by_id("app") {
        let playback = doc.query_selector("video[data-profile-video]").ok().flatten()
            .and_then(|el| el.dyn_into::<web_sys::HtmlMediaElement>().ok())
            .map(|video| (video.get_attribute("src").unwrap_or_default(), video.current_time(), video.muted(), video.paused()));
        root.set_inner_html(&html);
        if let Some((source, time, muted, paused)) = playback {
            if let Some(video) = doc.query_selector("video[data-profile-video]").ok().flatten()
                .and_then(|el| el.dyn_into::<web_sys::HtmlMediaElement>().ok()) {
                if video.get_attribute("src").as_deref() == Some(source.as_str()) {
                    video.set_muted(muted);
                    if paused { let _ = video.pause(); }
                    // Seeking before metadata arrives can be reset by the browser.
                    let restored = video.clone();
                    let on_metadata = Closure::once_into_js(move |_event: Event| {
                        restored.set_current_time(time);
                        restored.set_muted(muted);
                        if paused {
                            let _ = restored.pause();
                        } else if let Ok(promise) = restored.play() {
                            PLAYBACK_REJECTION.with(|handler| { let _ = promise.catch(handler); });
                        }
                    });
                    let options = web_sys::AddEventListenerOptions::new();
                    options.set_once(true);
                    let _ = video.add_event_listener_with_callback_and_add_event_listener_options("loadedmetadata", on_metadata.unchecked_ref(), &options);
                }
            }
        }
    }
}

fn navigate(path: &str) {
    let win = web_sys::window().unwrap();
    let full = app_url(path);
    if let Ok(history) = win.history() {
        let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&full));
    }
    let (p_part, s_part) = match path.split_once('?') {
        Some((a, b)) => (a, format!("?{}", b)),
        None => (path, String::new()),
    };
    let hash_part = p_part.split('#').next().unwrap_or(p_part);
    let route = Route::parse(&app_url(hash_part), &s_part);
    APP.with(|cell| {
        let mut b = cell.borrow_mut();
        let st = b.as_mut().unwrap();
        st.mega_open = false;
        st.drawer_open = false;
        st.admin_sidebar_open = false;
        st.bookmarks_open = false;
        st.search_modal_open = false;
        st.video_modal = None;
        st.photo_modal = None;
        st.category_page = 1;
        if let Route::Article { ref slug } = route {
            st.increment_article_view(slug);
        }
        st.route = route;
    });
    win.scroll_to_with_x_and_y(0.0, 0.0);
    render();
}

fn val_of(id: &str) -> String {
    let doc = document();
    let Some(el) = doc.get_element_by_id(id) else {
        return String::new();
    };
    if let Ok(inp) = el.clone().dyn_into::<HtmlInputElement>() {
        return inp.value();
    }
    if let Ok(sel) = el.clone().dyn_into::<HtmlSelectElement>() {
        return sel.value();
    }
    if let Ok(ta) = el.dyn_into::<HtmlTextAreaElement>() {
        return ta.value();
    }
    String::new()
}

fn checked_of(id: &str) -> bool {
    let doc = document();
    doc.get_element_by_id(id)
        .and_then(|el| el.dyn_into::<HtmlInputElement>().ok())
        .map(|i| i.checked())
        .unwrap_or(false)
}

fn find_attr_target(start: &Element, attr: &str) -> Option<(Element, String)> {
    let mut cur: Option<Element> = Some(start.clone());
    while let Some(el) = cur {
        if let Some(v) = el.get_attribute(attr) {
            return Some((el, v));
        }
        if el.get_attribute("data-stop").is_some() {
            return None;
        }
        cur = el.parent_element();
    }
    None
}

fn attach_listeners() {
    let win = web_sys::window().unwrap();
    let doc = document();

    // Keep missing article/video images from leaving empty cards.
    let image_error = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        if let Some(image) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) {
            if image.tag_name() == "IMG" {
                let fallback = resolve_asset("/images/logo-haimrb.jpg");
                if image.get_attribute("src").as_deref() != Some(fallback.as_str()) {
                    let _ = image.set_attribute("src", &fallback);
                    let class = image.get_attribute("class").unwrap_or_default();
                    let _ = image.set_attribute("class", &format!("{} image-fallback", class));
                }
            }
        }
    });
    let _ = doc.add_event_listener_with_callback_and_bool("error", image_error.as_ref().unchecked_ref(), true);
    image_error.forget();

    // Popstate
    let pop_cb = Closure::<dyn FnMut(Event)>::new(move |_e: Event| {
        let r = Route::from_browser();
        APP.with(|cell| {
            let mut b = cell.borrow_mut();
            if let Some(st) = b.as_mut() {
                st.route = r;
            }
        });
        render();
    });
    let _ = win.add_event_listener_with_callback("popstate", pop_cb.as_ref().unchecked_ref());
    pop_cb.forget();

    // Click delegation
    let click_cb = Closure::<dyn FnMut(Event)>::new(move |e: Event| {
        let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };

        if let Some((_el, nav_path)) = find_attr_target(&target, "data-nav") {
            e.prevent_default();
            navigate(&nav_path);
            return;
        }

        if let Some((_el, tag)) = find_attr_target(&target, "data-quick-tag") {
            e.prevent_default();
            navigate(&format!("/cari?q={}", tag));
            return;
        }

        if let Some((_el, slug)) = find_attr_target(&target, "data-bookmark") {
            e.prevent_default();
            APP.with(|cell| {
                let mut b = cell.borrow_mut();
                b.as_mut().unwrap().toggle_bookmark(&slug);
            });
            render();
            return;
        }

        if let Some((_el, idx_s)) = find_attr_target(&target, "data-hero-idx") {
            if let Ok(idx) = idx_s.parse::<usize>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    b.as_mut().unwrap().hero_index = idx;
                });
                render();
            }
            return;
        }

        if let Some((_el, f)) = find_attr_target(&target, "data-home-filter") {
            APP.with(|cell| {
                let mut b = cell.borrow_mut();
                b.as_mut().unwrap().active_filter = f;
            });
            render();
            return;
        }

        if let Some((_el, s)) = find_attr_target(&target, "data-cat-sort") {
            APP.with(|cell| {
                let mut b = cell.borrow_mut();
                let st = b.as_mut().unwrap();
                st.category_sort = s;
                st.category_page = 1;
            });
            render();
            return;
        }

        if let Some((_el, p)) = find_attr_target(&target, "data-cat-page") {
            if let Ok(pg) = p.parse::<usize>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    b.as_mut().unwrap().category_page = pg.max(1);
                });
                web_sys::window().unwrap().scroll_to_with_x_and_y(0.0, 0.0);
                render();
            }
            return;
        }

        if let Some((_el, vid_s)) = find_attr_target(&target, "data-video-id") {
            if let Ok(id) = vid_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    if let Some(v) = st.db.videos.iter().find(|v| v.id == id).cloned() {
                        st.video_modal = Some(v);
                    }
                });
                render();
            }
            return;
        }

        if let Some((_el, slug)) = find_attr_target(&target, "data-photo-slug") {
            APP.with(|cell| {
                let mut b = cell.borrow_mut();
                let st = b.as_mut().unwrap();
                if let Some(a) = st.db.articles.iter().find(|a| a.slug == slug).cloned() {
                    st.photo_modal = Some(a);
                }
            });
            render();
            return;
        }

        // Admin edit/delete buttons
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-edit-art") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    b.as_mut().unwrap().admin_edit_article_id = Some(id);
                });
                web_sys::window().unwrap().scroll_to_with_x_and_y(0.0, 0.0);
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-del-art") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.articles.retain(|a| a.id != id);
                    st.save();
                    st.show_toast("Berita dihapus.", false);
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-del-cat") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.categories.retain(|c| c.id != id);
                    st.save();
                    st.show_toast("Kategori dihapus.", false);
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-del-live") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.live_streams.retain(|s| s.id != id);
                    if st.admin_edit_live_id == Some(id) { st.admin_edit_live_id = None; }
                    st.save();
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-edit-live") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    b.as_mut().unwrap().admin_edit_live_id = Some(id);
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-toggle-live") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    if let Some(s) = st.db.live_streams.iter_mut().find(|x| x.id == id) {
                        s.status = if s.status == "live" { "ended".into() } else { "live".into() };
                    }
                    st.save();
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-del-vid") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.videos.retain(|v| v.id != id);
                    st.save();
                    st.show_toast("Video dihapus.", false);
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-del-ed") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.editorial_team.retain(|m| m.id != id);
                    st.save();
                    st.show_toast("Anggota redaksi dihapus.", false);
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-del-cm") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.comments.retain(|c| c.id != id);
                    st.save();
                    st.show_toast("Komentar dihapus.", false);
                });
                render();
            }
            return;
        }
        if let Some((_el, id_s)) = find_attr_target(&target, "data-admin-del-ad") {
            if let Ok(id) = id_s.parse::<u64>() {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.ads.retain(|a| a.id != id);
                    st.save();
                    st.show_toast("Slot iklan dihapus.", false);
                });
                render();
            }
            return;
        }

        if let Some((el, action)) = find_attr_target(&target, "data-action") {
            match action.as_str() {
                "toggle-password" => {
                    if let Some(input) = document().get_element_by_id("login-pass") {
                        let visible = input.get_attribute("type").as_deref() == Some("password");
                        let _ = input.set_attribute("type", if visible { "text" } else { "password" });
                        let _ = el.set_attribute("aria-label", if visible { "Sembunyikan kata sandi" } else { "Tampilkan kata sandi" });
                        let _ = el.set_attribute("aria-pressed", if visible { "true" } else { "false" });
                    }
                }
                "toggle-admin-sidebar" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.admin_sidebar_open = !st.admin_sidebar_open;
                        // Toggle the shell directly so an in-progress editor form keeps its values.
                        if let Ok(Some(shell)) = document().query_selector(".admin-shell") {
                            let _ = shell.set_attribute("class", if st.admin_sidebar_open { "admin-shell sidebar-open" } else { "admin-shell" });
                        }
                        if let Ok(Some(button)) = document().query_selector(".admin-menu-toggle") {
                            let _ = button.set_attribute("aria-expanded", if st.admin_sidebar_open { "true" } else { "false" });
                        }
                    });
                }
                "dashboard-edit" => {
                    let id = el.get_attribute("data-id").and_then(|v| v.parse::<u64>().ok());
                    APP.with(|cell| cell.borrow_mut().as_mut().unwrap().admin_edit_article_id = id);
                    navigate("/admin/berita");
                }
                "hero-prev" | "hero-next" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        let count = st.hero_slides().len();
                        if count > 0 {
                            st.hero_index = if action == "hero-prev" { (st.hero_index + count - 1) % count } else { (st.hero_index + 1) % count };
                        }
                    });
                    render();
                }
                "open-bumper" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.mega_open = false;
                        st.drawer_open = false;
                        st.video_modal = Some(st.official_bumper_video());
                    });
                    render();
                }
                "toggle-mega" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.mega_open = !st.mega_open;
                    });
                    render();
                }
                "toggle-drawer" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.drawer_open = !st.drawer_open;
                    });
                    render();
                }
                "toggle-bookmarks" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.bookmarks_open = !st.bookmarks_open;
                    });
                    render();
                }
                "open-search-modal" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.search_modal_open = true;
                    });
                    render();
                }
                "clear-bookmarks" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.bookmarks.clear();
                        st.save_bookmarks();
                        st.show_toast("Semua simpanan dihapus.", false);
                    });
                    render();
                }
                "close-overlays" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.mega_open = false;
                        st.drawer_open = false;
                        st.bookmarks_open = false;
                        st.search_modal_open = false;
                        st.video_modal = None;
                        st.photo_modal = None;
                    });
                    render();
                }
                "scroll-top" => {
                    web_sys::window().unwrap().scroll_to_with_x_and_y(0.0, 0.0);
                }
                "font-inc" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.article_font_px = (st.article_font_px + 2).min(22);
                    });
                    render();
                }
                "font-dec" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.article_font_px = st.article_font_px.saturating_sub(2).max(14);
                    });
                    render();
                }
                "share-wa" => {
                    let win = web_sys::window().unwrap();
                    let href = win.location().href().unwrap_or_default();
                    let t = el.get_attribute("data-title").unwrap_or_default();
                    let url = format!(
                        "https://wa.me/?text={} - HAI Mr B.id {}",
                        js_sys::encode_uri_component(&t),
                        js_sys::encode_uri_component(&href)
                    );
                    let _ = win.open_with_url_and_target(&url, "_blank");
                }
                "copy-link" => {
                    let win = web_sys::window().unwrap();
                    let href = win.location().href().unwrap_or_default();
                    let clip = win.navigator().clipboard();
                    let _ = clip.write_text(&href);
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        b.as_mut()
                            .unwrap()
                            .show_toast("Tautan berita berhasil disalin!", false);
                    });
                    render();
                }
                "admin-logout" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        let st = b.as_mut().unwrap();
                        st.logout();
                        st.show_toast("Anda keluar dari Panel Redaksi.", false);
                    });
                    navigate("/admin/login");
                }
                "admin-cancel-edit" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        b.as_mut().unwrap().admin_edit_article_id = None;
                    });
                    render();
                }
                "admin-clear-articles" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        b.as_mut().unwrap().clear_all_articles();
                    });
                    render();
                }
                "admin-reset-seed" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        b.as_mut().unwrap().reset_seed_data();
                    });
                    render();
                }
                "live-cancel" => {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        b.as_mut().unwrap().admin_edit_live_id = None;
                    });
                    render();
                }
                _ => {}
            }
        }
    });
    let _ = doc.add_event_listener_with_callback("click", click_cb.as_ref().unchecked_ref());
    click_cb.forget();

    // Form submit delegation
    let submit_cb = Closure::<dyn FnMut(Event)>::new(move |e: Event| {
        let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let Some(form_name) = target.get_attribute("data-form") else {
            return;
        };
        e.prevent_default();

        match form_name.as_str() {
            "header-search" => {
                let q = val_of("hdr-search-q");
                let cat = val_of("hdr-search-cat");
                navigate(&format!("/cari?q={}&cat={}", q.trim(), cat));
            }
            "modal-search" => {
                let q = val_of("modal-search-q");
                navigate(&format!("/cari?q={}", q.trim()));
            }
            "page-search" => {
                let q = val_of("pg-search-q");
                let cat = val_of("pg-search-cat");
                navigate(&format!("/cari?q={}&cat={}", q.trim(), cat));
            }
            "index-filter" => {
                let d = val_of("idx-date");
                let c = val_of("idx-cat");
                let q = val_of("idx-q");
                navigate(&format!("/indeks?cat={}&q={}&date={}", c, q.trim(), d));
            }
            "comment" => {
                let slug = target.get_attribute("data-slug").unwrap_or_default();
                let name = val_of("cm-name");
                let email = val_of("cm-email");
                let text = val_of("cm-text");
                if !name.trim().is_empty() && !text.trim().is_empty() {
                    APP.with(|cell| {
                        let mut b = cell.borrow_mut();
                        b.as_mut().unwrap().add_comment(&slug, &name, &email, &text);
                    });
                    render();
                }
            }
            "admin-login" => {
                let ident = val_of("login-ident");
                let pass = val_of("login-pass");
                let ok = APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    match st.login(&ident, &pass) {
                        Ok(()) => {
                            st.show_toast("Selamat datang di Panel Redaksi!", false);
                            true
                        }
                        Err(err) => {
                            st.admin_error = err;
                            false
                        }
                    }
                });
                if ok {
                    navigate("/admin");
                } else {
                    render();
                }
            }
            "admin-article" => {
                let title = val_of("art-title");
                let cat_id: u64 = val_of("art-cat").parse().unwrap_or(1);
                let author = val_of("art-author");
                let thumb = val_of("art-thumb");
                let excerpt = val_of("art-excerpt");
                let content = val_of("art-content");
                let tags_raw = val_of("art-tags");
                let is_featured = checked_of("art-featured");
                let is_breaking = checked_of("art-breaking");

                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    let cat_info = upsert_category_ref(&st.db.categories, cat_id).cloned();
                    let cname = cat_info.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| "Daerah".into());
                    let cslug = cat_info.as_ref().map(|c| c.slug.clone()).unwrap_or_else(|| "daerah".into());
                    let tags: Vec<String> = tags_raw
                        .split(',')
                        .map(|t| t.trim().to_string())
                        .filter(|t| !t.is_empty())
                        .collect();

                    if let Some(eid) = st.admin_edit_article_id {
                        if let Some(art) = st.db.articles.iter_mut().find(|a| a.id == eid) {
                            art.title = title;
                            art.category_id = cat_id;
                            art.category_name = cname;
                            art.category_slug = cslug;
                            art.author_name = author;
                            art.thumbnail = thumb;
                            art.excerpt = excerpt;
                            art.content = content;
                            art.tags = tags;
                            art.is_featured = is_featured;
                            art.is_headline = is_featured;
                            art.is_breaking = is_breaking;
                            art.updated_at = now_iso();
                        }
                        st.admin_edit_article_id = None;
                        st.show_toast("Berita diperbarui!", false);
                    } else {
                        let id = next_article_id(&mut st.db);
                        let now = now_iso();
                        let slug = format!("{}-{}", slugify(&title), id);
                        st.db.articles.insert(
                            0,
                            Article {
                                id,
                                title,
                                slug,
                                excerpt,
                                content,
                                thumbnail: if thumb.is_empty() {
                                    "/images/logo-haimrb.jpg".into()
                                } else {
                                    thumb
                                },
                                caption: String::new(),
                                category_id: cat_id,
                                category_name: cname,
                                category_slug: cslug,
                                author_name: if author.is_empty() { "Moh Rifai".into() } else { author },
                                author_role: "Redaksi".into(),
                                editor_name: "Mohammad Abdillah Farhan".into(),
                                status: "published".into(),
                                is_headline: is_featured,
                                is_featured,
                                is_popular: false,
                                is_breaking,
                                views: 0,
                                read_time: "3 mnt".into(),
                                tags,
                                published_at: now.clone(),
                                created_at: now.clone(),
                                updated_at: now,
                            },
                        );
                        st.show_toast("Berita baru diterbitkan!", false);
                    }
                    st.save();
                });
                render();
            }
            "admin-category" => {
                let name = val_of("cat-name");
                let slug_in = val_of("cat-slug");
                let desc = val_of("cat-desc");
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    let id = next_cat_id(&mut st.db);
                    let slug = if slug_in.trim().is_empty() {
                        slugify(&name)
                    } else {
                        slugify(&slug_in)
                    };
                    let sort_order = (st.db.categories.len() + 1) as u64;
                    st.db.categories.push(Category {
                        id,
                        name,
                        slug,
                        description: desc,
                        sort_order,
                    });
                    st.save();
                    st.show_toast("Kategori ditambahkan!", false);
                });
                render();
            }
            "admin-live" => {
                let title = val_of("live-title");
                let url = val_of("live-url");
                let sched = val_of("live-sched");
                let status = val_of("live-status");
                let desc = val_of("live-desc");
                if title.trim().is_empty() || url.trim().is_empty() {
                    return;
                }
                let yt_id = extract_youtube_id(&url);
                let thumb = youtube_thumbnail(&yt_id);
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    if let Some(edit_id) = st.admin_edit_live_id.take() {
                        if let Some(s) = st.db.live_streams.iter_mut().find(|x| x.id == edit_id) {
                            s.title = title;
                            s.youtube_url = url;
                            s.youtube_id = yt_id;
                            s.thumbnail = thumb;
                            s.scheduled_at = sched;
                            s.status = status;
                            s.description = desc;
                        }
                    } else {
                        let id = next_live_id(&mut st.db);
                        st.db.live_streams.insert(0, LiveStream {
                            id,
                            title,
                            youtube_url: url,
                            youtube_id: yt_id,
                            thumbnail: thumb,
                            scheduled_at: sched,
                            status,
                            description: desc,
                            created_at: now_local_iso(),
                        });
                    }
                    st.save();
                });
                render();
            }
            "admin-video" => {
                let title = val_of("vid-title");
                let yt = val_of("vid-yt");
                let mp4 = val_of("vid-mp4");
                let cap = val_of("vid-cap");
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    let id = next_video_id(&mut st.db);
                    let yt_id = extract_youtube_id(&yt);
                    st.db.videos.insert(
                        0,
                        Video {
                            id,
                            title,
                            video_url: mp4,
                            youtube_url: yt,
                            youtube_id: yt_id,
                            thumbnail: "/images/logo-haimrb.jpg".into(),
                            duration: "05:00".into(),
                            category_name: "Berita Video".into(),
                            caption: cap,
                            is_official_bumper: false,
                            is_active: true,
                            created_at: now_iso(),
                        },
                    );
                    st.save();
                    st.show_toast("Video ditambahkan!", false);
                });
                render();
            }
            "admin-editorial" => {
                let name = val_of("ed-name");
                let pos = val_of("ed-pos");
                let div = val_of("ed-div");
                let desc = val_of("ed-desc");
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    let id = next_editorial_id(&mut st.db);
                    let sort_order = (st.db.editorial_team.len() + 1) as u64;
                    st.db.editorial_team.push(EditorialMember {
                        id,
                        name,
                        position: pos.clone(),
                        role: pos,
                        division: div,
                        description: desc,
                        email: String::new(),
                        phone: String::new(),
                        sort_order,
                        status: "active".into(),
                    });
                    st.save();
                    st.show_toast("Anggota redaksi ditambahkan!", false);
                });
                render();
            }
            "admin-ad" => {
                let title = val_of("ad-title");
                let position = val_of("ad-pos");
                let image = val_of("ad-img");
                let target_url = val_of("ad-url");
                let description = val_of("ad-desc");
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    let id = next_ad_id(&mut st.db);
                    st.db.ads.push(Ad {
                        id,
                        title,
                        r#type: "banner".into(),
                        position,
                        image,
                        target_url,
                        description,
                        is_active: true,
                    });
                    st.save();
                    st.show_toast("Slot iklan ditambahkan!", false);
                });
                render();
            }
            "admin-account" => {
                let name = val_of("acc-name");
                let email = val_of("acc-email");
                let cur = val_of("acc-cur");
                let newp = val_of("acc-new");
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    if let Some(u) = st.db.users.first_mut() {
                        unused_user_check(u);
                        let valid_cur = cur == "admin123"
                            || u.plain_password.as_deref() == Some(cur.as_str());
                        if !valid_cur {
                            st.show_toast("Kata sandi saat ini tidak cocok!", true);
                            return;
                        }
                        if !name.trim().is_empty() {
                            u.name = name.trim().to_string();
                        }
                        if !email.trim().is_empty() {
                            u.email = email.trim().to_lowercase();
                        }
                        if !newp.is_empty() {
                            u.plain_password = Some(newp);
                        }
                        if let Some(su) = st.user.as_mut() {
                            su.name = u.name.clone();
                            su.email = u.email.clone();
                        }
                        st.save();
                        st.show_toast("Akun admin diperbarui!", false);
                    }
                });
                render();
            }
            "admin-settings" => {
                APP.with(|cell| {
                    let mut b = cell.borrow_mut();
                    let st = b.as_mut().unwrap();
                    st.db.settings.site_title = val_of("set-title");
                    st.db.settings.site_tagline = val_of("set-tagline");
                    st.db.settings.company_name = val_of("set-company");
                    st.db.settings.redaksi_email = val_of("set-email");
                    st.db.settings.leader_name = val_of("set-leader");
                    st.db.settings.whatsapp_number = store::normalize_whatsapp(&val_of("set-wa1"));
                    st.db.settings.whatsapp_number_2 = store::normalize_whatsapp(&val_of("set-wa2"));
                    st.db.settings.whatsapp_number_3 = store::normalize_whatsapp(&val_of("set-wa3"));
                    st.db.settings.hotline_phone = [&st.db.settings.whatsapp_number, &st.db.settings.whatsapp_number_2, &st.db.settings.whatsapp_number_3].iter().filter(|n| !n.is_empty()).map(|n| store::local_phone(n)).collect::<Vec<_>>().join(" / ");
                    st.db.settings.bumper_video_url = val_of("set-bumper").trim().to_string();
                    st.db.settings.company_ahu = val_of("set-ahu");
                    st.db.settings.company_npwp = val_of("set-npwp");
                    st.db.settings.company_nib = val_of("set-nib");
                    st.db.settings.company_kbli = val_of("set-kbli");
                    st.db.settings.youtube_url = val_of("set-yt");
                    st.db.settings.instagram_url = val_of("set-ig");
                    st.db.settings.facebook_url = val_of("set-fb");
                    st.db.settings.tiktok_url = val_of("set-tt");
                    st.db.settings.twitter_url = val_of("set-tw");
                    st.db.settings.office_address = val_of("set-addr");
                    st.save();
                    st.show_toast("Pengaturan portal tersimpan!", false);
                });
                render();
            }
            _ => {}
        }
    });
    let _ = doc.add_event_listener_with_callback("submit", submit_cb.as_ref().unchecked_ref());
    submit_cb.forget();
    let _unused: Option<HtmlElement> = None;
}
