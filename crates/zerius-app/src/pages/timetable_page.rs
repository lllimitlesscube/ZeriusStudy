use std::collections::HashMap;

use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{
    current_local_greeting, current_local_minutes, detect_overlapping_sessions,
    find_today_live_or_next, format_due_display, format_hhmm_display, format_today_friendly,
    DayOfWeek, LiveClassStatus, TaskStatus,
};

use crate::components::{
    IconAlert, IconBook, IconCalendar, IconClock, IconLayoutCols, IconLayoutRows, IconMapPin,
    IconPlus, IconRefresh, SubjectModal, TimetableOrientation, TimetableView,
};
use crate::routes::Route;
use crate::state::{AppState, TimetableLayoutPref};

#[component]
pub fn TimetablePage() -> Element {
    let state = use_context::<AppState>();
    let nav = use_navigator();

    let mut show_add_modal = use_signal(|| false);

    let prefs = state.prefs.read().clone();
    let show_weekends = prefs.show_weekends;
    let use_12h = prefs.use_12h_time;
    let orientation = match prefs.timetable_layout {
        TimetableLayoutPref::Rows => TimetableOrientation::Rows,
        TimetableLayoutPref::Columns => TimetableOrientation::Columns,
    };

    let subjects = state.subjects.read().clone();
    let sessions = state.sessions.read().clone();
    let tasks = state.tasks.read().clone();
    let loading = *state.loading_data.read();

    let first_name = state
        .session
        .read()
        .as_ref()
        .map(|s| {
            s.user
                .display_name
                .split_whitespace()
                .next()
                .unwrap_or(&s.user.display_name)
                .to_string()
        })
        .unwrap_or_default();
    let greeting = if first_name.is_empty() {
        current_local_greeting().to_string()
    } else {
        format!("{}, {first_name}", current_local_greeting())
    };
    let today_str = format_today_friendly();

    let now_ts = chrono::Utc::now().timestamp();
    let conflict_count = detect_overlapping_sessions(&sessions).len();
    let pending_tasks = tasks
        .iter()
        .filter(|t| t.status != TaskStatus::Done)
        .count();
    let overdue_tasks = tasks
        .iter()
        .filter(|t| {
            t.status != TaskStatus::Done
                && t.due_at
                    .as_deref()
                    .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
                    .map(|dt| dt.timestamp() < now_ts)
                    .unwrap_or(false)
        })
        .count();

    let live_status = find_today_live_or_next(
        &sessions,
        DayOfWeek::today(),
        current_local_minutes(),
    );

    let subj_map: HashMap<Uuid, _> = subjects.iter().cloned().map(|s| (s.id, s)).collect();

    let mut upcoming: Vec<_> = tasks
        .iter()
        .filter(|t| t.status != TaskStatus::Done)
        .cloned()
        .collect();
    upcoming.sort_by_key(|t| {
        t.due_at
            .as_deref()
            .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
            .map(|dt| (0u8, dt.timestamp()))
            .unwrap_or((1u8, i64::MAX))
    });
    upcoming.truncate(5);

    rsx! {
        div { class: "page-header",
            div {
                h1 { class: "page-title", "{greeting}" }
                p { class: "page-subtitle", "{today_str} · {subjects.len()} subject(s)" }
            }
            div { class: "header-actions",
                if !subjects.is_empty() {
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
                button {
                    r#type: "button",
                    class: "btn btn-secondary btn-icon",
                    title: "Refresh schedule",
                    aria_label: "Refresh schedule",
                    disabled: loading,
                    onclick: move |_| {
                        spawn(async move {
                            state.reload_all().await;
                        });
                    },
                    IconRefresh { size: 15 }
                }
                if !subjects.is_empty() {
                    button {
                        r#type: "button",
                        class: "btn btn-primary",
                        onclick: move |_| show_add_modal.set(true),
                        IconPlus { size: 15 }
                        "Add Subject"
                    }
                }
            }
        }

        // Live / Up Next Class Banner
        if let Some(status) = live_status {
            {
                let (is_live, sess, label_text) = match status {
                    LiveClassStatus::InProgress { session, minutes_left } => (
                        true,
                        session,
                        format!("In class now · {minutes_left} min left"),
                    ),
                    LiveClassStatus::UpNext { session, minutes_until } => (
                        false,
                        session,
                        if minutes_until >= 60 {
                            let hrs = minutes_until / 60;
                            let rem = minutes_until % 60;
                            format!("Up next in {hrs}h {rem}m")
                        } else {
                            format!("Up next in {minutes_until} min")
                        },
                    ),
                };
                let sid = sess.subject_id;
                let subj = subj_map.get(&sid);
                let code = subj.map(|s| s.subject_code.as_str()).unwrap_or("CLASS");
                let name = subj.map(|s| s.subject_name.as_str()).unwrap_or("");
                let start_lbl = format_hhmm_display(&sess.start_time, use_12h);
                let end_lbl = format_hhmm_display(&sess.end_time, use_12h);

                rsx! {
                    button {
                        r#type: "button",
                        class: if is_live { "live-banner in-progress" } else { "live-banner" },
                        onclick: move |_| {
                            nav.push(Route::SubjectDetail { id: sid.to_string() });
                        },
                        div { class: "row-gap",
                            span { class: if is_live { "live-pulse-dot" } else { "upcoming-dot" } }
                            span { class: if is_live { "badge badge-success" } else { "badge badge-primary" },
                                "{label_text}"
                            }
                            strong { style: "font-size:14.5px;color:var(--text);", "{code}" }
                            if !name.is_empty() {
                                span { style: "color:var(--text-secondary);font-size:13px;", "{name}" }
                            }
                        }
                        div { class: "row-gap muted",
                            span { style: "display:inline-flex;align-items:center;gap:4px;",
                                IconClock { size: 13 }
                                "{start_lbl}–{end_lbl}"
                            }
                            span { style: "display:inline-flex;align-items:center;gap:4px;",
                                IconMapPin { size: 13 }
                                "Room {sess.classroom_number}"
                            }
                        }
                    }
                }
            }
        }

        // KPI summary strip
        if prefs.show_kpis && !subjects.is_empty() {
            div { class: "stats-grid",
                div { class: "stat-card primary",
                    div { class: "stat-card-top",
                        span { class: "stat-label", "Subjects" }
                        span { class: "stat-icon", IconBook { size: 15 } }
                    }
                    span { class: "stat-value", "{subjects.len()}" }
                }
                div { class: "stat-card",
                    div { class: "stat-card-top",
                        span { class: "stat-label", "Weekly Slots" }
                        span { class: "stat-icon", IconCalendar { size: 15 } }
                    }
                    span { class: "stat-value", "{sessions.len()}" }
                }
                div { class: "stat-card",
                    div { class: "stat-card-top",
                        span { class: "stat-label", "Open Tasks" }
                        span { class: "stat-icon", IconClock { size: 15 } }
                    }
                    span { class: "stat-value", "{pending_tasks}" }
                }
                div { class: if overdue_tasks > 0 { "stat-card danger" } else { "stat-card" },
                    div { class: "stat-card-top",
                        span { class: "stat-label", "Overdue" }
                        span { class: "stat-icon", IconAlert { size: 15 } }
                    }
                    span { class: "stat-value", "{overdue_tasks}" }
                }
            }
        }

        if conflict_count > 0 {
            div { class: "alert alert-warning",
                IconAlert { size: 16 }
                div { class: "alert-body",
                    strong { "{conflict_count} class slot(s) overlap. " }
                    "They are displayed side-by-side so nothing is hidden."
                }
            }
        }

        if subjects.is_empty() && !loading {
            div { class: "empty-state",
                div { class: "empty-icon", IconCalendar { size: 24 } }
                h3 { class: "empty-title", "Your timetable is ready" }
                p { class: "empty-desc",
                    "Add your first subject with its ID, classroom number, section, and weekly time slot to get started."
                }
                button {
                    r#type: "button",
                    class: "btn btn-primary",
                    onclick: move |_| show_add_modal.set(true),
                    IconPlus { size: 15 }
                    "Add First Subject"
                }
            }
        } else {
            TimetableView {
                subjects,
                sessions,
                show_weekends,
                orientation,
                on_select_subject: move |sid: Uuid| {
                    nav.push(Route::SubjectDetail { id: sid.to_string() });
                },
            }
        }

        if prefs.show_upcoming && !upcoming.is_empty() {
            div { class: "card upcoming-panel",
                div { class: "row-between", style: "margin-bottom:12px;",
                    h2 { style: "margin:0;font-size:16px;font-weight:740;", "Upcoming Homework" }
                    Link { to: Route::Subjects {}, class: "btn btn-ghost btn-sm", "All subjects" }
                }
                for task in upcoming {
                    {
                        let sid = task.subject_id;
                        let subj = subj_map.get(&sid);
                        let code = subj.map(|s| s.subject_code.as_str()).unwrap_or("CLASS");
                        let color = subj.map(|s| s.color_hex.as_str()).unwrap_or("#4F46E5");
                        let is_overdue = task
                            .due_at
                            .as_deref()
                            .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
                            .map(|dt| dt.timestamp() < now_ts)
                            .unwrap_or(false);
                        let status_cls = match task.status {
                            TaskStatus::Todo => "badge",
                            TaskStatus::InProgress => "badge badge-warning",
                            TaskStatus::Done => "badge badge-success",
                        };

                        rsx! {
                            button {
                                key: "up-{task.id}",
                                r#type: "button",
                                class: "upcoming-row",
                                onclick: move |_| {
                                    nav.push(Route::SubjectDetail { id: sid.to_string() });
                                },
                                div { class: "row-gap", style: "min-width:0;",
                                    span { class: "subject-dot", style: "background:{color};" }
                                    span { class: "badge badge-primary", "{code}" }
                                    strong { style: "font-size:13.5px;color:var(--text);", "{task.title}" }
                                    span { class: "{status_cls}", "{task.status.label()}" }
                                }
                                div { class: "row-gap",
                                    if let Some(due) = task.due_at.as_deref() {
                                        span {
                                            class: if is_overdue { "badge badge-danger" } else { "badge" },
                                            IconClock { size: 11 }
                                            if is_overdue { "Overdue · " }
                                            "{format_due_display(due)}"
                                        }
                                    } else {
                                        span { class: "muted", "No due date" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if *show_add_modal.read() {
            SubjectModal {
                editing: None,
                initial_sessions: Vec::new(),
                on_close: move |_| show_add_modal.set(false),
                on_saved: move |_| show_add_modal.set(false),
            }
        }
    }
}
