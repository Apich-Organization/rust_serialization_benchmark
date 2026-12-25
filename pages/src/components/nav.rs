//! Primary navigation bar, theme/language toggles, and client-side router.

use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use wasm_bindgen::JsCast;

use crate::components::ui::Icon;
use crate::i18n::Lang;
use crate::route::Route;
use crate::site::{DOCS_SITE, GITHUB_REPO, ORG_URL};

#[component]
pub fn Nav() -> impl IntoView {
    let current = expect_context::<RwSignal<Route>>();
    let menu_open = RwSignal::new(false);

    let section = move || current.get().nav_section();
    let lang = move || current.get().lang();

    Effect::new(move |_| {
        current.get();
        menu_open.set(false);
    });

    let switch_lang_href = move || {
        let r = current.get();
        r.with_lang(r.lang().other()).path().to_string()
    };

    view! {
        <header class="nav" id="site-nav" class:open=move || menu_open.get()>
            <div class="nav-inner">
                <a class="brand" href=move || Route::Home(lang()).path() aria-label="Apich Benchmarks — home">
                    <span class="brand-text">
                        <span class="brand-name">"Apich"</span>
                        <span class="brand-sub">"Benchmarks"</span>
                    </span>
                </a>

                <nav class="nav-links" aria-label="Primary">
                    <a
                        class="nav-link"
                        href=move || Route::Home(lang()).path()
                        class:active=move || section() == "home"
                    >
                        {move || lang().t("Hub", "总览")}
                    </a>
                    <a
                        class="nav-link"
                        href=move || Route::Serialization(lang()).path()
                        class:active=move || section() == "serialization"
                    >
                        {move || lang().t("Serialization", "序列化")}
                    </a>
                    <a
                        class="nav-link"
                        href=move || Route::Datasets(lang()).path()
                        class:active=move || section() == "datasets"
                    >
                        {move || lang().t("Datasets", "数据集")}
                    </a>
                    <a
                        class="nav-link"
                        href=move || Route::Methodology(lang()).path()
                        class:active=move || section() == "methodology"
                    >
                        {move || lang().t("Methodology", "评测方法")}
                    </a>
                    <a class="nav-link nav-link--ext" href=ORG_URL target="_blank" rel="noopener noreferrer">
                        "apich.org"
                        <Icon name="arrow-up-right" class="icon-xs" />
                    </a>
                    <a class="nav-link nav-link--ext" href=DOCS_SITE target="_blank" rel="noopener noreferrer">
                        {move || lang().t("Docs", "文档")}
                        <Icon name="arrow-up-right" class="icon-xs" />
                    </a>
                </nav>

                <div class="nav-actions">
                    <a
                        class="btn btn-ghost btn-sm lang-toggle"
                        href=switch_lang_href
                        aria-label=move || lang().t("切换到简体中文", "Switch to English")
                    >
                        {move || lang().t("中文", "EN")}
                    </a>
                    <button
                        class="icon-btn theme-toggle"
                        type="button"
                        aria-label="Switch between light and dark theme"
                        title="Switch between light and dark theme"
                        on:click=move |_| toggle_theme()
                    >
                        <Icon name="sun" class="icon-sun" />
                        <Icon name="moon" class="icon-moon" />
                    </button>
                    <a
                        class="icon-btn nav-gh"
                        href=GITHUB_REPO
                        target="_blank"
                        rel="noopener noreferrer"
                        aria-label="GitHub Repository"
                        title="GitHub"
                    >
                        <Icon name="github" />
                    </a>
                    <button
                        class="icon-btn nav-burger"
                        type="button"
                        aria-label="Menu"
                        aria-expanded=move || menu_open.get().to_string()
                        aria-controls="nav-drawer"
                        on:click=move |_| menu_open.update(|v| *v = !*v)
                    >
                        <Icon name="menu" class="icon-menu" />
                        <Icon name="close" class="icon-close" />
                    </button>
                </div>
            </div>

            <div id="nav-drawer" class="nav-drawer" class:open=move || menu_open.get()>
                <a class="drawer-link" href=move || Route::Home(lang()).path() on:click=move |_| menu_open.set(false)>
                    {move || lang().t("Hub", "总览")}
                </a>
                <a class="drawer-link" href=move || Route::Serialization(lang()).path() on:click=move |_| menu_open.set(false)>
                    {move || lang().t("Serialization", "序列化")}
                </a>
                <a class="drawer-link" href=move || Route::Datasets(lang()).path() on:click=move |_| menu_open.set(false)>
                    {move || lang().t("Datasets", "数据集")}
                </a>
                <a class="drawer-link" href=move || Route::Methodology(lang()).path() on:click=move |_| menu_open.set(false)>
                    {move || lang().t("Methodology", "评测方法")}
                </a>
                <a class="drawer-link" href=switch_lang_href on:click=move |_| menu_open.set(false)>
                    {move || if lang() == Lang::En { "简体中文" } else { "English" }}
                </a>
                <div class="drawer-foot">
                    <a class="btn btn-ghost btn-sm" href=GITHUB_REPO target="_blank" rel="noopener noreferrer">
                        <Icon name="github" />"GitHub"
                    </a>
                    <a class="btn btn-primary btn-sm" href=ORG_URL target="_blank" rel="noopener noreferrer">
                        "apich.org"
                    </a>
                </div>
            </div>
        </header>
    }
}

fn toggle_theme() {
    #[cfg(feature = "hydrate")]
    {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let Some(root) = document.document_element() else {
            return;
        };
        let current = root
            .get_attribute("data-theme")
            .unwrap_or_else(|| "light".into());
        let next = if current == "dark" { "light" } else { "dark" };
        let _ = root.set_attribute("data-theme", next);
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item("apich-theme", next);
        }
        if let Ok(Some(meta)) = document.query_selector("meta[name=\"theme-color\"]") {
            let color = if next == "dark" { "#05070f" } else { "#f3f6fc" };
            let _ = meta.set_attribute("content", color);
        }
    }
}

#[cfg(feature = "hydrate")]
pub fn install_client_router(current: RwSignal<Route>) {
    use wasm_bindgen::prelude::*;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };

    let click_current = current;
    let on_click =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |ev: web_sys::MouseEvent| {
            if ev.default_prevented()
                || ev.button() != 0
                || ev.meta_key()
                || ev.ctrl_key()
                || ev.shift_key()
                || ev.alt_key()
            {
                return;
            }
            let Some(target) = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            else {
                return;
            };

            if let Ok(Some(btn)) = target.closest("[data-copy]") {
                if let Some(text) = btn.get_attribute("data-copy") {
                    copy_to_clipboard(&btn, &text);
                    ev.prevent_default();
                    return;
                }
            }

            let Ok(Some(anchor)) = target.closest("a[href]") else {
                return;
            };
            if let Some(t) = anchor.get_attribute("target") {
                if t != "_self" {
                    return;
                }
            }
            if anchor.has_attribute("download") {
                return;
            }
            let Some(href) = anchor.get_attribute("href") else {
                return;
            };
            if href.starts_with('#') || href.starts_with("mailto:") || href.starts_with("tel:") {
                return;
            }
            let path = if let Some(rest) = href.strip_prefix("https://benchmark.apich.org") {
                rest.to_string()
            } else if href.starts_with('/') {
                href.clone()
            } else {
                return;
            };

            if matches!(Route::from_path(&path), Route::NotFound(_)) {
                return;
            }
            ev.prevent_default();
            push_route(click_current, &path);
        });
    let _ = document.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref());
    on_click.forget();

    let pop_current = current;
    let on_pop = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
        let path = crate::client_path();
        pop_current.set(Route::from_path(&path));
        after_navigation(false);
    });
    let _ = window.add_event_listener_with_callback("popstate", on_pop.as_ref().unchecked_ref());
    on_pop.forget();

    let nav = document.get_element_by_id("site-nav");
    let to_top = document.get_element_by_id("to-top");
    let on_scroll = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
        let y = web_sys::window()
            .and_then(|w| w.scroll_y().ok())
            .unwrap_or(0.0);
        if let Some(nav) = &nav {
            let list = nav.class_list();
            if y > 8.0 {
                let _ = list.add_1("scrolled");
            } else {
                let _ = list.remove_1("scrolled");
            }
        }
        if let Some(top) = &to_top {
            let list = top.class_list();
            if y > 700.0 {
                let _ = list.add_1("visible");
            } else {
                let _ = list.remove_1("visible");
            }
        }
    });
    let _ = window.add_event_listener_with_callback("scroll", on_scroll.as_ref().unchecked_ref());
    on_scroll.forget();

    after_navigation(false);
}

#[cfg(feature = "hydrate")]
fn copy_to_clipboard(btn: &web_sys::Element, text: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.navigator().clipboard().write_text(text);
        let _ = btn.class_list().add_1("done");
    }
}

#[cfg(feature = "hydrate")]
pub fn push_route(current: RwSignal<Route>, path: &str) {
    use wasm_bindgen::JsValue;
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Ok(history) = window.history() {
        let _ = history.push_state_with_url(&JsValue::NULL, "", Some(path));
    }
    current.set(Route::from_path(path));
    after_navigation(true);
}

#[cfg(feature = "hydrate")]
fn after_navigation(scroll: bool) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let route = Route::from_path(&crate::client_path());

    if let Some(root) = document.document_element() {
        let _ = root.set_attribute("lang", route.lang().code());
    }

    if scroll {
        window.scroll_to_with_x_and_y(0.0, 0.0);
        if let Some(main) = document.get_element_by_id("main") {
            if let Some(el) = main.dyn_into::<web_sys::HtmlElement>().ok() {
                let _ = el.focus();
            }
        }
    }

    crate::meta::apply_client(&document, route);
}
