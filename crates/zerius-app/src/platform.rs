use dioxus::prelude::*;
use serde_json::json;

use zerius_core::hex_to_rgb;
use zerius_supabase::AuthSession;

use crate::state::{ThemeMode, UiPrefs};

const SESSION_STORAGE_KEY: &str = "zerius_study_session_v1";
const THEME_STORAGE_KEY: &str = "zerius_study_theme_v1";
const PREFS_STORAGE_KEY: &str = "zerius_study_prefs_v1";

pub async fn load_ui_prefs() -> UiPrefs {
    let prefs_key = json!(PREFS_STORAGE_KEY);
    let legacy_key = json!(THEME_STORAGE_KEY);
    let script = format!(
        r#"
        try {{
            const raw = window.localStorage.getItem({prefs_key});
            if (raw) {{
                dioxus.send({{ kind: "prefs", data: raw }});
            }} else {{
                const legacy = window.localStorage.getItem({legacy_key});
                dioxus.send({{ kind: "legacy", data: legacy ?? "system" }});
            }}
        }} catch (_e) {{
            dioxus.send({{ kind: "legacy", data: "system" }});
        }}
        "#
    );
    let mut eval = document::eval(&script);
    if let Ok(val) = eval.recv::<serde_json::Value>().await {
        let kind = val.get("kind").and_then(|v| v.as_str()).unwrap_or("");
        let data = val.get("data").and_then(|v| v.as_str()).unwrap_or("");
        if kind == "prefs" {
            if let Ok(parsed) = serde_json::from_str::<UiPrefs>(data) {
                return parsed;
            }
        } else if kind == "legacy" {
            let mut prefs = UiPrefs::default();
            prefs.theme = ThemeMode::parse(data);
            return prefs;
        }
    }
    UiPrefs::default()
}

pub fn save_ui_prefs(prefs: &UiPrefs) {
    let Ok(serialized) = serde_json::to_string(prefs) else {
        return;
    };
    let key_js = json!(PREFS_STORAGE_KEY);
    let val_js = json!(serialized);
    let legacy_key = json!(THEME_STORAGE_KEY);
    let legacy_val = json!(prefs.theme.as_str());
    let script = format!(
        "try {{ window.localStorage.setItem({key_js}, {val_js}); window.localStorage.setItem({legacy_key}, {legacy_val}); }} catch (_e) {{}}"
    );
    let _ = document::eval(&script);
}

fn shift_rgb(rgb: (u8, u8, u8), factor: f32) -> (u8, u8, u8) {
    let adj = |c: u8| -> u8 {
        if factor >= 0.0 {
            (c as f32 + (255.0 - c as f32) * factor).round().clamp(0.0, 255.0) as u8
        } else {
            (c as f32 * (1.0 + factor)).round().clamp(0.0, 255.0) as u8
        }
    };
    (adj(rgb.0), adj(rgb.1), adj(rgb.2))
}

fn rgb_hex(rgb: (u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.0, rgb.1, rgb.2)
}

pub fn apply_ui_prefs(prefs: &UiPrefs) {
    let base_rgb = hex_to_rgb(&prefs.accent_hex);
    let light_hex = rgb_hex(base_rgb);
    let light_hover = rgb_hex(shift_rgb(base_rgb, -0.14));
    let light_rgb_str = format!("{}, {}, {}", base_rgb.0, base_rgb.1, base_rgb.2);

    // Slightly brighten accent on dark / AMOLED backgrounds so contrast stays crisp.
    let dark_rgb = shift_rgb(base_rgb, 0.16);
    let dark_hex = rgb_hex(dark_rgb);
    let dark_hover = rgb_hex(shift_rgb(dark_rgb, 0.18));
    let dark_rgb_str = format!("{}, {}, {}", dark_rgb.0, dark_rgb.1, dark_rgb.2);

    let mode_js = json!(prefs.theme.as_str());
    let bg_js = json!(prefs.background.as_str());
    let card_js = json!(prefs.card_style.as_str());
    let radius_js = json!(prefs.radius.as_str());
    let density_js = json!(prefs.density.as_str());
    let font_js = json!(prefs.font.as_str());
    let block_js = json!(prefs.block_style.as_str());

    let light_hex_js = json!(light_hex);
    let light_hover_js = json!(light_hover);
    let light_rgb_js = json!(light_rgb_str);
    let dark_hex_js = json!(dark_hex);
    let dark_hover_js = json!(dark_hover);
    let dark_rgb_js = json!(dark_rgb_str);

    let script = format!(
        r#"
        try {{
            const root = document.documentElement;
            const mode = {mode_js};
            window.__zeriusThemeMode = mode;
            window.__zeriusAccent = {{
                light: {{ p: {light_hex_js}, h: {light_hover_js}, rgb: {light_rgb_js} }},
                dark: {{ p: {dark_hex_js}, h: {dark_hover_js}, rgb: {dark_rgb_js} }}
            }};

            root.setAttribute("data-bg", {bg_js});
            root.setAttribute("data-card", {card_js});
            root.setAttribute("data-radius", {radius_js});
            root.setAttribute("data-density", {density_js});
            root.setAttribute("data-font", {font_js});
            root.setAttribute("data-block-style", {block_js});

            const mq = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)");
            const resolveTheme = (m) => {{
                if (m === "dark" || m === "light" || m === "amoled") return m;
                return (mq && mq.matches) ? "dark" : "light";
            }};
            const applyResolved = (resolved) => {{
                root.setAttribute("data-theme", resolved);
                const isDark = (resolved === "dark" || resolved === "amoled");
                root.style.colorScheme = isDark ? "dark" : "light";
                const a = window.__zeriusAccent;
                if (a) {{
                    const pal = isDark ? a.dark : a.light;
                    root.style.setProperty("--primary", pal.p);
                    root.style.setProperty("--primary-hover", pal.h);
                    root.style.setProperty("--primary-rgb", pal.rgb);
                }}
            }};
            applyResolved(resolveTheme(mode));
            if (mq && !window.__zeriusThemeListener) {{
                window.__zeriusThemeListener = () => {{
                    if (window.__zeriusThemeMode === "system") {{
                        applyResolved(mq.matches ? "dark" : "light");
                    }}
                }};
                if (mq.addEventListener) {{
                    mq.addEventListener("change", window.__zeriusThemeListener);
                }} else if (mq.addListener) {{
                    mq.addListener(window.__zeriusThemeListener);
                }}
            }}
        }} catch (_e) {{}}
        "#
    );
    let _ = document::eval(&script);
}

pub async fn load_session() -> Option<AuthSession> {
    let mut eval = document::eval(
        r#"
        try {
            const raw = window.localStorage.getItem("zerius_study_session_v1");
            dioxus.send(raw ?? null);
        } catch (_e) {
            dioxus.send(null);
        }
        "#,
    );
    let val = eval.recv::<Option<String>>().await.ok()??;
    serde_json::from_str::<AuthSession>(&val).ok()
}

pub fn save_session(session: &AuthSession) {
    let Ok(serialized) = serde_json::to_string(session) else {
        return;
    };
    let key_json = serde_json::to_string(SESSION_STORAGE_KEY).unwrap_or_default();
    let val_json = serde_json::to_string(&serialized).unwrap_or_default();
    let script = format!(
        "try {{ window.localStorage.setItem({key_json}, {val_json}); }} catch (_e) {{}}"
    );
    let _ = document::eval(&script);
}

pub fn clear_session() {
    let script = format!(
        "try {{ window.localStorage.removeItem({}); }} catch (_e) {{}}",
        json!(SESSION_STORAGE_KEY)
    );
    let _ = document::eval(&script);
}

pub async fn copy_to_clipboard(text: &str) -> bool {
    let payload = json!(text);
    let script = format!(
        r#"
        (async () => {{
            const text = {payload};
            try {{
                if (navigator.clipboard && navigator.clipboard.writeText) {{
                    await navigator.clipboard.writeText(text);
                    dioxus.send(true);
                    return;
                }}
            }} catch (_e) {{}}
            try {{
                const ta = document.createElement("textarea");
                ta.value = text;
                ta.style.position = "fixed";
                ta.style.opacity = "0";
                document.body.appendChild(ta);
                ta.focus();
                ta.select();
                const ok = document.execCommand("copy");
                document.body.removeChild(ta);
                dioxus.send(!!ok);
            }} catch (_e2) {{
                dioxus.send(false);
            }}
        }})();
        "#
    );
    let mut eval = document::eval(&script);
    eval.recv::<bool>().await.unwrap_or(false)
}

pub fn open_download_url(url: &str, file_name: &str) {
    let url_js = json!(url);
    let name_js = json!(file_name);
    let script = format!(
        r#"
        try {{
            const a = document.createElement("a");
            a.href = {url_js};
            a.download = {name_js};
            a.target = "_blank";
            a.rel = "noopener noreferrer";
            document.body.appendChild(a);
            a.click();
            document.body.removeChild(a);
        }} catch (_e) {{
            window.open({url_js}, "_blank", "noopener,noreferrer");
        }}
        "#
    );
    let _ = document::eval(&script);
}

#[cfg(target_arch = "wasm32")]
pub async fn detect_browser_origin() -> Option<String> {
    let mut eval = document::eval(
        r#"
        try {
            const origin = window.location && window.location.origin;
            if (origin && (origin.startsWith("http://") || origin.startsWith("https://"))) {
                dioxus.send(origin);
            } else {
                dioxus.send(null);
            }
        } catch (_e) {
            dioxus.send(null);
        }
        "#,
    );
    eval.recv::<Option<String>>().await.ok()?
}
