use chrono::{Datelike, Timelike};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 25 MiB per file (matches Supabase Storage bucket limit in 0002_rls_and_storage.sql).
pub const MAX_FILE_SIZE_BYTES: u64 = 25 * 1024 * 1024;

/// Preset accessible subject colors shown in the subject creation/edit form.
pub const SUBJECT_COLOR_PALETTE: &[(&str, &str)] = &[
    ("Indigo", "#4F46E5"),
    ("Ocean", "#0284C7"),
    ("Emerald", "#059669"),
    ("Amber", "#D97706"),
    ("Rose", "#E11D48"),
    ("Violet", "#7C3AED"),
    ("Teal", "#0D9488"),
    ("Slate", "#475569"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum DayOfWeek {
    Monday = 1,
    Tuesday = 2,
    Wednesday = 3,
    Thursday = 4,
    Friday = 5,
    Saturday = 6,
    Sunday = 7,
}

impl DayOfWeek {
    pub const ALL: [DayOfWeek; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    pub const WEEKDAYS: [DayOfWeek; 5] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
    ];

    pub const ALL_SUNDAY_FIRST: [DayOfWeek; 7] = [
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
    ];

    pub fn all_starting(sunday_first: bool) -> [DayOfWeek; 7] {
        if sunday_first {
            Self::ALL_SUNDAY_FIRST
        } else {
            Self::ALL
        }
    }

    pub fn from_number(n: u8) -> Option<Self> {
        match n {
            1 => Some(Self::Monday),
            2 => Some(Self::Tuesday),
            3 => Some(Self::Wednesday),
            4 => Some(Self::Thursday),
            5 => Some(Self::Friday),
            6 => Some(Self::Saturday),
            7 => Some(Self::Sunday),
            _ => None,
        }
    }

    pub fn number(self) -> u8 {
        self as u8
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Monday => "Mon",
            Self::Tuesday => "Tue",
            Self::Wednesday => "Wed",
            Self::Thursday => "Thu",
            Self::Friday => "Fri",
            Self::Saturday => "Sat",
            Self::Sunday => "Sun",
        }
    }

    pub fn full_label(self) -> &'static str {
        match self {
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
            Self::Sunday => "Sunday",
        }
    }

    pub fn today() -> Self {
        match chrono::Local::now().weekday() {
            chrono::Weekday::Mon => Self::Monday,
            chrono::Weekday::Tue => Self::Tuesday,
            chrono::Weekday::Wed => Self::Wednesday,
            chrono::Weekday::Thu => Self::Thursday,
            chrono::Weekday::Fri => Self::Friday,
            chrono::Weekday::Sat => Self::Saturday,
            chrono::Weekday::Sun => Self::Sunday,
        }
    }
}

/// Returns the current local time of day as minutes since midnight (`0..=1439`).
pub fn current_local_minutes() -> u16 {
    let now = chrono::Local::now();
    (now.hour() * 60 + now.minute()) as u16
}

/// Returns a warm time-of-day greeting for a 24-hour clock value (`0..=23`).
pub fn greeting_for_hour(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=16 => "Good afternoon",
        17..=21 => "Good evening",
        _ => "Good night",
    }
}

pub fn current_local_greeting() -> &'static str {
    greeting_for_hour(chrono::Local::now().hour())
}

pub fn format_today_friendly() -> String {
    chrono::Local::now().format("%A, %b %d").to_string()
}

/// Parses a `#RRGGBB` hex string into `(r, g, b)`, falling back to Indigo (`79, 70, 229`).
pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        ) {
            return (r, g, b);
        }
    }
    (79, 70, 229)
}

/// Maps a file name / MIME type to a compact uppercase badge label.
pub fn file_badge_label(file_name: &str, mime_type: &str) -> &'static str {
    let ext = file_name
        .rsplit('.')
        .next()
        .filter(|_| file_name.contains('.'))
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => return "PDF",
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "heic" => return "IMG",
        "doc" | "docx" | "odt" | "rtf" => return "DOC",
        "ppt" | "pptx" | "odp" | "key" => return "PPT",
        "xls" | "xlsx" | "ods" | "csv" => return "XLS",
        "zip" | "rar" | "7z" | "tar" | "gz" => return "ZIP",
        "txt" | "md" | "json" | "log" | "yaml" | "yml" | "toml" => return "TXT",
        _ => {}
    }
    let mime = mime_type.to_ascii_lowercase();
    if mime.contains("pdf") {
        "PDF"
    } else if mime.starts_with("image/") {
        "IMG"
    } else if mime.contains("word") || mime.contains("document") {
        "DOC"
    } else if mime.contains("presentation") || mime.contains("powerpoint") {
        "PPT"
    } else if mime.contains("spreadsheet") || mime.contains("excel") || mime.contains("csv") {
        "XLS"
    } else if mime.contains("zip") || mime.contains("compressed") || mime.contains("archive") {
        "ZIP"
    } else if mime.starts_with("text/") {
        "TXT"
    } else {
        "FILE"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    Todo,
    InProgress,
    Done,
}

impl TaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Done => "done",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "To do",
            Self::InProgress => "In progress",
            Self::Done => "Done",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "todo" => Some(Self::Todo),
            "in_progress" => Some(Self::InProgress),
            "done" => Some(Self::Done),
            _ => None,
        }
    }

    pub fn next_cycle(self) -> Self {
        match self {
            Self::Todo => Self::InProgress,
            Self::InProgress => Self::Done,
            Self::Done => Self::Todo,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub display_name: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    pub id: Uuid,
    #[serde(default)]
    pub user_id: Option<Uuid>,
    pub subject_code: String,
    #[serde(default)]
    pub subject_name: String,
    pub section: String,
    #[serde(default)]
    pub term: String,
    #[serde(default = "default_subject_color")]
    pub color_hex: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

fn default_subject_color() -> String {
    "#4F46E5".to_string()
}

impl Subject {
    pub fn display_title(&self) -> String {
        if self.subject_name.trim().is_empty() {
            self.subject_code.clone()
        } else {
            format!("{} — {}", self.subject_code, self.subject_name)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassSession {
    pub id: Uuid,
    pub subject_id: Uuid,
    #[serde(default)]
    pub user_id: Option<Uuid>,
    pub day_of_week: u8,
    /// Format from Postgres `time`: `"HH:MM:SS"` or `"HH:MM"`.
    pub start_time: String,
    /// Format from Postgres `time`: `"HH:MM:SS"` or `"HH:MM"`.
    pub end_time: String,
    pub classroom_number: String,
    #[serde(default)]
    pub created_at: Option<String>,
}

impl ClassSession {
    pub fn day(&self) -> Option<DayOfWeek> {
        DayOfWeek::from_number(self.day_of_week)
    }

    pub fn start_hhmm(&self) -> String {
        trim_time_to_hhmm(&self.start_time)
    }

    pub fn end_hhmm(&self) -> String {
        trim_time_to_hhmm(&self.end_time)
    }
}

pub fn trim_time_to_hhmm(raw: &str) -> String {
    let parts: Vec<&str> = raw.trim().split(':').collect();
    if parts.len() >= 2 {
        format!("{:0>2}:{:0>2}", parts[0], parts[1])
    } else {
        raw.trim().to_string()
    }
}

/// Formats minutes since midnight (`0..=1440`) as 24-hour (`09:30`) or 12-hour (`9:30 AM`).
pub fn format_minutes_display(minutes: u16, use_12h: bool) -> String {
    let clamped = minutes.min(24 * 60);
    let hour = clamped / 60;
    let minute = clamped % 60;
    if !use_12h {
        return format!("{hour:02}:{minute:02}");
    }
    let h_mod = hour % 24;
    let suffix = if h_mod < 12 { "AM" } else { "PM" };
    let h12 = match h_mod % 12 {
        0 => 12,
        other => other,
    };
    format!("{h12}:{minute:02} {suffix}")
}

/// Parses a `"HH:MM"` or `"HH:MM:SS"` string and formats it according to `use_12h`.
pub fn format_hhmm_display(raw: &str, use_12h: bool) -> String {
    match crate::validation::parse_time_minutes(raw) {
        Ok(mins) => format_minutes_display(mins, use_12h),
        Err(_) => trim_time_to_hhmm(raw),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: Uuid,
    pub subject_id: Uuid,
    #[serde(default)]
    pub user_id: Option<Uuid>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub due_at: Option<String>,
    #[serde(default)]
    pub status: TaskStatus,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskFile {
    pub id: Uuid,
    #[serde(default)]
    pub user_id: Option<Uuid>,
    pub subject_id: Uuid,
    #[serde(default)]
    pub task_id: Option<Uuid>,
    /// Omitted in public share RPC payloads so storage internals stay hidden.
    #[serde(default)]
    pub storage_path: Option<String>,
    pub file_name: String,
    #[serde(default = "default_mime")]
    pub mime_type: String,
    pub size_bytes: u64,
    #[serde(default)]
    pub created_at: Option<String>,
}

fn default_mime() -> String {
    "application/octet-stream".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareLink {
    pub id: Uuid,
    #[serde(default)]
    pub user_id: Option<Uuid>,
    pub token: String,
    pub label: String,
    pub is_active: bool,
    pub include_timetable: bool,
    pub include_tasks: bool,
    pub include_files: bool,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub revoked_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareLinkStatus {
    Active,
    Expired,
    Revoked,
}

impl ShareLinkStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Expired => "Expired",
            Self::Revoked => "Revoked",
        }
    }
}

impl ShareLink {
    pub fn status(&self, now_rfc3339_epoch_secs: i64) -> ShareLinkStatus {
        if !self.is_active || self.revoked_at.is_some() {
            return ShareLinkStatus::Revoked;
        }
        if let Some(exp) = self.expires_at.as_deref() {
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(exp) {
                if dt.timestamp() <= now_rfc3339_epoch_secs {
                    return ShareLinkStatus::Expired;
                }
            }
        }
        ShareLinkStatus::Active
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedStudySpace {
    pub owner_display_name: String,
    pub label: String,
    pub include_timetable: bool,
    pub include_tasks: bool,
    pub include_files: bool,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub subjects: Vec<Subject>,
    #[serde(default)]
    pub class_sessions: Vec<ClassSession>,
    #[serde(default)]
    pub tasks: Vec<TaskItem>,
    #[serde(default)]
    pub task_files: Vec<TaskFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewSessionInput {
    pub day_of_week: u8,
    pub start_time: String,
    pub end_time: String,
    pub classroom_number: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectDraft {
    pub subject_code: String,
    pub subject_name: String,
    pub section: String,
    pub term: String,
    pub color_hex: String,
    pub notes: String,
    pub sessions: Vec<NewSessionInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDraft {
    pub title: String,
    pub description: String,
    /// Optional HTML `datetime-local` or RFC3339 string.
    pub due_at: Option<String>,
    pub status: TaskStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareLinkDraft {
    pub label: String,
    pub include_timetable: bool,
    pub include_tasks: bool,
    pub include_files: bool,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedDownloadUrl {
    pub url: String,
    pub file_name: String,
    pub mime_type: String,
}

/// Formats bytes into human-readable units (e.g. `1.4 MB`).
pub fn format_file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_to_rgb_with_fallback() {
        assert_eq!(hex_to_rgb("#4F46E5"), (79, 70, 229));
        assert_eq!(hex_to_rgb("059669"), (5, 150, 105));
        assert_eq!(hex_to_rgb("#0284c7"), (2, 132, 199));
        assert_eq!(hex_to_rgb("invalid"), (79, 70, 229));
        assert_eq!(hex_to_rgb("#fff"), (79, 70, 229));
    }

    #[test]
    fn classifies_file_badges_by_ext_and_mime() {
        assert_eq!(file_badge_label("syllabus.PDF", "application/octet-stream"), "PDF");
        assert_eq!(file_badge_label("diagram.png", "image/png"), "IMG");
        assert_eq!(file_badge_label("report.docx", "application/octet-stream"), "DOC");
        assert_eq!(file_badge_label("deck.pptx", "application/octet-stream"), "PPT");
        assert_eq!(file_badge_label("grades.xlsx", "application/octet-stream"), "XLS");
        assert_eq!(file_badge_label("bundle.zip", "application/zip"), "ZIP");
        assert_eq!(file_badge_label("notes.md", "text/plain"), "TXT");
        assert_eq!(file_badge_label("README", "text/plain"), "TXT");
        assert_eq!(file_badge_label("attachment", "application/pdf"), "PDF");
        assert_eq!(file_badge_label("blob.bin", "application/octet-stream"), "FILE");
    }

    #[test]
    fn formats_12h_and_24h_times_and_week_order() {
        assert_eq!(format_minutes_display(0, true), "12:00 AM");
        assert_eq!(format_minutes_display(9 * 60 + 30, true), "9:30 AM");
        assert_eq!(format_minutes_display(12 * 60 + 15, true), "12:15 PM");
        assert_eq!(format_minutes_display(13 * 60 + 45, true), "1:45 PM");
        assert_eq!(format_minutes_display(24 * 60, true), "12:00 AM");
        assert_eq!(format_minutes_display(9 * 60 + 5, false), "09:05");
        assert_eq!(format_minutes_display(24 * 60, false), "24:00");
        assert_eq!(format_hhmm_display("14:30:00", true), "2:30 PM");
        assert_eq!(format_hhmm_display("14:30:00", false), "14:30");

        assert_eq!(DayOfWeek::all_starting(false)[0], DayOfWeek::Monday);
        assert_eq!(DayOfWeek::all_starting(true)[0], DayOfWeek::Sunday);
        assert_eq!(DayOfWeek::all_starting(true)[6], DayOfWeek::Saturday);
    }

    #[test]
    fn returns_friendly_greetings_by_hour() {
        assert_eq!(greeting_for_hour(6), "Good morning");
        assert_eq!(greeting_for_hour(14), "Good afternoon");
        assert_eq!(greeting_for_hour(19), "Good evening");
        assert_eq!(greeting_for_hour(23), "Good night");
        assert_eq!(greeting_for_hour(2), "Good night");
    }
}
