use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use zerius_core::{ClassSession, ShareLink, Subject, TaskFile, TaskItem};
use zerius_supabase::{ApiError, AuthSession, SupabaseClient, SupabaseConfig};

use crate::platform;

/// Curated accent color presets for the Customization Studio.
pub const ACCENT_PRESETS: &[(&str, &str)] = &[
    ("Indigo", "#4F46E5"),
    ("Ocean", "#0284C7"),
    ("Emerald", "#059669"),
    ("Violet", "#7C3AED"),
    ("Rose", "#E11D48"),
    ("Amber", "#D97706"),
    ("Cyan", "#0891B2"),
    ("Sunset", "#EA580C"),
];

/// One-click Studio theme presets `(id, name, subtitle, preview_bg, preview_surface, preview_accent)`.
pub const STUDIO_PRESETS: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("default", "Default Indigo", "Balanced modern workspace", "#f5f7fb", "#ffffff", "#4F46E5"),
    ("midnight_oled", "Midnight OLED", "Pure black + cyan edge", "#000000", "#090b10", "#0891B2"),
    ("nordic_paper", "Nordic Paper", "Crisp light + emerald", "#f8fafc", "#ffffff", "#059669"),
    ("cyber_mono", "Cyber Mono", "Dark grid + monospace", "#090d16", "#111827", "#7C3AED"),
    ("rose_focus", "Rose Glass", "Frosted glass + soft pill", "#111827", "#1e293b", "#E11D48"),
    ("warm_amber", "Warm Amber", "Airy light + amber glow", "#faf8f5", "#ffffff", "#D97706"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
    Amoled,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Amoled => "amoled",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            "amoled" => Self::Amoled,
            _ => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::Amoled => "AMOLED",
        }
    }

    pub fn next_cycle(self) -> Self {
        match self {
            Self::System => Self::Dark,
            Self::Dark => Self::Amoled,
            Self::Amoled => Self::Light,
            Self::Light => Self::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundStyle {
    Clean,
    #[default]
    Ambient,
    Grid,
}

impl BackgroundStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clean => "clean",
            Self::Ambient => "ambient",
            Self::Grid => "grid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardStyle {
    #[default]
    Solid,
    Glass,
    Outline,
}

impl CardStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Glass => "glass",
            Self::Outline => "outline",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RadiusScale {
    Sharp,
    #[default]
    Balanced,
    Soft,
}

impl RadiusScale {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sharp => "sharp",
            Self::Balanced => "balanced",
            Self::Soft => "soft",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DensityScale {
    Compact,
    #[default]
    Comfortable,
    Spacious,
}

impl DensityScale {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Comfortable => "comfortable",
            Self::Spacious => "spacious",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontStyle {
    #[default]
    Sans,
    Rounded,
    Mono,
}

impl FontStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sans => "sans",
            Self::Rounded => "rounded",
            Self::Mono => "mono",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockStyle {
    #[default]
    Tint,
    Solid,
    Minimal,
}

impl BlockStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tint => "tint",
            Self::Solid => "solid",
            Self::Minimal => "minimal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimetableLayoutPref {
    #[default]
    Rows,
    Columns,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPrefs {
    pub theme: ThemeMode,
    pub accent_hex: String,
    pub background: BackgroundStyle,
    pub card_style: CardStyle,
    pub radius: RadiusScale,
    pub density: DensityScale,
    pub font: FontStyle,
    pub block_style: BlockStyle,
    pub sidebar_collapsed: bool,
    pub timetable_layout: TimetableLayoutPref,
    pub show_weekends: bool,
    pub sunday_first: bool,
    pub use_12h_time: bool,
    pub show_room: bool,
    pub show_section: bool,
    pub show_now_line: bool,
    pub show_kpis: bool,
    pub show_upcoming: bool,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            accent_hex: "#4F46E5".to_string(),
            background: BackgroundStyle::Ambient,
            card_style: CardStyle::Solid,
            radius: RadiusScale::Balanced,
            density: DensityScale::Comfortable,
            font: FontStyle::Sans,
            block_style: BlockStyle::Tint,
            sidebar_collapsed: false,
            timetable_layout: TimetableLayoutPref::Rows,
            show_weekends: false,
            sunday_first: false,
            use_12h_time: false,
            show_room: true,
            show_section: true,
            show_now_line: true,
            show_kpis: true,
            show_upcoming: true,
        }
    }
}

impl UiPrefs {
    pub fn apply_preset(&mut self, id: &str) {
        match id {
            "midnight_oled" => {
                self.theme = ThemeMode::Amoled;
                self.accent_hex = "#0891B2".to_string();
                self.background = BackgroundStyle::Clean;
                self.card_style = CardStyle::Outline;
                self.radius = RadiusScale::Balanced;
                self.density = DensityScale::Comfortable;
                self.font = FontStyle::Sans;
                self.block_style = BlockStyle::Tint;
            }
            "nordic_paper" => {
                self.theme = ThemeMode::Light;
                self.accent_hex = "#059669".to_string();
                self.background = BackgroundStyle::Clean;
                self.card_style = CardStyle::Outline;
                self.radius = RadiusScale::Sharp;
                self.density = DensityScale::Spacious;
                self.font = FontStyle::Sans;
                self.block_style = BlockStyle::Minimal;
            }
            "cyber_mono" => {
                self.theme = ThemeMode::Dark;
                self.accent_hex = "#7C3AED".to_string();
                self.background = BackgroundStyle::Grid;
                self.card_style = CardStyle::Solid;
                self.radius = RadiusScale::Sharp;
                self.density = DensityScale::Compact;
                self.font = FontStyle::Mono;
                self.block_style = BlockStyle::Tint;
            }
            "rose_focus" => {
                self.theme = ThemeMode::Dark;
                self.accent_hex = "#E11D48".to_string();
                self.background = BackgroundStyle::Ambient;
                self.card_style = CardStyle::Glass;
                self.radius = RadiusScale::Soft;
                self.density = DensityScale::Comfortable;
                self.font = FontStyle::Rounded;
                self.block_style = BlockStyle::Solid;
            }
            "warm_amber" => {
                self.theme = ThemeMode::Light;
                self.accent_hex = "#D97706".to_string();
                self.background = BackgroundStyle::Ambient;
                self.card_style = CardStyle::Solid;
                self.radius = RadiusScale::Soft;
                self.density = DensityScale::Spacious;
                self.font = FontStyle::Rounded;
                self.block_style = BlockStyle::Tint;
            }
            _ => {
                self.theme = ThemeMode::System;
                self.accent_hex = "#4F46E5".to_string();
                self.background = BackgroundStyle::Ambient;
                self.card_style = CardStyle::Solid;
                self.radius = RadiusScale::Balanced;
                self.density = DensityScale::Comfortable;
                self.font = FontStyle::Sans;
                self.block_style = BlockStyle::Tint;
            }
        }
    }

    /// Returns the ID of the preset that exactly matches the current visual prefs.
    pub fn matching_preset_id(&self) -> Option<&'static str> {
        for &(id, _, _, _, _, _) in STUDIO_PRESETS {
            let mut probe = self.clone();
            probe.apply_preset(id);
            if self.theme == probe.theme
                && self.accent_hex.eq_ignore_ascii_case(&probe.accent_hex)
                && self.background == probe.background
                && self.card_style == probe.card_style
                && self.radius == probe.radius
                && self.density == probe.density
                && self.font == probe.font
                && self.block_style == probe.block_style
            {
                return Some(id);
            }
        }
        None
    }
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub client: Signal<SupabaseClient>,
    pub session: Signal<Option<AuthSession>>,
    pub auth_booted: Signal<bool>,
    pub subjects: Signal<Vec<Subject>>,
    pub sessions: Signal<Vec<ClassSession>>,
    pub tasks: Signal<Vec<TaskItem>>,
    pub files: Signal<Vec<TaskFile>>,
    pub share_links: Signal<Vec<ShareLink>>,
    pub loading_data: Signal<bool>,
    pub toast: Signal<Option<(String, bool)>>, // (message, is_error)
    pub prefs: Signal<UiPrefs>,
    pub customize_open: Signal<bool>,
}

impl AppState {
    pub fn init() -> Self {
        let cfg = SupabaseConfig::from_compile_env();
        let client = SupabaseClient::new(cfg).expect("Failed to initialize HTTP client");
        Self {
            client: use_signal(|| client),
            session: use_signal(|| None),
            auth_booted: use_signal(|| false),
            subjects: use_signal(Vec::new),
            sessions: use_signal(Vec::new),
            tasks: use_signal(Vec::new),
            files: use_signal(Vec::new),
            share_links: use_signal(Vec::new),
            loading_data: use_signal(|| false),
            toast: use_signal(|| None),
            prefs: use_signal(UiPrefs::default),
            customize_open: use_signal(|| false),
        }
    }

    pub fn update_prefs(mut self, f: impl FnOnce(&mut UiPrefs)) {
        let mut next = self.prefs.read().clone();
        f(&mut next);
        platform::save_ui_prefs(&next);
        platform::apply_ui_prefs(&next);
        self.prefs.set(next);
    }

    pub fn reset_prefs(self) {
        self.update_prefs(|p| *p = UiPrefs::default());
        self.set_notice("Appearance & layout reset to defaults.");
    }

    pub fn set_theme(self, mode: ThemeMode) {
        self.update_prefs(|p| p.theme = mode);
    }

    pub fn set_notice(mut self, message: impl Into<String>) {
        self.toast.set(Some((message.into(), false)));
    }

    pub fn set_error(mut self, message: impl Into<String>) {
        self.toast.set(Some((message.into(), true)));
    }

    pub fn clear_toast(mut self) {
        self.toast.set(None);
    }

    pub fn apply_session(mut self, session: AuthSession) {
        platform::save_session(&session);
        self.session.set(Some(session));
    }

    pub fn clear_local_session(mut self) {
        platform::clear_session();
        self.session.set(None);
        self.subjects.set(Vec::new());
        self.sessions.set(Vec::new());
        self.tasks.set(Vec::new());
        self.files.set(Vec::new());
        self.share_links.set(Vec::new());
    }

    /// Returns a fresh access token, refreshing automatically when near expiry.
    pub async fn ensure_access_token(self) -> Result<String, ApiError> {
        let current = self
            .session
            .read()
            .clone()
            .ok_or_else(|| ApiError::Unauthorized("Please sign in again.".into()))?;
        let now = chrono::Utc::now().timestamp();
        if !current.needs_refresh(now) {
            return Ok(current.access_token);
        }

        let client = self.client.read().clone();
        match client.refresh_session(&current.refresh_token).await {
            Ok(refreshed) => {
                let token = refreshed.access_token.clone();
                self.apply_session(refreshed);
                Ok(token)
            }
            Err(err) => {
                self.clear_local_session();
                Err(err)
            }
        }
    }

    pub async fn reload_all(mut self) {
        if !self.client.read().is_configured() {
            return;
        }
        let Ok(token) = self.ensure_access_token().await else {
            return;
        };
        self.loading_data.set(true);
        let client = self.client.read().clone();

        let subjects_res = client.fetch_subjects(&token).await;
        let sessions_res = client.fetch_class_sessions(&token).await;
        let tasks_res = client.fetch_tasks(&token, None).await;
        let files_res = client.fetch_task_files(&token, None).await;
        let shares_res = client.fetch_share_links(&token).await;

        self.loading_data.set(false);

        let mut first_err: Option<ApiError> = None;
        match subjects_res {
            Ok(v) => self.subjects.set(v),
            Err(e) => first_err = first_err.or(Some(e)),
        }
        match sessions_res {
            Ok(v) => self.sessions.set(v),
            Err(e) => first_err = first_err.or(Some(e)),
        }
        match tasks_res {
            Ok(v) => self.tasks.set(v),
            Err(e) => first_err = first_err.or(Some(e)),
        }
        match files_res {
            Ok(v) => self.files.set(v),
            Err(e) => first_err = first_err.or(Some(e)),
        }
        match shares_res {
            Ok(v) => self.share_links.set(v),
            Err(e) => first_err = first_err.or(Some(e)),
        }

        if let Some(err) = first_err {
            if err.is_unauthorized() {
                self.clear_local_session();
            }
            self.set_error(err.display_message());
        }
    }

    pub fn subject_by_id(&self, id: Uuid) -> Option<Subject> {
        self.subjects.read().iter().find(|s| s.id == id).cloned()
    }
}
