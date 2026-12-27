use dioxus::prelude::*;

use crate::components::{
    IconAlert, IconBook, IconCalendar, IconCheckCircle, IconShare, SetupBanner, ThemeToggle,
};
use crate::routes::Route;
use crate::state::AppState;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    Login,
    Register,
}

#[component]
pub fn AuthPage(mode: AuthMode) -> Element {
    let state = use_context::<AppState>();
    let nav = use_navigator();

    let mut active_mode = use_signal(|| mode);
    let mut display_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut submitting = use_signal(|| false);
    let mut error_msg = use_signal(|| Option::<String>::None);
    let mut info_msg = use_signal(|| Option::<String>::None);

    use_effect(move || {
        let booted = *state.auth_booted.read();
        let signed_in = state.session.read().is_some();
        if booted && signed_in {
            nav.replace(Route::Timetable {});
        }
    });

    let configured = state.client.read().is_configured();

    let on_submit = move |evt: FormEvent| {
        evt.prevent_default();
        if *submitting.read() {
            return;
        }
        let email_val = email.read().clone();
        let pass_val = password.read().clone();
        let name_val = display_name.read().clone();
        let current_mode = *active_mode.read();

        error_msg.set(None);
        info_msg.set(None);
        submitting.set(true);

        spawn(async move {
            let client = state.client.read().clone();
            match current_mode {
                AuthMode::Login => match client.sign_in(&email_val, &pass_val).await {
                    Ok(session) => {
                        state.apply_session(session);
                        state.reload_all().await;
                        nav.replace(Route::Timetable {});
                    }
                    Err(err) => {
                        error_msg.set(Some(err.display_message()));
                    }
                },
                AuthMode::Register => {
                    match client.sign_up(&email_val, &pass_val, &name_val).await {
                        Ok(res) => {
                            if let Some(session) = res.session {
                                state.apply_session(session);
                                state.reload_all().await;
                                nav.replace(Route::Timetable {});
                            } else if res.confirmation_required {
                                info_msg.set(Some(
                                    "Account created! Check your email inbox to confirm your address, then sign in."
                                        .to_string(),
                                ));
                                active_mode.set(AuthMode::Login);
                            }
                        }
                        Err(err) => {
                            error_msg.set(Some(err.display_message()));
                        }
                    }
                }
            }
            submitting.set(false);
        });
    };

    let is_register = *active_mode.read() == AuthMode::Register;

    rsx! {
        div { class: "auth-page",
            div { class: "auth-theme-corner",
                ThemeToggle { show_label: true }
            }

            div { class: "auth-card",
                div { class: "brand", style: "padding:0;",
                    div { class: "brand-mark", style: "width:42px;height:42px;font-size:19px;", "Z" }
                    div {
                        span { class: "brand-name", style: "font-size:20px;", "ZeriusStudy" }
                        span { class: "brand-sub", "Your calm study workspace" }
                    }
                }

                h1 { style: "margin:20px 0 4px;font-size:21px;font-weight:760;letter-spacing:-0.025em;",
                    if is_register { "Create your study space" } else { "Welcome back" }
                }
                p { class: "muted", style: "margin:0;",
                    if is_register {
                        "Keep your classes, homework, and shared notes in one place."
                    } else {
                        "Sign in to view your schedule and upcoming homework."
                    }
                }

                if !configured {
                    div { style: "margin-top:16px;",
                        SetupBanner {}
                    }
                }

                div { class: "auth-tabs",
                    button {
                        r#type: "button",
                        class: if !is_register { "pill-tab active" } else { "pill-tab" },
                        onclick: move |_| {
                            active_mode.set(AuthMode::Login);
                            error_msg.set(None);
                            info_msg.set(None);
                        },
                        "Sign in"
                    }
                    button {
                        r#type: "button",
                        class: if is_register { "pill-tab active" } else { "pill-tab" },
                        onclick: move |_| {
                            active_mode.set(AuthMode::Register);
                            error_msg.set(None);
                            info_msg.set(None);
                        },
                        "Create account"
                    }
                }

                if let Some(msg) = error_msg.read().as_ref() {
                    div { class: "alert alert-error",
                        IconAlert { size: 16 }
                        div { class: "alert-body", "{msg}" }
                    }
                }
                if let Some(msg) = info_msg.read().as_ref() {
                    div { class: "alert alert-success",
                        IconCheckCircle { size: 16 }
                        div { class: "alert-body", "{msg}" }
                    }
                }

                form { onsubmit: on_submit,
                    if is_register {
                        div { class: "field",
                            label { "Display name" }
                            input {
                                class: "input",
                                r#type: "text",
                                placeholder: "e.g. Alex Chen",
                                value: "{display_name}",
                                oninput: move |e| display_name.set(e.value()),
                            }
                        }
                    }

                    div { class: "field",
                        label { "Email address" }
                        input {
                            class: "input",
                            r#type: "email",
                            placeholder: "you@university.edu",
                            value: "{email}",
                            oninput: move |e| email.set(e.value()),
                        }
                    }

                    div { class: "field",
                        label { "Password" }
                        input {
                            class: "input",
                            r#type: "password",
                            placeholder: if is_register { "At least 8 characters" } else { "Enter your password" },
                            value: "{password}",
                            oninput: move |e| password.set(e.value()),
                        }
                    }

                    button {
                        r#type: "submit",
                        class: "btn btn-primary btn-block",
                        style: "padding:11px 16px;margin-top:6px;",
                        disabled: *submitting.read() || !configured,
                        if *submitting.read() {
                            if is_register { "Creating account…" } else { "Signing in…" }
                        } else if is_register {
                            "Create Account"
                        } else {
                            "Sign In"
                        }
                    }
                }

                div { class: "feature-pills",
                    span { class: "feature-pill",
                        IconCalendar { size: 12 }
                        "Weekly Timetable"
                    }
                    span { class: "feature-pill",
                        IconBook { size: 12 }
                        "Homework & Files"
                    }
                    span { class: "feature-pill",
                        IconShare { size: 12 }
                        "One-Click Share"
                    }
                }
            }
        }
    }
}
