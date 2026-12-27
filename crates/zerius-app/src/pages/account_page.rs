use dioxus::prelude::*;

use crate::components::{IconLogOut, IconPalette, IconRotateCcw};
use crate::routes::Route;
use crate::state::AppState;

#[component]
pub fn AccountPage() -> Element {
    let mut state = use_context::<AppState>();
    let nav = use_navigator();

    let session = state.session.read().clone();
    let Some(sess) = session else {
        return rsx! {};
    };

    let mut display_name = use_signal(|| sess.user.display_name.clone());
    let mut saving = use_signal(|| false);

    let cfg = state.client.read().config().clone();
    let prefs = state.prefs.read().clone();

    let initial = sess
        .user
        .display_name
        .chars()
        .next()
        .unwrap_or('S')
        .to_ascii_uppercase()
        .to_string();

    let on_save = move |evt: FormEvent| {
        evt.prevent_default();
        if *saving.read() {
            return;
        }
        let name = display_name.read().trim().to_string();
        let user_id = sess.user.id;
        saving.set(true);
        spawn(async move {
            let Ok(token) = state.ensure_access_token().await else {
                saving.set(false);
                return;
            };
            let client = state.client.read().clone();
            match client.update_profile_name(&token, user_id, &name).await {
                Ok(_) => {
                    if let Some(mut updated) = state.session.read().clone() {
                        updated.user.display_name = name;
                        state.apply_session(updated);
                    }
                    state.set_notice("Display name updated.");
                }
                Err(e) => state.set_error(e.display_message()),
            }
            saving.set(false);
        });
    };

    let on_sign_out = move |_| {
        spawn(async move {
            let client = state.client.read().clone();
            let token = state.session.read().as_ref().map(|s| s.access_token.clone());
            if let Some(t) = token {
                let _ = client.sign_out(&t).await;
            }
            state.clear_local_session();
            nav.replace(Route::Login {});
        });
    };

    rsx! {
        div { class: "page-header",
            div {
                h1 { class: "page-title", "Account" }
                p { class: "page-subtitle", "Manage your profile, workspace style, and session." }
            }
        }

        // Profile card
        div { class: "card", style: "max-width:620px;margin-bottom:18px;",
            div { class: "row-gap", style: "margin-bottom:16px;",
                div { class: "avatar-circle", style: "width:48px;height:48px;font-size:18px;", "{initial}" }
                div {
                    h2 { style: "margin:0;font-size:17px;font-weight:740;", "{sess.user.display_name}" }
                    span { class: "muted", "{sess.user.email}" }
                }
            }
            form { onsubmit: on_save,
                div { class: "field",
                    label { "Display name (shown on shared links)" }
                    input {
                        class: "input",
                        value: "{display_name}",
                        oninput: move |e| display_name.set(e.value()),
                    }
                }
                div { class: "field",
                    label { "Email address" }
                    input {
                        class: "input",
                        value: "{sess.user.email}",
                        disabled: true,
                    }
                }
                button {
                    r#type: "submit",
                    class: "btn btn-primary",
                    disabled: *saving.read(),
                    if *saving.read() { "Saving…" } else { "Save Profile" }
                }
            }
        }

        // Appearance summary card (full controls live in Customize Studio)
        div { class: "card", style: "max-width:620px;margin-bottom:18px;",
            div { class: "row-between",
                div {
                    h2 { style: "margin:0 0 6px;font-size:17px;font-weight:740;", "Appearance & Layout" }
                    div { class: "row-gap",
                        span { class: "badge",
                            span { class: "subject-dot", style: "background:{prefs.accent_hex};" }
                            "{prefs.accent_hex.to_uppercase()}"
                        }
                        span { class: "badge", "{prefs.theme.label()}" }
                        span { class: "badge", "{prefs.card_style.as_str()}" }
                        span { class: "badge", "{prefs.density.as_str()}" }
                    }
                }
                div { class: "row-gap",
                    button {
                        r#type: "button",
                        class: "btn btn-secondary btn-sm",
                        onclick: move |_| state.customize_open.set(true),
                        IconPalette { size: 14 }
                        "Customize Studio"
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-sm",
                        title: "Reset visual defaults",
                        onclick: move |_| state.reset_prefs(),
                        IconRotateCcw { size: 14 }
                        "Reset"
                    }
                }
            }
        }

        // Session card (sole Sign Out location)
        div { class: "card", style: "max-width:620px;",
            div { class: "row-between",
                div {
                    h2 { style: "margin:0 0 2px;font-size:17px;font-weight:740;", "Session" }
                    span { class: "muted", "Signed in on this device." }
                }
                button {
                    r#type: "button",
                    class: "btn btn-danger",
                    onclick: on_sign_out,
                    IconLogOut { size: 15 }
                    "Sign Out"
                }
            }

            details { class: "tech-details",
                summary { "Connection details" }
                div { class: "tech-details-body",
                    div {
                        strong { "Supabase URL: " }
                        code { "{cfg.url}" }
                    }
                    div {
                        strong { "Share Link Origin: " }
                        code { "{cfg.share_base_url}" }
                    }
                }
            }
        }
    }
}
