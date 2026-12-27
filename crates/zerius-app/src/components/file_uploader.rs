use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{build_storage_path, guess_mime_type, validate_upload_file};

use crate::components::icons::{IconAlert, IconUpload};
use crate::state::AppState;

#[component]
pub fn FileUploader(
    input_id: String,
    subject_id: Uuid,
    task_id: Option<Uuid>,
    button_label: String,
    #[props(default = false)] compact: bool,
    on_uploaded: EventHandler<()>,
) -> Element {
    let state = use_context::<AppState>();
    let mut uploading = use_signal(|| false);
    let mut status_text = use_signal(|| Option::<String>::None);
    let mut error_text = use_signal(|| Option::<String>::None);

    let on_change = move |evt: FormEvent| {
        if *uploading.read() {
            return;
        }
        let files = evt.files();
        if files.is_empty() {
            return;
        }

        uploading.set(true);
        error_text.set(None);
        status_text.set(Some(format!("Uploading {} file(s)…", files.len())));

        spawn(async move {
            let user_id = match state.session.read().as_ref().map(|s| s.user.id) {
                Some(id) => id,
                None => {
                    error_text.set(Some("Please sign in again.".into()));
                    status_text.set(None);
                    uploading.set(false);
                    return;
                }
            };
            let token = match state.ensure_access_token().await {
                Ok(t) => t,
                Err(e) => {
                    error_text.set(Some(e.display_message()));
                    status_text.set(None);
                    uploading.set(false);
                    return;
                }
            };

            let client = state.client.read().clone();
            let mut uploaded_count = 0usize;
            let mut last_err: Option<String> = None;

            for file in files {
                let raw_name = file.name();
                let bytes = match file.read_bytes().await {
                    Ok(b) => b.to_vec(),
                    Err(e) => {
                        last_err = Some(format!("Could not read {raw_name}: {e}"));
                        continue;
                    }
                };
                let size_bytes = bytes.len() as u64;
                if let Err(v_err) = validate_upload_file(&raw_name, size_bytes) {
                    last_err = Some(format!("{raw_name}: {v_err}"));
                    continue;
                }

                let file_uuid = Uuid::new_v4();
                let storage_path = build_storage_path(user_id, subject_id, file_uuid, &raw_name);
                let mime = guess_mime_type(&raw_name);
                let display_name = raw_name
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or(&raw_name)
                    .to_string();

                if let Err(e) = client
                    .upload_file_bytes(&token, &storage_path, mime, bytes)
                    .await
                {
                    last_err = Some(format!("{display_name}: {}", e.display_message()));
                    continue;
                }

                match client
                    .insert_task_file_record(
                        &token,
                        subject_id,
                        task_id,
                        &storage_path,
                        &display_name,
                        mime,
                        size_bytes,
                    )
                    .await
                {
                    Ok(_) => uploaded_count += 1,
                    Err(e) => {
                        // Avoid leaving orphaned objects in Storage if metadata insert fails.
                        let _ = client.delete_storage_object(&token, &storage_path).await;
                        last_err = Some(format!("{display_name}: {}", e.display_message()));
                    }
                }
            }

            uploading.set(false);
            status_text.set(None);
            if let Some(err) = last_err {
                error_text.set(Some(err));
            }
            if uploaded_count > 0 {
                state.reload_all().await;
                state.set_notice(format!("Uploaded {uploaded_count} file(s)."));
                on_uploaded.call(());
            }
        });
    };

    rsx! {
        div {
            if compact {
                div { class: "upload-inline",
                    label {
                        r#for: "{input_id}",
                        class: "file-input-btn btn-sm",
                        IconUpload { size: 13 }
                        if *uploading.read() { "Uploading…" } else { "{button_label}" }
                    }
                    input {
                        id: "{input_id}",
                        class: "file-input-hidden",
                        r#type: "file",
                        multiple: true,
                        disabled: *uploading.read(),
                        onchange: on_change,
                    }
                    if let Some(msg) = status_text.read().as_ref() {
                        span { class: "muted", "{msg}" }
                    }
                }
            } else {
                div { class: "upload-zone",
                    div {
                        label {
                            r#for: "{input_id}",
                            class: "file-input-btn",
                            IconUpload { size: 14 }
                            if *uploading.read() { "Uploading…" } else { "{button_label}" }
                        }
                        input {
                            id: "{input_id}",
                            class: "file-input-hidden",
                            r#type: "file",
                            multiple: true,
                            disabled: *uploading.read(),
                            onchange: on_change,
                        }
                    }
                    span { class: "muted",
                        if let Some(msg) = status_text.read().as_ref() {
                            "{msg}"
                        } else {
                            "Max 25 MB per file · PDF, images, Office, docs, ZIP"
                        }
                    }
                }
            }
            if let Some(err) = error_text.read().as_ref() {
                div { class: "alert alert-error", style: "margin-top:8px;margin-bottom:0;",
                    IconAlert { size: 15 }
                    div { class: "alert-body", "{err}" }
                }
            }
        }
    }
}
