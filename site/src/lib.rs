pub mod app;
pub mod built_site;
pub mod finalize;
pub mod i18n;
pub mod layout;
pub mod links;
pub mod pages;
#[cfg(feature = "ssr")]
pub mod serve;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_islands();
}
