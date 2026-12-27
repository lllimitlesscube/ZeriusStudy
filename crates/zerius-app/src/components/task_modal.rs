use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{rfc3339_to_datetime_local, validate_task_draft, TaskDraft, TaskItem, TaskStatus};

use crate::components::icons::{IconAlert, IconX};
use crate::state::AppState;

#[component]
pub fn TaskModal(
    subject_id: Uuid,
    editing: Option<TaskItem>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    let state = use_context::<AppState>();
    let editing_id = editing.as_ref().map(|t| t.id);

    let mut title = use_signal(|| {
        editing
            .as_ref()
            .map(|t| t.title.clone())
            .unwrap_or_default()
    });
    let mut description = use_signal(|| {
        editing
            .as_ref()
            .map(|t| t.description.clone())
            .unwrap_or_default()
    });
    let mut due_local = use_signal(|| {
        editing
            .as_ref()
            .and_then(|t| t.due_at.as_deref())
            .map(rfc3339_to_datetime_local)
            .unwrap_or_default()
    });
    let mut status = use_signal(|| {
        editing
            .as_ref()
            .map(|t| t.status)
            .unwrap_or(TaskStatus::Todo)
    });
    let mut error_msg = use_signal(|| Option::<String>::None);
    let mut saving = use_signal(|| false);

    let on_submit = move |evt: FormEvent| {
        evt.prevent_default();
        if *saving.read() {
            return;
        }
        let due_raw = due_local.read().trim().to_string();
        let draft = TaskDraft {
            title: title.read().clone(),
            description: description.read().clone(),
            due_at: if due_raw.is_empty() { None } else { Some(due_raw) },
            status: *status.read(),
        };
        if let Err(err) = validate_task_draft(&draft) {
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
            let res = match editing_id {
                Some(id) => client.update_task(&token, id, &draft).await,
                None => client.create_task(&token, subject_id, &draft).await,
            };
            saving.set(false);
            match res {
                Ok(_) => {
                    state.reload_all().await;
                    state.set_notice(if editing_id.is_some() {
                        "Task updated."
                    } else {
                        "Homework task added."
                    });
                    on_saved.call(());
                }
                Err(e) => error_msg.set(Some(e.display_message())),
            }
        });
    };

    let heading = if editing_id.is_some() {
        "Edit Task / Homework"
    } else {
        "Add Task / Homework"
    };

    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| on_close.call(()),
            div {
                class: "modal-card",
                style: "max-width: 520px;",
                onclick: move |evt| evt.stop_propagation(),

                div { class: "modal-header",
                    h3 { class: "modal-title", "{heading}" }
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

                form { onsubmit: on_submit,
                    div { class: "field",
                        label { "Title *" }
                        input {
                            class: "input",
                            placeholder: "e.g. Problem Set 3",
                            value: "{title}",
                            oninput: move |e| title.set(e.value()),
                        }
                    }

                    div { class: "field",
                        label { "Description" }
                        textarea {
                            class: "textarea",
                            placeholder: "Instructions, submission format, links, or checklist…",
                            value: "{description}",
                            oninput: move |e| description.set(e.value()),
                        }
                    }

                    div { class: "form-grid-2",
                        div { class: "field",
                            label { "Due date & time" }
                            input {
                                class: "input",
                                r#type: "datetime-local",
                                value: "{due_local}",
                                oninput: move |e| due_local.set(e.value()),
                            }
                        }
                        div { class: "field",
                            label { "Status" }
                            select {
                                class: "select",
                                value: "{status.read().as_str()}",
                                onchange: move |e| {
                                    if let Some(st) = TaskStatus::parse(&e.value()) {
                                        status.set(st);
                                    }
                                },
                                option { value: "todo", "To do" }
                                option { value: "in_progress", "In progress" }
                                option { value: "done", "Done" }
                            }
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
                            if *saving.read() { "Saving…" } else if editing_id.is_some() { "Save changes" } else { "Create task" }
                        }
                    }
                }
            }
        }
    }
}
