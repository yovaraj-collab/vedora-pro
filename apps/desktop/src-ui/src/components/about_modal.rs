use crate::brand;
use crate::i18n::use_i18n;
use crate::icons::*;
use crate::tauri_api;
use leptos::prelude::*;

const LICENSE_TEXT: &str = include_str!("../../../../../LICENSE");

#[component]
pub fn AboutModal(open: ReadSignal<bool>, set_open: WriteSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let (error, set_error) = signal::<Option<String>>(None);

    let open_link = move |id: &'static str| {
        set_error.set(None);
        leptos::task::spawn_local(async move {
            if let Err(err) = tauri_api::open_link(id).await {
                set_error.try_set(Some(err));
            }
        });
    };

    view! {
        <Show when=move || open.get()>
            <div class="modal-backdrop" on:click=move |_| set_open.set(false)>
                <div
                    class="modal about-modal"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="about-title"
                    on:click=move |e| e.stop_propagation()
                >
                    <button
                        type="button"
                        class="mini-btn about-close"
                        aria-label=move || i18n.t("common.close", "Close")
                        on:click=move |_| set_open.set(false)
                    >
                        {svg_icon(IC_X, 15, "currentColor")}
                    </button>

                    <div class="about-head">
                        <img src="/logo.webp" alt="" width="76" height="76" />
                        <div>
                            <h3 id="about-title" class="brand-name">"VEDORA "<b>"PRO"</b></h3>
                            <p class="about-tagline">{brand::TAGLINE}</p>
                            <p class="about-version">
                                {move || i18n.tf(
                                    "about.version",
                                    "Version {version}",
                                    &[("version", env!("CARGO_PKG_VERSION"))],
                                )}
                            </p>
                        </div>
                    </div>

                    <div class="about-author">
                        <span>{move || i18n.t("about.author", "Author")}</span>
                        <button type="button" class="about-link" on:click=move |_| open_link("author")>
                            {brand::AUTHOR_NAME}" · LinkedIn"
                        </button>
                    </div>

                    <button type="button" class="btn btn-primary about-coffee" on:click=move |_| open_link("coffee")>
                        {svg_icon(IC_COFFEE, 16, "currentColor")}
                        <span>{move || i18n.t("about.coffee", "Buy me a coffee")}</span>
                    </button>

                    {move || error.get().map(|err| view! { <p class="about-error">{err}</p> })}

                    <p class="about-credit">
                        {move || i18n.t("about.based_on", "Built on the open-source project")}" "
                        <button type="button" class="about-link" on:click=move |_| open_link("upstream")>
                            {brand::UPSTREAM_NAME}
                        </button>
                        ". "{brand::UPSTREAM_COPYRIGHT}"."
                    </p>
                    <details class="about-license">
                        <summary>{move || i18n.t("about.license", "Licence (MIT)")}</summary>
                        <pre>{LICENSE_TEXT}</pre>
                    </details>
                </div>
            </div>
        </Show>
    }
}
