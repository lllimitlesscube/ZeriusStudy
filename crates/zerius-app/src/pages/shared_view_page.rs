use std::collections::HashMap;

use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{
    file_badge_label, format_due_display, format_file_size, SharedStudySpace, TaskStatus,
};

use crate::components::{
    IconAlert, IconBook, IconCalendar, IconClock, IconDownload, IconFile, IconLayoutCols,
    IconLayoutRows, IconShare, SetupBanner, ThemeToggle, TimetableOrientation, TimetableView,
};
use crate::platform;
use crate::routes::Route;
use crate::state::{AppState, TimetableLayoutPref};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SharedTab {
    Timetable,
    Tasks,
    Files,
}

fn file_badge_class(label: &str) -> &'static str {
    match label {
        "PDF" => "file-ext-badge file-ext-pdf",
        "IMG" => "file-ext-badge file-ext-img",
        "DOC" => "file-ext-badge file-ext-doc",
        "PPT" => "file-ext-badge file-ext-ppt",
        "XLS" => "file-ext-badge file-ext-xls",
        "ZIP" => "file-ext-badge file-ext-zip",
        _ => "file-ext-badge",
    }
}

#[component]
pub fn SharedViewPage(token: String) -> Element {
    let state = use_context::<AppState>();
    let mut loading = use_signal(|| true);
    let mut error_msg = use_signal(|| Option::<String>::None);
    let mut space = use_signal(|| Option::<SharedStudySpace>::None);
    let mut active_tab = use_signal(|| SharedTab::Timetable);
    let mut selected_subject = use_signal(|| Option::<Uuid>::None);
    let mut dl_error = use_signal(|| Option::<String>::None);

    let prefs = state.prefs.read().clone();
    let show_weekends = prefs.show_weekends;
    let orientation = match prefs.timetable_layout {
        TimetableLayoutPref::Rows => TimetableOrientation::Rows,
        TimetableLayoutPref::Columns => TimetableOrientation::Columns,
    };

    let token_for_fetch = token.clone();
    use_effect(move || {
        let tok = token_for_fetch.clone();
        loading.set(true);
        error_msg.set(None);
        spawn(async move {
            let client = state.client.read().clone();
            match client.fetch_shared_study_space(&tok).await {
                Ok(Some(data)) => {
                    if data.include_timetable {
                        active_tab.set(SharedTab::Timetable);
                    } else if data.include_tasks {
                        active_tab.set(SharedTab::Tasks);
                    } else {
                        active_tab.set(SharedTab::Files);
                    }
                    space.set(Some(data));
                }
                Ok(None) => {
                    space.set(None);
                }
                Err(e) => {
                    error_msg.set(Some(e.display_message()));
                }
            }
            loading.set(false);
        });
    });

    let configured = state.client.read().is_configured();

    rsx! {
        div { class: "shared-shell",
            header { class: "shared-topbar",
                div { class: "row-gap",
                    div { class: "brand-mark", "Z" }
                    div {
                        span { class: "brand-name", "ZeriusStudy" }
                        span { class: "brand-sub", "Read-only shared view" }
                    }
                }
                div { class: "row-gap",
                    ThemeToggle { show_label: true }
                    Link { to: Route::Login {}, class: "btn btn-secondary btn-sm",
                        "Open my ZeriusStudy"
                    }
                }
            }

            main { class: "shared-content",
                if !configured {
                    SetupBanner {}
                }

                if *loading.read() {
                    div { class: "empty-state",
                        div { class: "empty-icon", IconShare { size: 22 } }
                        h3 { class: "empty-title", "Loading shared study space…" }
                        p { class: "empty-desc", style: "margin-bottom:0;", "Verifying link access." }
                    }
                } else if let Some(err) = error_msg.read().as_ref() {
                    div { class: "alert alert-error",
                        IconAlert { size: 16 }
                        div { class: "alert-body", "{err}" }
                    }
                } else if let Some(data) = space.read().clone() {
                    {
                        let subj_map: HashMap<Uuid, _> = data
                            .subjects
                            .iter()
                            .cloned()
                            .map(|s| (s.id, s))
                            .collect();
                        let tab = *active_tab.read();
                        let filter_sid = *selected_subject.read();
                        let filtered_tasks: Vec<_> = data
                            .tasks
                            .iter()
                            .filter(|t| filter_sid.map_or(true, |id| t.subject_id == id))
                            .cloned()
                            .collect();
                        let filtered_files: Vec<_> = data
                            .task_files
                            .iter()
                            .filter(|f| filter_sid.map_or(true, |id| f.subject_id == id))
                            .cloned()
                            .collect();

                        rsx! {
                            div { class: "page-header",
                                div {
                                    div { class: "row-gap",
                                        h1 { class: "page-title", "{data.owner_display_name}'s Study Space" }
                                        span { class: "badge badge-primary", "Read-only" }
                                    }
                                    p { class: "page-subtitle",
                                        "{data.label}"
                                        if let Some(exp) = data.expires_at.as_deref() {
                                            " · Expires {format_due_display(exp)}"
                                        }
                                    }
                                }

                                div { class: "header-actions",
                                    div { class: "pill-tabs",
                                        if data.include_timetable {
                                            button {
                                                r#type: "button",
                                                class: if tab == SharedTab::Timetable { "pill-tab active" } else { "pill-tab" },
                                                onclick: move |_| active_tab.set(SharedTab::Timetable),
                                                span { class: "row-gap", style: "gap:5px;",
                                                    IconCalendar { size: 13 }
                                                    "Timetable"
                                                }
                                            }
                                        }
                                        if data.include_tasks {
                                            button {
                                                r#type: "button",
                                                class: if tab == SharedTab::Tasks { "pill-tab active" } else { "pill-tab" },
                                                onclick: move |_| active_tab.set(SharedTab::Tasks),
                                                span { class: "row-gap", style: "gap:5px;",
                                                    IconBook { size: 13 }
                                                    "Homework ({data.tasks.len()})"
                                                }
                                            }
                                        }
                                        if data.include_files {
                                            button {
                                                r#type: "button",
                                                class: if tab == SharedTab::Files { "pill-tab active" } else { "pill-tab" },
                                                onclick: move |_| active_tab.set(SharedTab::Files),
                                                span { class: "row-gap", style: "gap:5px;",
                                                    IconFile { size: 13 }
                                                    "Files ({data.task_files.len()})"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if let Some(err) = dl_error.read().as_ref() {
                                div { class: "alert alert-error",
                                    IconAlert { size: 16 }
                                    div { class: "alert-body", "{err}" }
                                }
                            }

                            if tab == SharedTab::Timetable && data.include_timetable {
                                div { class: "row-between", style: "margin-bottom:12px;",
                                    span { class: "muted", "Click any class to inspect its homework and files." }
                                    div { class: "row-gap",
                                        div { class: "pill-tabs",
                                            button {
                                                r#type: "button",
                                                title: "Day rows (Mon / Tue / Wed)",
                                                aria_label: "Day rows layout",
                                                class: if orientation == TimetableOrientation::Rows { "pill-tab pill-tab-icon active" } else { "pill-tab pill-tab-icon" },
                                                onclick: move |_| state.update_prefs(|p| p.timetable_layout = TimetableLayoutPref::Rows),
                                                IconLayoutRows { size: 15 }
                                            }
                                            button {
                                                r#type: "button",
                                                title: "Day columns (Mon Tue Wed)",
                                                aria_label: "Day columns layout",
                                                class: if orientation == TimetableOrientation::Columns { "pill-tab pill-tab-icon active" } else { "pill-tab pill-tab-icon" },
                                                onclick: move |_| state.update_prefs(|p| p.timetable_layout = TimetableLayoutPref::Columns),
                                                IconLayoutCols { size: 15 }
                                            }
                                        }
                                        div { class: "pill-tabs",
                                            button {
                                                r#type: "button",
                                                title: "Weekdays (Mon–Fri)",
                                                class: if !show_weekends { "pill-tab active" } else { "pill-tab" },
                                                onclick: move |_| state.update_prefs(|p| p.show_weekends = false),
                                                "5d"
                                            }
                                            button {
                                                r#type: "button",
                                                title: "Full week (7 days)",
                                                class: if show_weekends { "pill-tab active" } else { "pill-tab" },
                                                onclick: move |_| state.update_prefs(|p| p.show_weekends = true),
                                                "7d"
                                            }
                                        }
                                    }
                                }
                                TimetableView {
                                    subjects: data.subjects.clone(),
                                    sessions: data.class_sessions.clone(),
                                    show_weekends,
                                    orientation,
                                    on_select_subject: move |sid: Uuid| {
                                        selected_subject.set(Some(sid));
                                        if data.include_tasks {
                                            active_tab.set(SharedTab::Tasks);
                                        } else if data.include_files {
                                            active_tab.set(SharedTab::Files);
                                        }
                                    },
                                }
                            }

                            if (tab == SharedTab::Tasks && data.include_tasks) || (tab == SharedTab::Files && data.include_files) {
                                div { class: "slot-chips", style: "margin-bottom:16px;",
                                    button {
                                        r#type: "button",
                                        class: if filter_sid.is_none() { "btn btn-primary btn-sm" } else { "btn btn-secondary btn-sm" },
                                        onclick: move |_| selected_subject.set(None),
                                        "All subjects"
                                    }
                                    for subj in &data.subjects {
                                        {
                                            let sid = subj.id;
                                            let active = filter_sid == Some(sid);
                                            rsx! {
                                                button {
                                                    key: "flt-{sid}",
                                                    r#type: "button",
                                                    class: if active { "btn btn-primary btn-sm" } else { "btn btn-secondary btn-sm" },
                                                    onclick: move |_| selected_subject.set(Some(sid)),
                                                    span { class: "subject-dot", style: "background:{subj.color_hex};" }
                                                    "{subj.subject_code}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if tab == SharedTab::Tasks && data.include_tasks {
                                if filtered_tasks.is_empty() {
                                    div { class: "empty-state",
                                        div { class: "empty-icon", IconBook { size: 22 } }
                                        h3 { class: "empty-title", "No shared homework tasks" }
                                        p { class: "empty-desc", style: "margin-bottom:0;", "Nothing posted here yet." }
                                    }
                                } else {
                                    div { class: "task-list",
                                        for task in filtered_tasks {
                                            {
                                                let subj = subj_map.get(&task.subject_id);
                                                let subj_label = subj.map(|s| s.subject_code.as_str()).unwrap_or("Subject");
                                                let subj_color = subj.map(|s| s.color_hex.as_str()).unwrap_or("#4F46E5");
                                                let badge_cls = match task.status {
                                                    TaskStatus::Todo => "badge",
                                                    TaskStatus::InProgress => "badge badge-warning",
                                                    TaskStatus::Done => "badge badge-success",
                                                };
                                                let attached: Vec<_> = if data.include_files {
                                                    data.task_files
                                                        .iter()
                                                        .filter(|f| f.task_id == Some(task.id))
                                                        .cloned()
                                                        .collect()
                                                } else {
                                                    Vec::new()
                                                };

                                                rsx! {
                                                    div {
                                                        key: "{task.id}",
                                                        class: if task.status == TaskStatus::Done { "task-card done" } else { "task-card" },
                                                        div { class: "row-gap",
                                                            span { class: "subject-dot", style: "background:{subj_color};" }
                                                            span { class: "badge badge-primary", "{subj_label}" }
                                                            h3 { class: "task-title", "{task.title}" }
                                                            span { class: "{badge_cls}", "{task.status.label()}" }
                                                            if let Some(due) = task.due_at.as_deref() {
                                                                span { class: "badge",
                                                                    IconClock { size: 11 }
                                                                    "Due {format_due_display(due)}"
                                                                }
                                                            }
                                                        }
                                                        if !task.description.trim().is_empty() {
                                                            p { class: "task-desc", "{task.description}" }
                                                        }
                                                        if !attached.is_empty() {
                                                            div { class: "file-list",
                                                                for f in attached {
                                                                    {
                                                                        let fid = f.id;
                                                                        let tok = token.clone();
                                                                        let size_lbl = format_file_size(f.size_bytes);
                                                                        let ext_lbl = file_badge_label(&f.file_name, &f.mime_type);
                                                                        let ext_cls = file_badge_class(ext_lbl);
                                                                        rsx! {
                                                                            div { key: "{fid}", class: "file-row",
                                                                                span { class: "{ext_cls}", "{ext_lbl}" }
                                                                                div { class: "file-info",
                                                                                    div { class: "file-name", "{f.file_name}" }
                                                                                    div { class: "file-meta", "{size_lbl}" }
                                                                                }
                                                                                button {
                                                                                    r#type: "button",
                                                                                    class: "btn btn-secondary btn-sm",
                                                                                    onclick: move |_| {
                                                                                        let t = tok.clone();
                                                                                        dl_error.set(None);
                                                                                        spawn(async move {
                                                                                            let client = state.client.read().clone();
                                                                                            match client.fetch_shared_file_download_url(&t, fid).await {
                                                                                                Ok(signed) => platform::open_download_url(&signed.url, &signed.file_name),
                                                                                                Err(e) => dl_error.set(Some(e.display_message())),
                                                                                            }
                                                                                        });
                                                                                    },
                                                                                    IconDownload { size: 13 }
                                                                                    "Download"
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
                            }

                            if tab == SharedTab::Files && data.include_files {
                                if filtered_files.is_empty() {
                                    div { class: "empty-state",
                                        div { class: "empty-icon", IconFile { size: 22 } }
                                        h3 { class: "empty-title", "No shared files" }
                                        p { class: "empty-desc", style: "margin-bottom:0;", "No files have been uploaded for this filter yet." }
                                    }
                                } else {
                                    div { class: "card",
                                        div { class: "file-list",
                                            for f in filtered_files {
                                                {
                                                    let fid = f.id;
                                                    let tok = token.clone();
                                                    let size_lbl = format_file_size(f.size_bytes);
                                                    let ext_lbl = file_badge_label(&f.file_name, &f.mime_type);
                                                    let ext_cls = file_badge_class(ext_lbl);
                                                    let subj_label = subj_map
                                                        .get(&f.subject_id)
                                                        .map(|s| s.subject_code.as_str())
                                                        .unwrap_or("Subject");
                                                    rsx! {
                                                        div { key: "{fid}", class: "file-row",
                                                            span { class: "{ext_cls}", "{ext_lbl}" }
                                                            div { class: "file-info",
                                                                div { class: "row-gap",
                                                                    span { class: "badge badge-primary", "{subj_label}" }
                                                                    span { class: "file-name", "{f.file_name}" }
                                                                }
                                                                div { class: "file-meta", "{size_lbl} · {f.mime_type}" }
                                                            }
                                                            button {
                                                                r#type: "button",
                                                                class: "btn btn-secondary btn-sm",
                                                                onclick: move |_| {
                                                                    let t = tok.clone();
                                                                    dl_error.set(None);
                                                                    spawn(async move {
                                                                        let client = state.client.read().clone();
                                                                        match client.fetch_shared_file_download_url(&t, fid).await {
                                                                            Ok(signed) => platform::open_download_url(&signed.url, &signed.file_name),
                                                                            Err(e) => dl_error.set(Some(e.display_message())),
                                                                        }
                                                                    });
                                                                },
                                                                IconDownload { size: 13 }
                                                                "Download"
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
                } else {
                    div { class: "empty-state",
                        div { class: "empty-icon", IconAlert { size: 22 } }
                        h3 { class: "empty-title", "Share link unavailable" }
                        p { class: "empty-desc",
                            "This link is invalid, has expired, or was revoked by its owner."
                        }
                        Link { to: Route::Login {}, class: "btn btn-primary", "Go to Sign In" }
                    }
                }
            }
        }
    }
}
