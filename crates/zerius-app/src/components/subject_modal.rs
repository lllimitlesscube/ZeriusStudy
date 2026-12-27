use dioxus::prelude::*;

use zerius_core::{
    find_conflicts_for_slot, validate_subject_draft, ClassSession, DayOfWeek, NewSessionInput,
    Subject, SubjectDraft, SUBJECT_COLOR_PALETTE,
};

use crate::components::icons::{IconAlert, IconCheck, IconPlus, IconTrash, IconX};
use crate::state::AppState;

#[component]
pub fn SubjectModal(
    editing: Option<Subject>,
    initial_sessions: Vec<ClassSession>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    let state = use_context::<AppState>();
    let editing_id = editing.as_ref().map(|s| s.id);

    let mut subject_code = use_signal(|| {
        editing
            .as_ref()
            .map(|s| s.subject_code.clone())
            .unwrap_or_default()
    });
    let mut subject_name = use_signal(|| {
        editing
            .as_ref()
            .map(|s| s.subject_name.clone())
            .unwrap_or_default()
    });
    let mut section = use_signal(|| {
        editing
            .as_ref()
            .map(|s| s.section.clone())
            .unwrap_or_else(|| "1".to_string())
    });
    let mut term = use_signal(|| editing.as_ref().map(|s| s.term.clone()).unwrap_or_default());
    let mut color_hex = use_signal(|| {
        editing
            .as_ref()
            .map(|s| s.color_hex.clone())
            .unwrap_or_else(|| SUBJECT_COLOR_PALETTE[0].1.to_string())
    });
    let mut notes = use_signal(|| editing.as_ref().map(|s| s.notes.clone()).unwrap_or_default());
    let mut slots = use_signal(|| {
        if initial_sessions.is_empty() {
            vec![NewSessionInput {
                day_of_week: 1,
                start_time: "09:00".to_string(),
                end_time: "10:30".to_string(),
                classroom_number: String::new(),
            }]
        } else {
            initial_sessions
                .iter()
                .map(|s| NewSessionInput {
                    day_of_week: s.day_of_week,
                    start_time: s.start_hhmm(),
                    end_time: s.end_hhmm(),
                    classroom_number: s.classroom_number.clone(),
                })
                .collect()
        }
    });

    let mut error_msg = use_signal(|| Option::<String>::None);
    let mut saving = use_signal(|| false);

    // Live overlap detection against existing timetable sessions.
    let existing_sessions = state.sessions.read().clone();
    let all_subjects = state.subjects.read().clone();
    let overlap_warnings: Vec<String> = {
        let mut msgs = Vec::new();
        for (idx, slot) in slots.read().iter().enumerate() {
            let conflicts = find_conflicts_for_slot(
                &existing_sessions,
                slot.day_of_week,
                &slot.start_time,
                &slot.end_time,
                editing_id,
            );
            for c in conflicts {
                let code = all_subjects
                    .iter()
                    .find(|s| s.id == c.subject_id)
                    .map(|s| s.subject_code.as_str())
                    .unwrap_or("another class");
                let day_lbl = DayOfWeek::from_number(slot.day_of_week)
                    .map(|d| d.short_label())
                    .unwrap_or("Day");
                msgs.push(format!(
                    "Slot {} ({} {}–{}) overlaps with {} ({}–{}).",
                    idx + 1,
                    day_lbl,
                    slot.start_time,
                    slot.end_time,
                    code,
                    c.start_hhmm(),
                    c.end_hhmm()
                ));
            }
        }
        msgs
    };

    let on_submit = move |evt: FormEvent| {
        evt.prevent_default();
        if *saving.read() {
            return;
        }
        let draft = SubjectDraft {
            subject_code: subject_code.read().clone(),
            subject_name: subject_name.read().clone(),
            section: section.read().clone(),
            term: term.read().clone(),
            color_hex: color_hex.read().clone(),
            notes: notes.read().clone(),
            sessions: slots.read().clone(),
        };

        if let Err(err) = validate_subject_draft(&draft) {
            error_msg.set(Some(err.to_string()));
            return;
        }

        error_msg.set(None);
        saving.set(true);
        spawn(async move {
            let token = match state.ensure_access_token().await {
                Ok(t) => t,
                Err(e) => {
                    error_msg.set(Some(e.display_message()));
                    saving.set(false);
                    return;
                }
            };
            let client = state.client.read().clone();
            let result = match editing_id {
                Some(id) => client.update_subject_with_sessions(&token, id, &draft).await,
                None => client.create_subject_with_sessions(&token, &draft).await,
            };
            saving.set(false);
            match result {
                Ok(_) => {
                    state.reload_all().await;
                    state.set_notice(if editing_id.is_some() {
                        "Subject updated."
                    } else {
                        "Subject added to your timetable."
                    });
                    on_saved.call(());
                }
                Err(e) => {
                    error_msg.set(Some(e.display_message()));
                }
            }
        });
    };

    let title = if editing_id.is_some() {
        "Edit Subject Class"
    } else {
        "Add Subject Class"
    };

    let slot_count = slots.read().len();

    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| on_close.call(()),
            div {
                class: "modal-card",
                onclick: move |evt| evt.stop_propagation(),

                div { class: "modal-header",
                    h3 { class: "modal-title", "{title}" }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon",
                        aria_label: "Close modal",
                        onclick: move |_| on_close.call(()),
                        IconX { size: 18 }
                    }
                }

                if let Some(msg) = error_msg.read().as_ref() {
                    div { class: "alert alert-error",
                        IconAlert { size: 16 }
                        div { class: "alert-body", "{msg}" }
                    }
                }

                if !overlap_warnings.is_empty() {
                    div { class: "alert alert-warning",
                        IconAlert { size: 16 }
                        div { class: "alert-body",
                            strong { "Schedule overlap detected:" }
                            ul { style: "margin:6px 0 0;padding-left:18px;",
                                for w in overlap_warnings {
                                    li { "{w}" }
                                }
                            }
                        }
                    }
                }

                form { onsubmit: on_submit,
                    div { class: "form-grid-2",
                        div { class: "field",
                            label { "Subject ID *" }
                            input {
                                class: "input",
                                placeholder: "e.g. CS101",
                                value: "{subject_code}",
                                oninput: move |e| subject_code.set(e.value()),
                            }
                        }
                        div { class: "field",
                            label { "Class Section *" }
                            input {
                                class: "input",
                                placeholder: "e.g. 1 or SEC-A",
                                value: "{section}",
                                oninput: move |e| section.set(e.value()),
                            }
                        }
                    }

                    div { class: "form-grid-2",
                        div { class: "field",
                            label { "Subject Name (optional)" }
                            input {
                                class: "input",
                                placeholder: "e.g. Data Structures",
                                value: "{subject_name}",
                                oninput: move |e| subject_name.set(e.value()),
                            }
                        }
                        div { class: "field",
                            label { "Term / Semester (optional)" }
                            input {
                                class: "input",
                                placeholder: "e.g. 2026/2",
                                value: "{term}",
                                oninput: move |e| term.set(e.value()),
                            }
                        }
                    }

                    div { class: "field",
                        label { "Color tag" }
                        {
                            let current_color = color_hex.read().clone();
                            let is_custom_color = !SUBJECT_COLOR_PALETTE
                                .iter()
                                .any(|(_, hex)| current_color.eq_ignore_ascii_case(hex));
                            rsx! {
                                div { class: "color-swatches",
                                    for (name, hex) in SUBJECT_COLOR_PALETTE.iter().copied() {
                                        {
                                            let selected = current_color.eq_ignore_ascii_case(hex);
                                            rsx! {
                                                button {
                                                    key: "{hex}",
                                                    r#type: "button",
                                                    title: "{name}",
                                                    aria_label: "Color {name}",
                                                    aria_pressed: if selected { "true" } else { "false" },
                                                    class: if selected { "color-swatch selected" } else { "color-swatch" },
                                                    style: "background: {hex};",
                                                    onclick: move |_| color_hex.set(hex.to_string()),
                                                    if selected {
                                                        IconCheck { size: 13 }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    label {
                                        class: if is_custom_color { "custom-color-swatch selected" } else { "custom-color-swatch" },
                                        style: if is_custom_color { format!("background: {current_color};") } else { String::new() },
                                        title: "Pick custom subject color",
                                        input {
                                            class: "custom-color-input",
                                            r#type: "color",
                                            aria_label: "Pick custom subject color",
                                            value: "{current_color}",
                                            oninput: move |e| color_hex.set(e.value()),
                                        }
                                        if is_custom_color {
                                            IconCheck { size: 13 }
                                        } else {
                                            IconPlus { size: 13 }
                                        }
                                    }
                                    span { class: "color-hex-chip", "{current_color.to_uppercase()}" }
                                }
                            }
                        }
                    }

                    div { class: "row-between", style: "margin-bottom:8px;",
                        label { style: "font-size:12.5px;font-weight:600;color:var(--text-secondary);",
                            "Class Times & Rooms *"
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-secondary btn-sm",
                            onclick: move |_| {
                                let last_room = slots
                                    .read()
                                    .last()
                                    .map(|s| s.classroom_number.clone())
                                    .unwrap_or_default();
                                slots.write().push(NewSessionInput {
                                    day_of_week: 3,
                                    start_time: "09:00".to_string(),
                                    end_time: "10:30".to_string(),
                                    classroom_number: last_room,
                                });
                            },
                            IconPlus { size: 14 }
                            "Add meeting time"
                        }
                    }

                    for idx in 0..slot_count {
                        {
                            let slot = slots.read()[idx].clone();
                            rsx! {
                                div { key: "slot-{idx}", class: "slot-editor-row",
                                    div { class: "form-grid-2",
                                        div { class: "field", style: "margin-bottom:8px;",
                                            label { "Day of week" }
                                            select {
                                                class: "select",
                                                value: "{slot.day_of_week}",
                                                onchange: move |e| {
                                                    if let Ok(d) = e.value().parse::<u8>() {
                                                        if let Some(s) = slots.write().get_mut(idx) {
                                                            s.day_of_week = d;
                                                        }
                                                    }
                                                },
                                                for d in DayOfWeek::ALL {
                                                    option {
                                                        value: "{d.number()}",
                                                        selected: d.number() == slot.day_of_week,
                                                        "{d.full_label()}"
                                                    }
                                                }
                                            }
                                        }
                                        div { class: "field", style: "margin-bottom:8px;",
                                            label { "Classroom number *" }
                                            input {
                                                class: "input",
                                                placeholder: "e.g. EN-301",
                                                value: "{slot.classroom_number}",
                                                oninput: move |e| {
                                                    if let Some(s) = slots.write().get_mut(idx) {
                                                        s.classroom_number = e.value();
                                                    }
                                                },
                                            }
                                        }
                                    }

                                    div { class: "form-grid-2",
                                        div { class: "field", style: "margin-bottom:0;",
                                            label { "Start time" }
                                            input {
                                                class: "input",
                                                r#type: "time",
                                                value: "{slot.start_time}",
                                                oninput: move |e| {
                                                    if let Some(s) = slots.write().get_mut(idx) {
                                                        s.start_time = e.value();
                                                    }
                                                },
                                            }
                                        }
                                        div { class: "field", style: "margin-bottom:0;",
                                            label { "End time" }
                                            input {
                                                class: "input",
                                                r#type: "time",
                                                value: "{slot.end_time}",
                                                oninput: move |e| {
                                                    if let Some(s) = slots.write().get_mut(idx) {
                                                        s.end_time = e.value();
                                                    }
                                                },
                                            }
                                        }
                                    }

                                    if slot_count > 1 {
                                        div { style: "display:flex;justify-content:flex-end;margin-top:8px;",
                                            button {
                                                r#type: "button",
                                                class: "btn btn-ghost btn-sm",
                                                onclick: move |_| {
                                                    if slots.read().len() > 1 {
                                                        slots.write().remove(idx);
                                                    }
                                                },
                                                IconTrash { size: 13 }
                                                "Remove slot"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "field", style: "margin-top:10px;",
                        label { "Notes (optional)" }
                        textarea {
                            class: "textarea",
                            placeholder: "Instructor office hours, grading weights, Zoom link…",
                            value: "{notes}",
                            oninput: move |e| notes.set(e.value()),
                        }
                    }

                    div { class: "modal-footer",
                        button {
                            r#type: "button",
                            class: "btn btn-secondary",
                            onclick: move |_| on_close.call(()),
                            "Cancel"
                        }
                        button {
                            r#type: "submit",
                            class: "btn btn-primary",
                            disabled: *saving.read(),
                            if *saving.read() { "Saving…" } else if editing_id.is_some() { "Save changes" } else { "Add Subject" }
                        }
                    }
                }
            }
        }
    }
}
