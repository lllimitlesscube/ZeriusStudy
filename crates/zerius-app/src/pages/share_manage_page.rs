use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{format_due_display, validate_share_link_draft, ShareLinkDraft, ShareLinkStatus};

use crate::components::{
    IconAlert, IconCalendar, IconCheck, IconCheckCircle, IconClock, IconCopy, IconExternalLink,
    IconFile, IconPlus, IconShare, IconTrash,
};
use crate::platform;
use crate::routes::Route;
use crate::state::AppState;

#[component]
pub fn ShareManagePage() -> Element {
    let state = use_context::<AppState>();
    let nav = use_navigator();

    let mut label = use_signal(|| "Friends — Current Term".to_string());
    let mut include_timetable = use_signal(|| true);
    let mut include_tasks = use_signal(|| true);
    let mut include_files = use_signal(|| true);
    let mut expires_local = use_signal(String::new);
    let mut creating = use_signal(|| false);
    let mut form_error = use_signal(|| Option::<String>::None);
    let mut copied_id = use_signal(|| Option::<Uuid>::None);
    let mut confirm_revoke_id = use_signal(|| Option::<Uuid>::None);

    let links = state.share_links.read().clone();
    let client_snapshot = state.client.read().clone();
    let now_ts = chrono::Utc::now().timestamp();
    let selected_count = usize::from(*include_timetable.read())
        + usize::from(*include_tasks.read())
        + usize::from(*include_files.read());

    let on_create = move |evt: FormEvent| {
        evt.prevent_default();
        if *creating.read() {
            return;
        }
        let exp = expires_local.read().trim().to_string();
        let draft = ShareLinkDraft {
            label: label.read().clone(),
            include_timetable: *include_timetable.read(),
            include_tasks: *include_tasks.read(),
            include_files: *include_files.read(),
            expires_at: if exp.is_empty() { None } else { Some(exp) },
        };
        if let Err(err) = validate_share_link_draft(&draft) {
            form_error.set(Some(err.to_string()));
            return;
        }

        form_error.set(None);
        creating.set(true);
        spawn(async move {
            let token = match state.ensure_access_token().await {
                Ok(t) => t,
                Err(e) => {
                    form_error.set(Some(e.display_message()));
                    creating.set(false);
                    return;
                }
            };
            let client = state.client.read().clone();
            match client.create_share_link(&token, &draft).await {
                Ok(_) => {
                    expires_local.set(String::new());
                    state.reload_all().await;
                    state.set_notice("Share link created! Copy it below to send to friends.");
                }
                Err(e) => form_error.set(Some(e.display_message())),
            }
            creating.set(false);
        });
    };

    rsx! {
        div { class: "page-header",
            div {
                h1 { class: "page-title", "Share Links" }
                p { class: "page-subtitle",
                    "Create read-only public links so friends can view your timetable, homework, and files in any browser — no login required."
                }
            }
        }

        div { class: "share-layout",
            // Create link card
            div { class: "card",
                h2 { style: "margin:0 0 14px;font-size:17px;font-weight:740;", "Create a Share Link" }

                if let Some(msg) = form_error.read().as_ref() {
                    div { class: "alert alert-error",
                        IconAlert { size: 16 }
                        div { class: "alert-body", "{msg}" }
                    }
                }

                form { onsubmit: on_create,
                    div { class: "field",
                        label { "Label *" }
                        input {
                            class: "input",
                            placeholder: "e.g. Study group",
                            value: "{label}",
                            oninput: move |e| label.set(e.value()),
                        }
                    }

                    div { class: "field",
                        label { "Expires at (optional)" }
                        input {
                            class: "input",
                            r#type: "datetime-local",
                            value: "{expires_local}",
                            oninput: move |e| expires_local.set(e.value()),
                        }
                    }

                    div { class: "field",
                        div { class: "scope-field-header",
                            label { "Include in shared view" }
                            span {
                                class: if selected_count == 0 { "scope-count warn" } else { "scope-count" },
                                "{selected_count} of 3 selected"
                            }
                        }
                        div { class: "scope-list",
                            label {
                                class: if *include_timetable.read() { "scope-item checked" } else { "scope-item" },
                                input {
                                    class: "scope-input",
                                    r#type: "checkbox",
                                    checked: *include_timetable.read(),
                                    onchange: move |e| include_timetable.set(e.checked()),
                                }
                                span { class: "scope-icon", IconCalendar { size: 15 } }
                                div { class: "scope-copy",
                                    span { class: "scope-title", "Timetable" }
                                    span { class: "scope-desc", "Weekly class schedule" }
                                }
                                span {
                                    class: if *include_timetable.read() { "custom-checkbox checked" } else { "custom-checkbox" },
                                    aria_hidden: "true",
                                    if *include_timetable.read() {
                                        IconCheck { size: 12 }
                                    }
                                }
                            }
                            label {
                                class: if *include_tasks.read() { "scope-item checked" } else { "scope-item" },
                                input {
                                    class: "scope-input",
                                    r#type: "checkbox",
                                    checked: *include_tasks.read(),
                                    onchange: move |e| include_tasks.set(e.checked()),
                                }
                                span { class: "scope-icon", IconCheckCircle { size: 15 } }
                                div { class: "scope-copy",
                                    span { class: "scope-title", "Tasks" }
                                    span { class: "scope-desc", "Homework & due dates" }
                                }
                                span {
                                    class: if *include_tasks.read() { "custom-checkbox checked" } else { "custom-checkbox" },
                                    aria_hidden: "true",
                                    if *include_tasks.read() {
                                        IconCheck { size: 12 }
                                    }
                                }
                            }
                            label {
                                class: if *include_files.read() { "scope-item checked" } else { "scope-item" },
                                input {
                                    class: "scope-input",
                                    r#type: "checkbox",
                                    checked: *include_files.read(),
                                    onchange: move |e| include_files.set(e.checked()),
                                }
                                span { class: "scope-icon", IconFile { size: 15 } }
                                div { class: "scope-copy",
                                    span { class: "scope-title", "Files" }
                                    span { class: "scope-desc", "Notes, slides & PDFs" }
                                }
                                span {
                                    class: if *include_files.read() { "custom-checkbox checked" } else { "custom-checkbox" },
                                    aria_hidden: "true",
                                    if *include_files.read() {
                                        IconCheck { size: 12 }
                                    }
                                }
                            }
                        }
                    }

                    p { class: "muted", style: "margin:0 0 14px;",
                        "Friends open active links in read-only mode with no account required. Revoke access anytime."
                    }

                    button {
                        r#type: "submit",
                        class: "btn btn-primary btn-block",
                        disabled: *creating.read(),
                        IconPlus { size: 15 }
                        if *creating.read() { "Creating…" } else { "Create Share Link" }
                    }
                }
            }

            // Existing links list
            div {
                h2 { style: "margin:0 0 12px;font-size:18px;font-weight:740;",
                    "Your Share Links ({links.len()})"
                }

                if links.is_empty() {
                    div { class: "empty-state",
                        div { class: "empty-icon", IconShare { size: 22 } }
                        h3 { class: "empty-title", "No share links yet" }
                        p { class: "empty-desc", style: "margin-bottom:0;",
                            "Generate a link on the left whenever you want to share your schedule or files with classmates."
                        }
                    }
                } else {
                    div { class: "task-list",
                        for link in links {
                            {
                                let lid = link.id;
                                let status = link.status(now_ts);
                                let badge_cls = match status {
                                    ShareLinkStatus::Active => "badge badge-success",
                                    ShareLinkStatus::Expired => "badge badge-warning",
                                    ShareLinkStatus::Revoked => "badge badge-danger",
                                };
                                let share_url = client_snapshot.share_url_for_token(&link.token);
                                let url_for_copy = share_url.clone();
                                let token_for_open = link.token.clone();
                                let is_copied = *copied_id.read() == Some(lid);
                                let confirming_revoke = *confirm_revoke_id.read() == Some(lid);

                                let card_cls = if status == ShareLinkStatus::Active {
                                    "card card-compact"
                                } else {
                                    "card card-compact card-dimmed"
                                };

                                rsx! {
                                    div { key: "{lid}", class: "{card_cls}",
                                        div { class: "row-between", style: "margin-bottom:10px;",
                                            div { class: "row-gap",
                                                strong { style: "font-size:15px;", "{link.label}" }
                                                span { class: "{badge_cls}", "{status.label()}" }
                                                if link.include_timetable {
                                                    span { class: "badge", "Timetable" }
                                                }
                                                if link.include_tasks {
                                                    span { class: "badge", "Tasks" }
                                                }
                                                if link.include_files {
                                                    span { class: "badge", "Files" }
                                                }
                                            }
                                            if let Some(exp) = link.expires_at.as_deref() {
                                                span { class: "muted", style: "display:inline-flex;align-items:center;gap:4px;",
                                                    IconClock { size: 12 }
                                                    "Expires {format_due_display(exp)}"
                                                }
                                            }
                                        }

                                        div { class: "share-url-box", style: "margin-bottom:12px;",
                                            span { style: "flex:1;", "{share_url}" }
                                        }

                                        div { class: "row-between",
                                            div { class: "row-gap",
                                                if status == ShareLinkStatus::Active {
                                                    button {
                                                        r#type: "button",
                                                        class: "btn btn-primary btn-sm",
                                                        onclick: move |_| {
                                                            let u = url_for_copy.clone();
                                                            spawn(async move {
                                                                if platform::copy_to_clipboard(&u).await {
                                                                    copied_id.set(Some(lid));
                                                                    state.set_notice("Share link copied to clipboard.");
                                                                } else {
                                                                    state.set_error("Could not access clipboard — copy the URL manually.");
                                                                }
                                                            });
                                                        },
                                                        if is_copied {
                                                            IconCheck { size: 13 }
                                                            "Copied!"
                                                        } else {
                                                            IconCopy { size: 13 }
                                                            "Copy Link"
                                                        }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "btn btn-secondary btn-sm",
                                                        onclick: move |_| {
                                                            nav.push(Route::SharedView { token: token_for_open.clone() });
                                                        },
                                                        IconExternalLink { size: 13 }
                                                        "Preview"
                                                    }
                                                }
                                            }
                                            div { class: "row-gap",
                                                if status == ShareLinkStatus::Active {
                                                    if confirming_revoke {
                                                        button {
                                                            r#type: "button",
                                                            class: "btn btn-danger btn-sm",
                                                            onclick: move |_| {
                                                                confirm_revoke_id.set(None);
                                                                spawn(async move {
                                                                    let Ok(token) = state.ensure_access_token().await else { return; };
                                                                    let client = state.client.read().clone();
                                                                    match client.revoke_share_link(&token, lid).await {
                                                                        Ok(_) => {
                                                                            state.reload_all().await;
                                                                            state.set_notice("Share link revoked immediately.");
                                                                        }
                                                                        Err(e) => state.set_error(e.display_message()),
                                                                    }
                                                                });
                                                            },
                                                            "Confirm Revoke"
                                                        }
                                                    } else {
                                                        button {
                                                            r#type: "button",
                                                            class: "btn btn-danger btn-sm",
                                                            onclick: move |_| confirm_revoke_id.set(Some(lid)),
                                                            "Revoke"
                                                        }
                                                    }
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "btn btn-ghost btn-sm",
                                                    title: "Delete link",
                                                    onclick: move |_| {
                                                        spawn(async move {
                                                            let Ok(token) = state.ensure_access_token().await else { return; };
                                                            let client = state.client.read().clone();
                                                            match client.delete_share_link(&token, lid).await {
                                                                Ok(_) => {
                                                                    state.reload_all().await;
                                                                    state.set_notice("Share link removed.");
                                                                }
                                                                Err(e) => state.set_error(e.display_message()),
                                                            }
                                                        });
                                                    },
                                                    IconTrash { size: 14 }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
