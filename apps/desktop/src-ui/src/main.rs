#![forbid(unsafe_code)]

mod app;
#[path = "../../brand.rs"]
mod brand;
mod components;
mod i18n;
mod icons;
mod tauri_api;
mod types;

fn main() {
    console_error_panic_hook::set_once();
    // Lets the stylesheet hide what a phone cannot do (`.desktop-only`).
    if tauri_api::is_android()
        && let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("data-platform", "android");
    }
    leptos::mount::mount_to_body(app::App);
}
