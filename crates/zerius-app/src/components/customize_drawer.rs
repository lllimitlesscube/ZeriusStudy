use dioxus::prelude::*;

use crate::components::icons::{
    IconCalendar, IconCheck, IconPalette, IconRotateCcw, IconSliders, IconSparkles, IconX,
};
use crate::state::{
    AppState, BackgroundStyle, BlockStyle, CardStyle, DensityScale, FontStyle, RadiusScale,
    ThemeMode, ACCENT_PRESETS, STUDIO_PRESETS,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DrawerTab {
    Theme,
    Layout,
    Timetable,
}

#[component]
pub fn CustomizeDrawer() -> Element {
    let mut state = use_context::<AppState>();
    let mut active_tab = use_signal(|| DrawerTab::Theme);

    if !*state.customize_open.read() {
        return rsx! {};
    }

    let prefs = state.prefs.read().clone();
    let tab = *active_tab.read();
    let active_preset = prefs.matching_preset_id();

    let cs_time = if prefs.use_12h_time {
        "9:00 AM"
    } else {
        "09:00"
    };
    let math_time = if prefs.use_12h_time {
        "11:00 AM"
    } else {
        "11:00"
    };
    let cs_meta = if prefs.show_room {
        format!("{cs_time} · B302")
    } else {
        cs_time.to_string()
    };
    let math_meta = if prefs.show_room {
        format!("{math_time} · A104")
    } else {
        math_time.to_string()
    };

    rsx! {
        div {
            class: "drawer-backdrop",
            onclick: move |_| state.customize_open.set(false),
            aside {
                class: "drawer-panel",
                role: "dialog",
                aria_modal: "true",
                aria_label: "Customize Studio",
                onclick: move |evt| evt.stop_propagation(),

                // Header
                div { class: "drawer-header",
                    div { class: "row-gap",
                        div { class: "drawer-badge-icon", IconPalette { size: 18 } }
                        div {
                            h2 { class: "drawer-title", "Customize Studio" }
                            span { class: "drawer-subtitle", "Live preview · auto-saved" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon",
                        aria_label: "Close customize studio",
                        onclick: move |_| state.customize_open.set(false),
                        IconX { size: 18 }
                    }
                }

                // Live Mini-Preview Stage (pinned across all tabs)
                div { class: "studio-preview",
                    div { class: "studio-preview-card",
                        div { class: "studio-preview-topbar",
                            span { class: "studio-preview-label", "Mon · Live Preview" }
                            span { class: "studio-preview-pill", "{prefs.theme.label()}" }
                        }
                        div { class: "studio-preview-grid",
                            div {
                                class: "studio-preview-block",
                                style: "--accent: var(--primary); --accent-rgb: var(--primary-rgb);",
                                div { class: "studio-preview-block-top",
                                    span { class: "studio-preview-code", "CS101" }
                                    if prefs.show_section {
                                        span { class: "studio-preview-sec", "S1" }
                                    }
                                }
                                span { class: "studio-preview-meta", "{cs_meta}" }
                            }
                            div {
                                class: "studio-preview-block",
                                style: "--accent: #059669; --accent-rgb: 5, 150, 105;",
                                div { class: "studio-preview-block-top",
                                    span { class: "studio-preview-code", "MATH201" }
                                    if prefs.show_section {
                                        span { class: "studio-preview-sec", "S2" }
                                    }
                                }
                                span { class: "studio-preview-meta", "{math_meta}" }
                            }
                        }
                    }
                }

                // Tabs
                div { class: "drawer-tabs", role: "tablist",
                    button {
                        r#type: "button",
                        role: "tab",
                        aria_selected: if tab == DrawerTab::Theme { "true" } else { "false" },
                        class: if tab == DrawerTab::Theme { "drawer-tab active" } else { "drawer-tab" },
                        onclick: move |_| active_tab.set(DrawerTab::Theme),
                        IconSparkles { size: 13 }
                        "Theme"
                    }
                    button {
                        r#type: "button",
                        role: "tab",
                        aria_selected: if tab == DrawerTab::Layout { "true" } else { "false" },
                        class: if tab == DrawerTab::Layout { "drawer-tab active" } else { "drawer-tab" },
                        onclick: move |_| active_tab.set(DrawerTab::Layout),
                        IconSliders { size: 13 }
                        "Layout"
                    }
                    button {
                        r#type: "button",
                        role: "tab",
                        aria_selected: if tab == DrawerTab::Timetable { "true" } else { "false" },
                        class: if tab == DrawerTab::Timetable { "drawer-tab active" } else { "drawer-tab" },
                        onclick: move |_| active_tab.set(DrawerTab::Timetable),
                        IconCalendar { size: 13 }
                        "Timetable"
                    }
                }

                // Scrollable Body
                div { class: "drawer-body",
                    match tab {
                        DrawerTab::Theme => rsx! {
                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Studio Presets" }
                                div { class: "preset-gallery",
                                    for (id, name, subtitle, preview_bg, preview_surface, preview_accent) in STUDIO_PRESETS.iter().copied() {
                                        {
                                            let is_active = active_preset == Some(id);
                                            rsx! {
                                                button {
                                                    key: "{id}",
                                                    r#type: "button",
                                                    class: if is_active { "preset-tile active" } else { "preset-tile" },
                                                    aria_pressed: if is_active { "true" } else { "false" },
                                                    onclick: move |_| {
                                                        state.update_prefs(|p| p.apply_preset(id));
                                                    },
                                                    div {
                                                        class: "preset-mini-ui",
                                                        style: "background:{preview_bg};",
                                                        div {
                                                            class: "preset-mini-rail",
                                                            style: "background:{preview_surface};",
                                                            span {
                                                                class: "preset-mini-dot",
                                                                style: "background:{preview_accent};",
                                                            }
                                                            span { class: "preset-mini-rail-line" }
                                                            span { class: "preset-mini-rail-line short" }
                                                        }
                                                        div { class: "preset-mini-body",
                                                            span {
                                                                class: "preset-mini-bar",
                                                                style: "background:{preview_accent};",
                                                            }
                                                            div { class: "preset-mini-cards",
                                                                span {
                                                                    class: "preset-mini-card",
                                                                    style: "background:{preview_surface};border-left-color:{preview_accent};",
                                                                }
                                                                span {
                                                                    class: "preset-mini-card",
                                                                    style: "background:{preview_surface};border-left-color:#059669;",
                                                                }
                                                            }
                                                        }
                                                        if is_active {
                                                            span { class: "preset-check",
                                                                IconCheck { size: 11 }
                                                            }
                                                        }
                                                    }
                                                    div { class: "preset-tile-meta",
                                                        span { class: "preset-tile-name", "{name}" }
                                                        span { class: "preset-tile-sub", "{subtitle}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Color Mode" }
                                div { class: "visual-grid-4",
                                    button {
                                        r#type: "button",
                                        class: if prefs.theme == ThemeMode::System { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.theme == ThemeMode::System { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.theme = ThemeMode::System),
                                        div { class: "mode-preview mode-preview-system",
                                            div { class: "mode-half mode-half-light",
                                                div { class: "mode-mini-card",
                                                    span { class: "mode-mini-accent" }
                                                    span { class: "mode-mini-line" }
                                                }
                                            }
                                            div { class: "mode-half mode-half-dark",
                                                div { class: "mode-mini-card",
                                                    span { class: "mode-mini-accent" }
                                                    span { class: "mode-mini-line" }
                                                }
                                            }
                                            if prefs.theme == ThemeMode::System {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "System" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.theme == ThemeMode::Light { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.theme == ThemeMode::Light { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.theme = ThemeMode::Light),
                                        div { class: "mode-preview mode-preview-light",
                                            div { class: "mode-mini-card",
                                                span { class: "mode-mini-accent" }
                                                span { class: "mode-mini-line" }
                                                span { class: "mode-mini-line short" }
                                            }
                                            if prefs.theme == ThemeMode::Light {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Light" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.theme == ThemeMode::Dark { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.theme == ThemeMode::Dark { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.theme = ThemeMode::Dark),
                                        div { class: "mode-preview mode-preview-dark",
                                            div { class: "mode-mini-card",
                                                span { class: "mode-mini-accent" }
                                                span { class: "mode-mini-line" }
                                                span { class: "mode-mini-line short" }
                                            }
                                            if prefs.theme == ThemeMode::Dark {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Dark" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.theme == ThemeMode::Amoled { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.theme == ThemeMode::Amoled { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.theme = ThemeMode::Amoled),
                                        div { class: "mode-preview mode-preview-amoled",
                                            div { class: "mode-mini-card",
                                                span { class: "mode-mini-accent" }
                                                span { class: "mode-mini-line" }
                                                span { class: "mode-mini-line short" }
                                            }
                                            if prefs.theme == ThemeMode::Amoled {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "AMOLED" }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Accent Color" }
                                div { class: "color-swatches accent-swatches-row",
                                    for (name, hex) in ACCENT_PRESETS.iter().copied() {
                                        {
                                            let selected = prefs.accent_hex.eq_ignore_ascii_case(hex);
                                            rsx! {
                                                button {
                                                    key: "{hex}",
                                                    r#type: "button",
                                                    title: "{name}",
                                                    aria_label: "Accent {name}",
                                                    aria_pressed: if selected { "true" } else { "false" },
                                                    class: if selected { "accent-swatch-lg selected" } else { "accent-swatch-lg" },
                                                    style: "background:{hex};",
                                                    onclick: move |_| {
                                                        state.update_prefs(|p| p.accent_hex = hex.to_string());
                                                    },
                                                    if selected {
                                                        IconCheck { size: 14 }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                label { class: "accent-picker-row",
                                    input {
                                        class: "native-color-input",
                                        r#type: "color",
                                        value: "{prefs.accent_hex}",
                                        aria_label: "Custom accent color",
                                        oninput: move |e| {
                                            let val = e.value();
                                            state.update_prefs(|p| p.accent_hex = val);
                                        },
                                    }
                                    span { class: "accent-picker-label", "Custom accent" }
                                    span { class: "studio-hex-code", "{prefs.accent_hex.to_uppercase()}" }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Canvas Background" }
                                div { class: "visual-grid-3",
                                    button {
                                        r#type: "button",
                                        class: if prefs.background == BackgroundStyle::Clean { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.background == BackgroundStyle::Clean { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.background = BackgroundStyle::Clean),
                                        div { class: "visual-swatch visual-swatch-clean",
                                            if prefs.background == BackgroundStyle::Clean {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Clean" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.background == BackgroundStyle::Ambient { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.background == BackgroundStyle::Ambient { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.background = BackgroundStyle::Ambient),
                                        div { class: "visual-swatch visual-swatch-ambient",
                                            if prefs.background == BackgroundStyle::Ambient {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Ambient" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.background == BackgroundStyle::Grid { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.background == BackgroundStyle::Grid { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.background = BackgroundStyle::Grid),
                                        div { class: "visual-swatch visual-swatch-grid",
                                            if prefs.background == BackgroundStyle::Grid {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Grid" }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Card Surface" }
                                div { class: "visual-grid-3",
                                    button {
                                        r#type: "button",
                                        class: if prefs.card_style == CardStyle::Solid { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.card_style == CardStyle::Solid { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.card_style = CardStyle::Solid),
                                        div { class: "visual-swatch visual-swatch-surface",
                                            span { class: "visual-swatch-card visual-swatch-solid" }
                                            if prefs.card_style == CardStyle::Solid {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Solid" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.card_style == CardStyle::Glass { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.card_style == CardStyle::Glass { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.card_style = CardStyle::Glass),
                                        div { class: "visual-swatch visual-swatch-surface glass-bg",
                                            span { class: "visual-swatch-card visual-swatch-glass" }
                                            if prefs.card_style == CardStyle::Glass {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Glass" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.card_style == CardStyle::Outline { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.card_style == CardStyle::Outline { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.card_style = CardStyle::Outline),
                                        div { class: "visual-swatch visual-swatch-surface",
                                            span { class: "visual-swatch-card visual-swatch-outline" }
                                            if prefs.card_style == CardStyle::Outline {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Outline" }
                                    }
                                }
                            }
                        },

                        DrawerTab::Layout => rsx! {
                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Corner Radius" }
                                div { class: "visual-grid-3",
                                    button {
                                        r#type: "button",
                                        class: if prefs.radius == RadiusScale::Sharp { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.radius == RadiusScale::Sharp { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.radius = RadiusScale::Sharp),
                                        div { class: "radius-box-wrap",
                                            span { class: "radius-box radius-box-sharp" }
                                            if prefs.radius == RadiusScale::Sharp {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Sharp" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.radius == RadiusScale::Balanced { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.radius == RadiusScale::Balanced { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.radius = RadiusScale::Balanced),
                                        div { class: "radius-box-wrap",
                                            span { class: "radius-box radius-box-balanced" }
                                            if prefs.radius == RadiusScale::Balanced {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Balanced" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.radius == RadiusScale::Soft { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.radius == RadiusScale::Soft { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.radius = RadiusScale::Soft),
                                        div { class: "radius-box-wrap",
                                            span { class: "radius-box radius-box-soft" }
                                            if prefs.radius == RadiusScale::Soft {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Soft" }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Density" }
                                div { class: "visual-grid-3",
                                    button {
                                        r#type: "button",
                                        class: if prefs.density == DensityScale::Compact { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.density == DensityScale::Compact { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.density = DensityScale::Compact),
                                        div { class: "density-lines density-lines-compact",
                                            span { class: "density-bar" }
                                            span { class: "density-bar mid" }
                                            span { class: "density-bar short" }
                                            if prefs.density == DensityScale::Compact {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Compact" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.density == DensityScale::Comfortable { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.density == DensityScale::Comfortable { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.density = DensityScale::Comfortable),
                                        div { class: "density-lines density-lines-normal",
                                            span { class: "density-bar" }
                                            span { class: "density-bar mid" }
                                            span { class: "density-bar short" }
                                            if prefs.density == DensityScale::Comfortable {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Normal" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.density == DensityScale::Spacious { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.density == DensityScale::Spacious { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.density = DensityScale::Spacious),
                                        div { class: "density-lines density-lines-spacious",
                                            span { class: "density-bar" }
                                            span { class: "density-bar mid" }
                                            span { class: "density-bar short" }
                                            if prefs.density == DensityScale::Spacious {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Spacious" }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Typography" }
                                div { class: "visual-grid-3",
                                    button {
                                        r#type: "button",
                                        class: if prefs.font == FontStyle::Sans { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.font == FontStyle::Sans { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.font = FontStyle::Sans),
                                        div { class: "font-sample-wrap",
                                            span { class: "font-sample font-sample-sans", "Aa" }
                                            if prefs.font == FontStyle::Sans {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Sans" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.font == FontStyle::Rounded { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.font == FontStyle::Rounded { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.font = FontStyle::Rounded),
                                        div { class: "font-sample-wrap",
                                            span { class: "font-sample font-sample-rounded", "Aa" }
                                            if prefs.font == FontStyle::Rounded {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Rounded" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.font == FontStyle::Mono { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.font == FontStyle::Mono { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.font = FontStyle::Mono),
                                        div { class: "font-sample-wrap",
                                            span { class: "font-sample font-sample-mono", "Aa" }
                                            if prefs.font == FontStyle::Mono {
                                                span { class: "visual-tile-check", IconCheck { size: 10 } }
                                            }
                                        }
                                        span { class: "visual-tile-label", "Mono" }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Navigation" }
                                div { class: "switch-group",
                                    label { class: "switch-row",
                                        div {
                                            div { class: "switch-title", "Compact icon rail" }
                                            div { class: "switch-desc", "Collapse desktop sidebar to icons only" }
                                        }
                                        input {
                                            class: "toggle-switch",
                                            r#type: "checkbox",
                                            checked: prefs.sidebar_collapsed,
                                            onchange: move |e| {
                                                let v = e.checked();
                                                state.update_prefs(|p| p.sidebar_collapsed = v);
                                            },
                                        }
                                    }
                                }
                            }
                        },

                        DrawerTab::Timetable => rsx! {
                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Class Block Style" }
                                div { class: "block-style-grid",
                                    button {
                                        r#type: "button",
                                        class: if prefs.block_style == BlockStyle::Tint { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.block_style == BlockStyle::Tint { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.block_style = BlockStyle::Tint),
                                        div { class: "block-preview-card block-preview-tint",
                                            div { class: "block-preview-head",
                                                span { "CS101" }
                                                span { class: "block-preview-sec", "S1" }
                                            }
                                            span { class: "block-preview-meta", "{cs_time}" }
                                        }
                                        span { class: "visual-tile-label", "Soft Tint" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.block_style == BlockStyle::Solid { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.block_style == BlockStyle::Solid { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.block_style = BlockStyle::Solid),
                                        div { class: "block-preview-card block-preview-solid",
                                            div { class: "block-preview-head",
                                                span { "CS101" }
                                                span { class: "block-preview-sec", "S1" }
                                            }
                                            span { class: "block-preview-meta", "{cs_time}" }
                                        }
                                        span { class: "visual-tile-label", "Solid Color" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: if prefs.block_style == BlockStyle::Minimal { "visual-tile active" } else { "visual-tile" },
                                        aria_pressed: if prefs.block_style == BlockStyle::Minimal { "true" } else { "false" },
                                        onclick: move |_| state.update_prefs(|p| p.block_style = BlockStyle::Minimal),
                                        div { class: "block-preview-card block-preview-minimal",
                                            div { class: "block-preview-head",
                                                span { "CS101" }
                                                span { class: "block-preview-sec", "S1" }
                                            }
                                            span { class: "block-preview-meta", "{cs_time}" }
                                        }
                                        span { class: "visual-tile-label", "Minimal" }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Week Start & Clock" }
                                div { class: "studio-group",
                                    div { class: "mode-grid-2",
                                        button {
                                            r#type: "button",
                                            class: if !prefs.sunday_first { "theme-seg-btn active" } else { "theme-seg-btn" },
                                            onclick: move |_| state.update_prefs(|p| p.sunday_first = false),
                                            "Start Monday"
                                        }
                                        button {
                                            r#type: "button",
                                            class: if prefs.sunday_first { "theme-seg-btn active" } else { "theme-seg-btn" },
                                            onclick: move |_| state.update_prefs(|p| p.sunday_first = true),
                                            "Start Sunday"
                                        }
                                    }
                                    div { class: "mode-grid-2",
                                        button {
                                            r#type: "button",
                                            class: if !prefs.use_12h_time { "theme-seg-btn active" } else { "theme-seg-btn" },
                                            onclick: move |_| state.update_prefs(|p| p.use_12h_time = false),
                                            "24-hour (14:30)"
                                        }
                                        button {
                                            r#type: "button",
                                            class: if prefs.use_12h_time { "theme-seg-btn active" } else { "theme-seg-btn" },
                                            onclick: move |_| state.update_prefs(|p| p.use_12h_time = true),
                                            "12-hour (2:30 PM)"
                                        }
                                    }
                                }
                            }

                            div { class: "drawer-section",
                                div { class: "drawer-section-label", "Display Details" }
                                div { class: "switch-group",
                                    label { class: "switch-row",
                                        div {
                                            div { class: "switch-title", "Classroom number" }
                                            div { class: "switch-desc", "Show room on class blocks" }
                                        }
                                        input {
                                            class: "toggle-switch",
                                            r#type: "checkbox",
                                            checked: prefs.show_room,
                                            onchange: move |e| {
                                                let v = e.checked();
                                                state.update_prefs(|p| p.show_room = v);
                                            },
                                        }
                                    }
                                    label { class: "switch-row",
                                        div {
                                            div { class: "switch-title", "Section badge" }
                                            div { class: "switch-desc", "Show class section on blocks" }
                                        }
                                        input {
                                            class: "toggle-switch",
                                            r#type: "checkbox",
                                            checked: prefs.show_section,
                                            onchange: move |e| {
                                                let v = e.checked();
                                                state.update_prefs(|p| p.show_section = v);
                                            },
                                        }
                                    }
                                    label { class: "switch-row",
                                        div {
                                            div { class: "switch-title", "Live time indicator" }
                                            div { class: "switch-desc", "Pulsing red line on today" }
                                        }
                                        input {
                                            class: "toggle-switch",
                                            r#type: "checkbox",
                                            checked: prefs.show_now_line,
                                            onchange: move |e| {
                                                let v = e.checked();
                                                state.update_prefs(|p| p.show_now_line = v);
                                            },
                                        }
                                    }
                                    label { class: "switch-row",
                                        div {
                                            div { class: "switch-title", "KPI stats strip" }
                                            div { class: "switch-desc", "Summary counters above timetable" }
                                        }
                                        input {
                                            class: "toggle-switch",
                                            r#type: "checkbox",
                                            checked: prefs.show_kpis,
                                            onchange: move |e| {
                                                let v = e.checked();
                                                state.update_prefs(|p| p.show_kpis = v);
                                            },
                                        }
                                    }
                                    label { class: "switch-row",
                                        div {
                                            div { class: "switch-title", "Upcoming homework" }
                                            div { class: "switch-desc", "Soonest tasks panel below grid" }
                                        }
                                        input {
                                            class: "toggle-switch",
                                            r#type: "checkbox",
                                            checked: prefs.show_upcoming,
                                            onchange: move |e| {
                                                let v = e.checked();
                                                state.update_prefs(|p| p.show_upcoming = v);
                                            },
                                        }
                                    }
                                }
                            }
                        },
                    }
                }

                // Footer
                div { class: "drawer-footer",
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-sm",
                        onclick: move |_| state.reset_prefs(),
                        IconRotateCcw { size: 14 }
                        "Reset defaults"
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-primary btn-sm",
                        onclick: move |_| state.customize_open.set(false),
                        "Done"
                    }
                }
            }
        }
    }
}
