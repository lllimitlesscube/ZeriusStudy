use dioxus::prelude::*;

use crate::components::{
    IconAlert, IconBook, IconCalendar, IconCheckCircle, IconPalette, IconShare, IconSidebar,
    IconUser, IconX,
};
use crate::routes::Route;
use crate::state::AppState;

#[component]
pub fn AppShell() -> Element {
    let mut state = use_context::<AppState>();
    let nav = use_navigator();
    let route = use_route::<Route>();

    let booted = *state.auth_booted.read();
    let session = state.session.read().clone();
    let collapsed = state.prefs.read().sidebar_collapsed;

    use_effect(move || {
        let is_booted = *state.auth_booted.read();
        let has_session = state.session.read().is_some();
        if is_booted && !has_session {
            nav.replace(Route::Login {});
        }
    });

    if !booted {
        return rsx! {
            div { class: "auth-page",
                div { class: "auth-card", style: "text-align:center;",
                    div { class: "brand-mark", style: "margin:0 auto 14px;width:44px;height:44px;font-size:20px;", "Z" }
                    h2 { style: "margin:0 0 6px;font-weight:750;", "ZeriusStudy" }
                    p { class: "muted", style: "margin:0;", "Loading your study workspace…" }
                }
            }
        };
    }

    let Some(user) = session.map(|s| s.user) else {
        return rsx! {};
    };

    let initial = user
        .display_name
        .chars()
        .next()
        .unwrap_or('S')
        .to_ascii_uppercase()
        .to_string();

    let is_timetable = matches!(route, Route::Home {} | Route::Timetable {});
    let is_subjects = matches!(route, Route::Subjects {} | Route::SubjectDetail { .. });
    let is_share = matches!(route, Route::ShareManage {});
    let is_account = matches!(route, Route::Account {});

    rsx! {
        div { class: "app-shell",
            // Desktop collapsible sidebar
            aside { class: if collapsed { "sidebar collapsed" } else { "sidebar" },
                div { class: "sidebar-top-row",
                    div { class: "brand",
                        div { class: "brand-mark", "Z" }
                        if !collapsed {
                            div {
                                span { class: "brand-name", "ZeriusStudy" }
                                span { class: "brand-sub", "Study Workspace" }
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon",
                        title: if collapsed { "Expand sidebar" } else { "Collapse sidebar" },
                        aria_label: if collapsed { "Expand sidebar" } else { "Collapse sidebar" },
                        onclick: move |_| state.update_prefs(|p| p.sidebar_collapsed = !p.sidebar_collapsed),
                        IconSidebar { size: 16 }
                    }
                }

                if !collapsed {
                    div { class: "nav-section-label", "Workspace" }
                }
                nav { class: "nav-list",
                    Link {
                        to: Route::Timetable {},
                        class: if is_timetable { "nav-link active" } else { "nav-link" },
                        title: "Timetable",
                        IconCalendar { size: 17 }
                        if !collapsed { "Timetable" }
                    }
                    Link {
                        to: Route::Subjects {},
                        class: if is_subjects { "nav-link active" } else { "nav-link" },
                        title: "Subjects",
                        IconBook { size: 17 }
                        if !collapsed { "Subjects" }
                    }
                    Link {
                        to: Route::ShareManage {},
                        class: if is_share { "nav-link active" } else { "nav-link" },
                        title: "Share Links",
                        IconShare { size: 17 }
                        if !collapsed { "Share Links" }
                    }
                    Link {
                        to: Route::Account {},
                        class: if is_account { "nav-link active" } else { "nav-link" },
                        title: "Account",
                        IconUser { size: 17 }
                        if !collapsed { "Account" }
                    }
                }

                div { class: "sidebar-footer",
                    button {
                        r#type: "button",
                        class: if collapsed { "theme-toggle" } else { "theme-toggle theme-toggle-labeled btn-block" },
                        title: "Customize Studio",
                        onclick: move |_| state.customize_open.set(true),
                        IconPalette { size: 15 }
                        if !collapsed { span { "Customize" } }
                    }
                    Link {
                        to: Route::Account {},
                        class: "user-chip-link",
                        title: "Open Account & Profile",
                        div { class: "user-chip",
                            div { class: "avatar-circle", "{initial}" }
                            if !collapsed {
                                div { class: "user-meta",
                                    div { class: "user-name", "{user.display_name}" }
                                    div { class: "user-email", "{user.email}" }
                                }
                            }
                        }
                    }
                }
            }

            // Mobile sticky header (single Customize action; Account lives in bottom nav)
            header { class: "mobile-header",
                div { class: "row-gap",
                    div { class: "brand-mark", style: "width:30px;height:30px;font-size:15px;", "Z" }
                    span { class: "brand-name", "ZeriusStudy" }
                }
                button {
                    r#type: "button",
                    class: "theme-toggle",
                    title: "Customize Studio",
                    aria_label: "Customize Studio",
                    onclick: move |_| state.customize_open.set(true),
                    IconPalette { size: 16 }
                }
            }

            // Active page content
            main { class: "main-area",
                Outlet::<Route> {}
            }

            // Floating toast notification (no layout shift)
            if let Some((msg, is_err)) = state.toast.read().clone() {
                div { class: "toast-container",
                    div {
                        class: if is_err { "toast-pill error" } else { "toast-pill success" },
                        span { class: "toast-icon",
                            if is_err {
                                IconAlert { size: 17 }
                            } else {
                                IconCheckCircle { size: 17 }
                            }
                        }
                        span { style: "flex:1;", "{msg}" }
                        button {
                            r#type: "button",
                            class: "toast-close",
                            aria_label: "Dismiss notification",
                            onclick: move |_| state.clear_toast(),
                            IconX { size: 15 }
                        }
                    }
                }
            }

            // Mobile bottom navigation
            nav { class: "bottom-nav",
                Link {
                    to: Route::Timetable {},
                    class: if is_timetable { "bottom-tab active" } else { "bottom-tab" },
                    IconCalendar { size: 18 }
                    "Timetable"
                }
                Link {
                    to: Route::Subjects {},
                    class: if is_subjects { "bottom-tab active" } else { "bottom-tab" },
                    IconBook { size: 18 }
                    "Subjects"
                }
                Link {
                    to: Route::ShareManage {},
                    class: if is_share { "bottom-tab active" } else { "bottom-tab" },
                    IconShare { size: 18 }
                    "Share"
                }
                Link {
                    to: Route::Account {},
                    class: if is_account { "bottom-tab active" } else { "bottom-tab" },
                    IconUser { size: 18 }
                    "Account"
                }
            }
        }
    }
}
