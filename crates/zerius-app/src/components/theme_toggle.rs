use dioxus::prelude::*;

use crate::components::icons::{IconMonitor, IconMoon, IconSun, IconZap};
use crate::state::{AppState, ThemeMode};

#[component]
pub fn ThemeToggle(#[props(default = false)] show_label: bool) -> Element {
    let state = use_context::<AppState>();
    let current = state.prefs.read().theme;
    let next = current.next_cycle();
    let tooltip = format!("Theme: {} (click for {})", current.label(), next.label());

    rsx! {
        button {
            r#type: "button",
            class: if show_label { "theme-toggle theme-toggle-labeled" } else { "theme-toggle" },
            title: "{tooltip}",
            aria_label: "{tooltip}",
            onclick: move |_| state.set_theme(next),
            match current {
                ThemeMode::Light => rsx! { IconSun { size: 16 } },
                ThemeMode::Dark => rsx! { IconMoon { size: 16 } },
                ThemeMode::Amoled => rsx! { IconZap { size: 15 } },
                ThemeMode::System => rsx! { IconMonitor { size: 16 } },
            }
            if show_label {
                span { "{current.label()}" }
            }
        }
    }
}
