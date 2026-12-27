use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{
    file_badge_label, format_due_display, format_file_size, format_hhmm_display, hex_to_rgb,
    DayOfWeek, TaskItem, TaskStatus,
};

use crate::components::{
    FileUploader, IconCheck, IconCheckCircle, IconChevronLeft, IconClock, IconDownload, IconEdit,
    IconMapPin, IconPlus, IconRefresh, IconTrash, SubjectModal, TaskModal,
};
use crate::platform;
use crate::routes::Route;
use crate::state::AppState;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TaskFilter {
    All,
    Todo,
    InProgress,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TaskSort {
    DueDate,
    Status,
    Title,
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
pub fn SubjectDetailPage(subject_id: String) -> Element {
    let state = use_context::<AppState>();
    let nav = use_navigator();

    let mut filter = use_signal(|| TaskFilter::All);
    let mut sort_by = use_signal(|| TaskSort::DueDate);
    let mut show_subject_modal = use_signal(|| false);
    let mut show_task_modal = use_signal(|| false);
    let mut editing_task = use_signal(|| Option::<TaskItem>::None);
    let mut confirm_delete_subject = use_signal(|| false);
    let mut confirm_delete_task = use_signal(|| Option::<Uuid>::None);
    let mut confirm_delete_file = use_signal(|| Option::<Uuid>::None);

    let Ok(sid) = Uuid::parse_str(&subject_id) else {
        return rsx! {
            div { class: "empty-state",
                h3 { class: "empty-title", "Invalid subject link" }
                Link { to: Route::Subjects {}, class: "btn btn-primary", "Back to Subjects" }
            }
        };
    };

    let Some(subject) = state.subject_by_id(sid) else {
        return rsx! {
            div { class: "empty-state",
                h3 { class: "empty-title", "Subject not found" }
                p { class: "empty-desc", "It may have been deleted or belongs to another account." }
                Link { to: Route::Timetable {}, class: "btn btn-primary", "Back to Timetable" }
            }
        };
    };

    let (r, g, b) = hex_to_rgb(&subject.color_hex);
    let hero_style = format!("--accent:{};--accent-rgb:{r}, {g}, {b};", subject.color_hex);

    let subject_sessions: Vec<_> = state
        .sessions
        .read()
        .iter()
        .filter(|s| s.subject_id == sid)
        .cloned()
        .collect();

    let all_tasks: Vec<_> = state
        .tasks
        .read()
        .iter()
        .filter(|t| t.subject_id == sid)
        .cloned()
        .collect();

    let done_count = all_tasks.iter().filter(|t| t.status == TaskStatus::Done).count();
    let completion_pct = if all_tasks.is_empty() {
        0
    } else {
        ((done_count as f32 / all_tasks.len() as f32) * 100.0).round() as u32
    };

    let use_12h = state.prefs.read().use_12h_time;
    let active_filter = *filter.read();
    let mut visible_tasks: Vec<_> = all_tasks
        .iter()
        .filter(|t| match active_filter {
            TaskFilter::All => true,
            TaskFilter::Todo => t.status == TaskStatus::Todo,
            TaskFilter::InProgress => t.status == TaskStatus::InProgress,
            TaskFilter::Done => t.status == TaskStatus::Done,
        })
        .cloned()
        .collect();

    match *sort_by.read() {
        TaskSort::DueDate => visible_tasks.sort_by_key(|t| {
            t.due_at
                .as_deref()
                .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
                .map(|dt| (0u8, dt.timestamp()))
                .unwrap_or((1u8, i64::MAX))
        }),
        TaskSort::Status => visible_tasks.sort_by_key(|t| match t.status {
            TaskStatus::InProgress => 0u8,
            TaskStatus::Todo => 1u8,
            TaskStatus::Done => 2u8,
        }),
        TaskSort::Title => visible_tasks.sort_by(|a, b| a.title.to_ascii_lowercase().cmp(&b.title.to_ascii_lowercase())),
    }

    let all_files: Vec<_> = state
        .files
        .read()
        .iter()
        .filter(|f| f.subject_id == sid)
        .cloned()
        .collect();

    let general_files: Vec<_> = all_files
        .iter()
        .filter(|f| f.task_id.is_none())
        .cloned()
        .collect();

    let now_ts = chrono::Utc::now().timestamp();

    rsx! {
        div { style: "margin-bottom:12px;",
            Link { to: Route::Timetable {}, class: "btn btn-ghost btn-sm",
                IconChevronLeft { size: 15 }
                "Back to Timetable"
            }
        }

        div { class: "subject-hero", style: "{hero_style}",
            div { class: "page-header", style: "margin-bottom:12px;",
                div {
                    div { class: "row-gap",
                        h1 { class: "page-title", "{subject.subject_code}" }
                        span { class: "badge", "Sec {subject.section}" }
                        if !subject.term.is_empty() {
                            span { class: "badge badge-primary", "{subject.term}" }
                        }
                    }
                    if !subject.subject_name.is_empty() {
                        p { class: "page-subtitle", "{subject.subject_name}" }
                    }
                }
                div { class: "header-actions",
                    button {
                        r#type: "button",
                        class: "btn btn-secondary btn-sm",
                        onclick: move |_| show_subject_modal.set(true),
                        IconEdit { size: 14 }
                        "Edit Subject"
                    }
                    if *confirm_delete_subject.read() {
                        button {
                            r#type: "button",
                            class: "btn btn-danger btn-sm",
                            onclick: move |_| {
                                spawn(async move {
                                    let Ok(token) = state.ensure_access_token().await else { return; };
                                    let client = state.client.read().clone();
                                    match client.delete_subject(&token, sid).await {
                                        Ok(_) => {
                                            state.reload_all().await;
                                            state.set_notice("Subject deleted.");
                                            nav.replace(Route::Timetable {});
                                        }
                                        Err(e) => state.set_error(e.display_message()),
                                    }
                                });
                            },
                            "Confirm Delete"
                        }
                    } else {
                        button {
                            r#type: "button",
                            class: "btn btn-ghost btn-sm",
                            onclick: move |_| confirm_delete_subject.set(true),
                            IconTrash { size: 14 }
                            "Delete"
                        }
                    }
                    if !all_tasks.is_empty() {
                        button {
                            r#type: "button",
                            class: "btn btn-primary",
                            onclick: move |_| {
                                editing_task.set(None);
                                show_task_modal.set(true);
                            },
                            IconPlus { size: 15 }
                            "Add Task"
                        }
                    }
                }
            }

            div { class: "slot-chips",
                for cs in &subject_sessions {
                    {
                        let day_lbl = DayOfWeek::from_number(cs.day_of_week)
                            .map(|d| d.full_label())
                            .unwrap_or("Day");
                        let start_lbl = format_hhmm_display(&cs.start_time, use_12h);
                        let end_lbl = format_hhmm_display(&cs.end_time, use_12h);
                        rsx! {
                            span { key: "{cs.id}", class: "slot-chip",
                                IconClock { size: 12 }
                                "{day_lbl} · {start_lbl}–{end_lbl}"
                                IconMapPin { size: 12 }
                                "Room {cs.classroom_number}"
                            }
                        }
                    }
                }
            }

            if !all_tasks.is_empty() {
                div { class: "progress-row", style: "margin-top:14px;max-width:360px;",
                    div { class: "progress-track",
                        div { class: "progress-fill", style: "width:{completion_pct}%;" }
                    }
                    span { class: "progress-label", "{done_count}/{all_tasks.len()} completed ({completion_pct}%)" }
                }
            }

            if !subject.notes.trim().is_empty() {
                hr { class: "divider" }
                div { style: "white-space:pre-wrap;color:var(--text-secondary);font-size:13.5px;", "{subject.notes}" }
            }
        }

        // Tasks & Homework Section
        div { class: "row-between", style: "margin-bottom:14px;",
            h2 { style: "margin:0;font-size:19px;font-weight:750;", "Tasks & Homework ({all_tasks.len()})" }
            div { class: "row-gap",
                select {
                    class: "sort-select",
                    aria_label: "Sort tasks",
                    onchange: move |e| {
                        let next = match e.value().as_str() {
                            "status" => TaskSort::Status,
                            "title" => TaskSort::Title,
                            _ => TaskSort::DueDate,
                        };
                        sort_by.set(next);
                    },
                    option { value: "due", "Sort: Due date" }
                    option { value: "status", "Sort: Status" }
                    option { value: "title", "Sort: Title" }
                }
                div { class: "pill-tabs",
                    for (f, lbl) in [
                        (TaskFilter::All, "All"),
                        (TaskFilter::Todo, "To do"),
                        (TaskFilter::InProgress, "In progress"),
                        (TaskFilter::Done, "Done"),
                    ] {
                        button {
                            key: "{lbl}",
                            r#type: "button",
                            class: if active_filter == f { "pill-tab active" } else { "pill-tab" },
                            onclick: move |_| filter.set(f),
                            "{lbl}"
                        }
                    }
                }
            }
        }

        if visible_tasks.is_empty() {
            div { class: "empty-state", style: "margin-bottom:24px;",
                div { class: "empty-icon", IconCheckCircle { size: 22 } }
                h3 { class: "empty-title", "No matching tasks" }
                p { class: "empty-desc", "Add homework assignments with a description, due date, and attached files." }
                button {
                    r#type: "button",
                    class: "btn btn-primary btn-sm",
                    onclick: move |_| {
                        editing_task.set(None);
                        show_task_modal.set(true);
                    },
                    IconPlus { size: 14 }
                    "Add Homework / Task"
                }
            }
        } else {
            div { class: "task-list", style: "margin-bottom:28px;",
                for task in visible_tasks {
                    {
                        let tid = task.id;
                        let task_for_edit = task.clone();
                        let task_files: Vec<_> = all_files
                            .iter()
                            .filter(|f| f.task_id == Some(tid))
                            .cloned()
                            .collect();
                        let is_overdue = task.status != TaskStatus::Done
                            && task
                                .due_at
                                .as_deref()
                                .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
                                .map(|dt| dt.timestamp() < now_ts)
                                .unwrap_or(false);
                        let badge_cls = match task.status {
                            TaskStatus::Todo => "badge badge-clickable",
                            TaskStatus::InProgress => "badge badge-warning badge-clickable",
                            TaskStatus::Done => "badge badge-success badge-clickable",
                        };
                        let next_status = task.status.next_cycle();
                        let is_done = task.status == TaskStatus::Done;
                        let toggle_target = if is_done {
                            TaskStatus::Todo
                        } else {
                            TaskStatus::Done
                        };
                        let task_confirming = *confirm_delete_task.read() == Some(tid);

                        rsx! {
                            div {
                                key: "{tid}",
                                class: if is_done { "task-card done" } else { "task-card" },

                                div { class: "task-header",
                                    div { class: "row-gap", style: "min-width:0;flex:1;align-items:flex-start;",
                                        button {
                                            r#type: "button",
                                            class: if is_done { "task-check-btn done" } else { "task-check-btn" },
                                            title: if is_done { "Mark as to do" } else { "Mark as done" },
                                            aria_label: if is_done { "Mark as to do" } else { "Mark as done" },
                                            onclick: move |_| {
                                                spawn(async move {
                                                    let Ok(token) = state.ensure_access_token().await else { return; };
                                                    let client = state.client.read().clone();
                                                    match client.update_task_status(&token, tid, toggle_target).await {
                                                        Ok(_) => state.reload_all().await,
                                                        Err(e) => state.set_error(e.display_message()),
                                                    }
                                                });
                                            },
                                            if is_done {
                                                IconCheck { size: 13 }
                                            }
                                        }
                                        div { style: "min-width:0;flex:1;",
                                            div { class: "row-gap",
                                                h3 { class: "task-title", "{task.title}" }
                                                button {
                                                    r#type: "button",
                                                    class: "{badge_cls}",
                                                    title: "Click to cycle status",
                                                    onclick: move |_| {
                                                        spawn(async move {
                                                            let Ok(token) = state.ensure_access_token().await else { return; };
                                                            let client = state.client.read().clone();
                                                            match client.update_task_status(&token, tid, next_status).await {
                                                                Ok(_) => state.reload_all().await,
                                                                Err(e) => state.set_error(e.display_message()),
                                                            }
                                                        });
                                                    },
                                                    "{task.status.label()}"
                                                    IconRefresh { size: 11 }
                                                }
                                                if let Some(due) = task.due_at.as_deref() {
                                                    span {
                                                        class: if is_overdue { "badge badge-danger" } else { "badge badge-primary" },
                                                        IconClock { size: 11 }
                                                        if is_overdue { "Overdue · " } else { "Due " }
                                                        "{format_due_display(due)}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    div { class: "row-gap",
                                        button {
                                            r#type: "button",
                                            class: "btn btn-ghost btn-icon",
                                            title: "Edit task",
                                            aria_label: "Edit task",
                                            onclick: move |_| {
                                                editing_task.set(Some(task_for_edit.clone()));
                                                show_task_modal.set(true);
                                            },
                                            IconEdit { size: 15 }
                                        }
                                        if task_confirming {
                                            button {
                                                r#type: "button",
                                                class: "btn btn-danger btn-sm",
                                                onclick: move |_| {
                                                    confirm_delete_task.set(None);
                                                    spawn(async move {
                                                        let Ok(token) = state.ensure_access_token().await else { return; };
                                                        let client = state.client.read().clone();
                                                        match client.delete_task(&token, tid).await {
                                                            Ok(_) => {
                                                                state.reload_all().await;
                                                                state.set_notice("Task deleted.");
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
                                                title: "Delete task",
                                                aria_label: "Delete task",
                                                onclick: move |_| confirm_delete_task.set(Some(tid)),
                                                IconTrash { size: 15 }
                                            }
                                        }
                                    }
                                }

                                if !task.description.trim().is_empty() {
                                    p { class: "task-desc", "{task.description}" }
                                }

                                if !task_files.is_empty() {
                                    div { class: "file-list",
                                        for f in task_files {
                                            {
                                                let fid = f.id;
                                                let fpath = f.storage_path.clone().unwrap_or_default();
                                                let fname = f.file_name.clone();
                                                let fmime = f.mime_type.clone();
                                                let size_lbl = format_file_size(f.size_bytes);
                                                let ext_lbl = file_badge_label(&f.file_name, &f.mime_type);
                                                let ext_cls = file_badge_class(ext_lbl);
                                                let path_for_del = fpath.clone();
                                                let file_confirming = *confirm_delete_file.read() == Some(fid);

                                                rsx! {
                                                    div { key: "{fid}", class: "file-row",
                                                        span { class: "{ext_cls}", "{ext_lbl}" }
                                                        div { class: "file-info",
                                                            div { class: "file-name", "{f.file_name}" }
                                                            div { class: "file-meta", "{size_lbl} · {f.mime_type}" }
                                                        }
                                                        div { class: "row-gap",
                                                            button {
                                                                r#type: "button",
                                                                class: "btn btn-secondary btn-sm",
                                                                onclick: move |_| {
                                                                    let p = fpath.clone();
                                                                    let n = fname.clone();
                                                                    let m = fmime.clone();
                                                                    spawn(async move {
                                                                        let Ok(token) = state.ensure_access_token().await else { return; };
                                                                        let client = state.client.read().clone();
                                                                        match client.create_owner_signed_url(&token, &p, &n, &m, 300).await {
                                                                            Ok(signed) => platform::open_download_url(&signed.url, &signed.file_name),
                                                                            Err(e) => state.set_error(e.display_message()),
                                                                        }
                                                                    });
                                                                },
                                                                IconDownload { size: 13 }
                                                                "Download"
                                                            }
                                                            if file_confirming {
                                                                button {
                                                                    r#type: "button",
                                                                    class: "btn btn-danger btn-sm",
                                                                    onclick: move |_| {
                                                                        confirm_delete_file.set(None);
                                                                        let p = path_for_del.clone();
                                                                        spawn(async move {
                                                                            let Ok(token) = state.ensure_access_token().await else { return; };
                                                                            let client = state.client.read().clone();
                                                                            if !p.is_empty() {
                                                                                let _ = client.delete_storage_object(&token, &p).await;
                                                                            }
                                                                            match client.delete_task_file_record(&token, fid).await {
                                                                                Ok(_) => {
                                                                                    state.reload_all().await;
                                                                                    state.set_notice("File removed.");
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
                                                                    class: "btn btn-ghost btn-sm",
                                                                    title: "Remove file",
                                                                    onclick: move |_| confirm_delete_file.set(Some(fid)),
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

                                FileUploader {
                                    input_id: format!("upload-task-{tid}"),
                                    subject_id: sid,
                                    task_id: Some(tid),
                                    button_label: "Attach file".to_string(),
                                    compact: true,
                                    on_uploaded: move |_| {},
                                }
                            }
                        }
                    }
                }
            }
        }

        // General Subject Files Section
        div { class: "card",
            h2 { style: "margin:0 0 6px;font-size:18px;font-weight:740;",
                "Subject Files & Lecture Notes ({general_files.len()})"
            }
            p { class: "muted", style: "margin:0 0 14px;",
                "Upload syllabi, lecture slides, or reference materials for this subject."
            }

            if !general_files.is_empty() {
                div { class: "file-list", style: "margin-bottom:14px;",
                    for f in general_files {
                        {
                            let fid = f.id;
                            let fpath = f.storage_path.clone().unwrap_or_default();
                            let fname = f.file_name.clone();
                            let fmime = f.mime_type.clone();
                            let size_lbl = format_file_size(f.size_bytes);
                            let ext_lbl = file_badge_label(&f.file_name, &f.mime_type);
                            let ext_cls = file_badge_class(ext_lbl);
                            let path_for_del = fpath.clone();
                            let file_confirming = *confirm_delete_file.read() == Some(fid);

                            rsx! {
                                div { key: "{fid}", class: "file-row",
                                    span { class: "{ext_cls}", "{ext_lbl}" }
                                    div { class: "file-info",
                                        div { class: "file-name", "{f.file_name}" }
                                        div { class: "file-meta", "{size_lbl} · {f.mime_type}" }
                                    }
                                    div { class: "row-gap",
                                        button {
                                            r#type: "button",
                                            class: "btn btn-secondary btn-sm",
                                            onclick: move |_| {
                                                let p = fpath.clone();
                                                let n = fname.clone();
                                                let m = fmime.clone();
                                                spawn(async move {
                                                    let Ok(token) = state.ensure_access_token().await else { return; };
                                                    let client = state.client.read().clone();
                                                    match client.create_owner_signed_url(&token, &p, &n, &m, 300).await {
                                                        Ok(signed) => platform::open_download_url(&signed.url, &signed.file_name),
                                                        Err(e) => state.set_error(e.display_message()),
                                                    }
                                                });
                                            },
                                            IconDownload { size: 13 }
                                            "Download"
                                        }
                                        if file_confirming {
                                            button {
                                                r#type: "button",
                                                class: "btn btn-danger btn-sm",
                                                onclick: move |_| {
                                                    confirm_delete_file.set(None);
                                                    let p = path_for_del.clone();
                                                    spawn(async move {
                                                        let Ok(token) = state.ensure_access_token().await else { return; };
                                                        let client = state.client.read().clone();
                                                        if !p.is_empty() {
                                                            let _ = client.delete_storage_object(&token, &p).await;
                                                        }
                                                        match client.delete_task_file_record(&token, fid).await {
                                                            Ok(_) => {
                                                                state.reload_all().await;
                                                                state.set_notice("File removed.");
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
                                                class: "btn btn-ghost btn-sm",
                                                title: "Remove file",
                                                onclick: move |_| confirm_delete_file.set(Some(fid)),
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

            FileUploader {
                input_id: format!("upload-subject-{sid}"),
                subject_id: sid,
                task_id: None,
                button_label: "Upload subject files".to_string(),
                on_uploaded: move |_| {},
            }
        }

        if *show_subject_modal.read() {
            SubjectModal {
                editing: Some(subject.clone()),
                initial_sessions: subject_sessions,
                on_close: move |_| show_subject_modal.set(false),
                on_saved: move |_| show_subject_modal.set(false),
            }
        }

        if *show_task_modal.read() {
            TaskModal {
                subject_id: sid,
                editing: editing_task.read().clone(),
                on_close: move |_| show_task_modal.set(false),
                on_saved: move |_| show_task_modal.set(false),
            }
        }
    }
}
