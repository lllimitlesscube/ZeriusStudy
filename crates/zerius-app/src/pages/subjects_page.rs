use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{format_hhmm_display, hex_to_rgb, DayOfWeek, Subject, TaskStatus};

use crate::components::{
    IconBook, IconEdit, IconPlus, IconSearch, IconTrash, SubjectModal,
};
use crate::routes::Route;
use crate::state::AppState;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubjectSort {
    Code,
    OpenTasks,
    Files,
}

#[component]
pub fn SubjectsPage() -> Element {
    let state = use_context::<AppState>();
    let nav = use_navigator();

    let mut search_query = use_signal(String::new);
    let mut sort_by = use_signal(|| SubjectSort::Code);
    let mut modal_open = use_signal(|| false);
    let mut editing_subject = use_signal(|| Option::<Subject>::None);
    let mut confirm_delete_id = use_signal(|| Option::<Uuid>::None);

    let use_12h = state.prefs.read().use_12h_time;
    let subjects = state.subjects.read().clone();
    let sessions = state.sessions.read().clone();
    let tasks = state.tasks.read().clone();
    let files = state.files.read().clone();

    let query = search_query.read().trim().to_ascii_lowercase();
    let mut filtered_subjects: Vec<Subject> = if query.is_empty() {
        subjects.clone()
    } else {
        subjects
            .iter()
            .filter(|s| {
                s.subject_code.to_ascii_lowercase().contains(&query)
                    || s.subject_name.to_ascii_lowercase().contains(&query)
                    || s.section.to_ascii_lowercase().contains(&query)
                    || s.term.to_ascii_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    };

    match *sort_by.read() {
        SubjectSort::Code => filtered_subjects.sort_by(|a, b| a.subject_code.cmp(&b.subject_code)),
        SubjectSort::OpenTasks => filtered_subjects.sort_by(|a, b| {
            let ca = tasks
                .iter()
                .filter(|t| t.subject_id == a.id && t.status != TaskStatus::Done)
                .count();
            let cb = tasks
                .iter()
                .filter(|t| t.subject_id == b.id && t.status != TaskStatus::Done)
                .count();
            cb.cmp(&ca).then_with(|| a.subject_code.cmp(&b.subject_code))
        }),
        SubjectSort::Files => filtered_subjects.sort_by(|a, b| {
            let fa = files.iter().filter(|f| f.subject_id == a.id).count();
            let fb = files.iter().filter(|f| f.subject_id == b.id).count();
            fb.cmp(&fa).then_with(|| a.subject_code.cmp(&b.subject_code))
        }),
    }

    let editing_sessions = editing_subject
        .read()
        .as_ref()
        .map(|subj| {
            sessions
                .iter()
                .filter(|s| s.subject_id == subj.id)
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    rsx! {
        div { class: "page-header",
            div {
                h1 { class: "page-title", "Subjects" }
                p { class: "page-subtitle", "Manage your courses, homework progress, and uploaded files." }
            }
            div { class: "header-actions",
                if !subjects.is_empty() {
                    div { class: "search-box",
                        span { class: "search-box-icon", IconSearch { size: 15 } }
                        input {
                            class: "search-input",
                            placeholder: "Search ID, name, section, term…",
                            value: "{search_query}",
                            oninput: move |e| search_query.set(e.value()),
                        }
                    }
                    select {
                        class: "sort-select",
                        aria_label: "Sort subjects",
                        onchange: move |e| {
                            let next = match e.value().as_str() {
                                "tasks" => SubjectSort::OpenTasks,
                                "files" => SubjectSort::Files,
                                _ => SubjectSort::Code,
                            };
                            sort_by.set(next);
                        },
                        option { value: "code", "Sort: Code A–Z" }
                        option { value: "tasks", "Sort: Open tasks" }
                        option { value: "files", "Sort: Files" }
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-primary",
                        onclick: move |_| {
                            editing_subject.set(None);
                            modal_open.set(true);
                        },
                        IconPlus { size: 15 }
                        "Add Subject"
                    }
                }
            }
        }

        if subjects.is_empty() {
            div { class: "empty-state",
                div { class: "empty-icon", IconBook { size: 24 } }
                h3 { class: "empty-title", "No subjects yet" }
                p { class: "empty-desc", "Create a subject to place it on your timetable and attach homework & files." }
                button {
                    r#type: "button",
                    class: "btn btn-primary",
                    onclick: move |_| {
                        editing_subject.set(None);
                        modal_open.set(true);
                    },
                    IconPlus { size: 15 }
                    "Add Subject"
                }
            }
        } else if filtered_subjects.is_empty() {
            div { class: "empty-state",
                div { class: "empty-icon", IconSearch { size: 22 } }
                h3 { class: "empty-title", "No matching subjects" }
                p { class: "empty-desc", "Try another subject ID, name, section, or term filter." }
                button {
                    r#type: "button",
                    class: "btn btn-secondary btn-sm",
                    onclick: move |_| search_query.set(String::new()),
                    "Clear search"
                }
            }
        } else {
            div { class: "subjects-grid",
                for subj in filtered_subjects {
                    {
                        let sid = subj.id;
                        let (r, g, b) = hex_to_rgb(&subj.color_hex);
                        let accent_style = format!("--accent:{};--accent-rgb:{r}, {g}, {b};", subj.color_hex);
                        let subj_sessions: Vec<_> = sessions
                            .iter()
                            .filter(|s| s.subject_id == sid)
                            .cloned()
                            .collect();
                        let total_tasks = tasks.iter().filter(|t| t.subject_id == sid).count();
                        let done_tasks = tasks
                            .iter()
                            .filter(|t| t.subject_id == sid && t.status == TaskStatus::Done)
                            .count();
                        let open_tasks = total_tasks - done_tasks;
                        let pct = if total_tasks == 0 {
                            0
                        } else {
                            ((done_tasks as f32 / total_tasks as f32) * 100.0).round() as u32
                        };
                        let file_count = files.iter().filter(|f| f.subject_id == sid).count();
                        let subj_for_edit = subj.clone();
                        let awaiting_confirm = *confirm_delete_id.read() == Some(sid);

                        rsx! {
                            div {
                                key: "{sid}",
                                class: "subject-card",
                                style: "{accent_style}",

                                div { class: "subject-card-head",
                                    div { class: "row-gap",
                                        strong { style: "font-size:17px;", "{subj.subject_code}" }
                                        span { class: "badge", "Sec {subj.section}" }
                                        if !subj.term.is_empty() {
                                            span { class: "badge badge-primary", "{subj.term}" }
                                        }
                                    }
                                    if !subj.subject_name.is_empty() {
                                        div { style: "color:var(--text-secondary);font-size:13.5px;margin-top:3px;",
                                            "{subj.subject_name}"
                                        }
                                    }
                                }

                                div { class: "subject-card-body",
                                    div { class: "slot-chips",
                                        for cs in subj_sessions {
                                            {
                                                let day_lbl = DayOfWeek::from_number(cs.day_of_week)
                                                    .map(|d| d.short_label())
                                                    .unwrap_or("?");
                                                let start_lbl = format_hhmm_display(&cs.start_time, use_12h);
                                                let end_lbl = format_hhmm_display(&cs.end_time, use_12h);
                                                rsx! {
                                                    span { key: "{cs.id}", class: "slot-chip",
                                                        "{day_lbl} {start_lbl}–{end_lbl} · Rm {cs.classroom_number}"
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    if total_tasks > 0 {
                                        div { class: "progress-row",
                                            div { class: "progress-track",
                                                div { class: "progress-fill", style: "width:{pct}%;" }
                                            }
                                            span { class: "progress-label", "{done_tasks}/{total_tasks} done" }
                                        }
                                    }

                                    div { class: "muted",
                                        "{open_tasks} open task(s) · {file_count} file(s)"
                                    }

                                    div { class: "row-between", style: "margin-top:auto;padding-top:4px;",
                                        button {
                                            r#type: "button",
                                            class: "btn btn-primary btn-sm",
                                            onclick: move |_| {
                                                nav.push(Route::SubjectDetail { id: sid.to_string() });
                                            },
                                            "Open tasks & files"
                                        }
                                        div { class: "row-gap",
                                            button {
                                                r#type: "button",
                                                class: "btn btn-ghost btn-icon",
                                                title: "Edit subject",
                                                aria_label: "Edit subject",
                                                onclick: move |_| {
                                                    editing_subject.set(Some(subj_for_edit.clone()));
                                                    modal_open.set(true);
                                                },
                                                IconEdit { size: 15 }
                                            }
                                            if awaiting_confirm {
                                                button {
                                                    r#type: "button",
                                                    class: "btn btn-danger btn-sm",
                                                    onclick: move |_| {
                                                        confirm_delete_id.set(None);
                                                        spawn(async move {
                                                            let Ok(token) = state.ensure_access_token().await else { return; };
                                                            let client = state.client.read().clone();
                                                            match client.delete_subject(&token, sid).await {
                                                                Ok(_) => {
                                                                    state.reload_all().await;
                                                                    state.set_notice("Subject deleted.");
                                                                }
                                                                Err(e) => state.set_error(e.display_message()),
                                                            }
                                                        });
                                                    },
                                                    "Confirm"
                                                }
                                            } else {
                                                button {
                                                    r#type: "button",
                                                    class: "btn btn-ghost btn-icon",
                                                    title: "Delete subject",
                                                    aria_label: "Delete subject",
                                                    onclick: move |_| confirm_delete_id.set(Some(sid)),
                                                    IconTrash { size: 15 }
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

        if *modal_open.read() {
            SubjectModal {
                editing: editing_subject.read().clone(),
                initial_sessions: editing_sessions,
                on_close: move |_| modal_open.set(false),
                on_saved: move |_| modal_open.set(false),
            }
        }
    }
}
