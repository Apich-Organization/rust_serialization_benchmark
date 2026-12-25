//! Apich Benchmarks web application (Leptos 0.8 SSR + Hydrate).
#![recursion_limit = "256"]

pub mod components;
pub mod data;
pub mod i18n;
pub mod meta;
pub mod pages;
pub mod route;
pub mod site;

use leptos::prelude::*;
use route::Route;

use crate::components::{footer::Footer, nav::Nav};

#[component]
pub fn App(initial: Route) -> impl IntoView {
    let current = RwSignal::new(initial);
    provide_context(current);

    #[cfg(feature = "hydrate")]
    crate::components::nav::install_client_router(current);

    view! {
        <a class="skip-link" href="#main">
            {move || current.get().lang().t("Skip to main content", "跳到正文")}
        </a>
        <Nav />
        <main id="main" tabindex="-1">
            {move || pages::page_view(current.get())}
        </main>
        <Footer />
        <a class="to-top" id="to-top" href="#top" aria-label="Back to top">
            <span aria-hidden="true">"↑"</span>
        </a>
    }
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let initial = route::Route::from_path(&client_path());
    leptos::mount::hydrate_body(move || view! { <App initial=initial /> });
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("data-hydrated", "true");
    }
}

#[cfg(feature = "hydrate")]
pub fn client_path() -> String {
    web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string())
}
