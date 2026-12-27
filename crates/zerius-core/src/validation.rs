use thiserror::Error;
use uuid::Uuid;

use crate::models::{DayOfWeek, NewSessionInput, ShareLinkDraft, SubjectDraft, TaskDraft, MAX_FILE_SIZE_BYTES};

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ValidationError {
    #[error("{0}")]
    Invalid(String),
}

pub type ValidationResult<T> = Result<T, ValidationError>;

/// Parses `"HH:MM"` or `"HH:MM:SS"` into minutes since midnight (`0..=1439`).
pub fn parse_time_minutes(raw: &str) -> ValidationResult<u16> {
    let trimmed = raw.trim();
    let mut parts = trimmed.split(':');
    let h_str = parts
        .next()
        .ok_or_else(|| ValidationError::Invalid("Time is required.".into()))?;
    let m_str = parts
        .next()
        .ok_or_else(|| ValidationError::Invalid("Use HH:MM time format.".into()))?;
    let s_str = parts.next();
    if parts.next().is_some() {
        return Err(ValidationError::Invalid("Invalid time format.".into()));
    }

    let hour: u16 = h_str
        .parse()
        .map_err(|_| ValidationError::Invalid("Invalid hour value.".into()))?;
    let minute: u16 = m_str
        .parse()
        .map_err(|_| ValidationError::Invalid("Invalid minute value.".into()))?;
    if let Some(sec_raw) = s_str {
        let sec: u16 = sec_raw
            .parse()
            .map_err(|_| ValidationError::Invalid("Invalid seconds value.".into()))?;
        if sec > 59 {
            return Err(ValidationError::Invalid("Seconds must be 00–59.".into()));
        }
    }

    if hour > 23 || minute > 59 {
        return Err(ValidationError::Invalid(
            "Time must be between 00:00 and 23:59.".into(),
        ));
    }
    Ok(hour * 60 + minute)
}

pub fn format_minutes_hhmm(minutes: u16) -> String {
    let clamped = minutes.min(24 * 60);
    format!("{:02}:{:02}", clamped / 60, clamped % 60)
}

pub fn normalize_time_for_pg(raw: &str) -> ValidationResult<String> {
    let mins = parse_time_minutes(raw)?;
    Ok(format!("{:02}:{:02}:00", mins / 60, mins % 60))
}

pub fn validate_email(email: &str) -> ValidationResult<String> {
    let trimmed = email.trim().to_lowercase();
    if trimmed.is_empty() || !trimmed.contains('@') || trimmed.starts_with('@') || trimmed.ends_with('@') {
        return Err(ValidationError::Invalid("Enter a valid email address.".into()));
    }
    let domain = trimmed.split('@').nth(1).unwrap_or("");
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return Err(ValidationError::Invalid("Enter a valid email address.".into()));
    }
    Ok(trimmed)
}

pub fn validate_password(password: &str) -> ValidationResult<()> {
    if password.len() < 8 {
        return Err(ValidationError::Invalid(
            "Password must be at least 8 characters.".into(),
        ));
    }
    Ok(())
}

pub fn validate_color_hex(color: &str) -> ValidationResult<String> {
    let trimmed = color.trim();
    let ok = trimmed.len() == 7
        && trimmed.starts_with('#')
        && trimmed[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if !ok {
        return Err(ValidationError::Invalid(
            "Color must be a 6-digit hex value like #4F46E5.".into(),
        ));
    }
    Ok(trimmed.to_uppercase())
}

pub fn validate_session_input(input: &NewSessionInput) -> ValidationResult<(u8, String, String, String)> {
    let day = DayOfWeek::from_number(input.day_of_week)
        .ok_or_else(|| ValidationError::Invalid("Choose a valid day (Mon–Sun).".into()))?;
    let start_min = parse_time_minutes(&input.start_time)?;
    let end_min = parse_time_minutes(&input.end_time)?;
    if end_min <= start_min {
        return Err(ValidationError::Invalid(format!(
            "End time must be after start time on {}.",
            day.full_label()
        )));
    }
    let room = input.classroom_number.trim();
    if room.is_empty() {
        return Err(ValidationError::Invalid(format!(
            "Classroom number is required for {}.",
            day.full_label()
        )));
    }
    if room.chars().count() > 40 {
        return Err(ValidationError::Invalid(
            "Classroom number must be 40 characters or fewer.".into(),
        ));
    }
    Ok((
        day.number(),
        normalize_time_for_pg(&input.start_time)?,
        normalize_time_for_pg(&input.end_time)?,
        room.to_string(),
    ))
}

pub fn validate_subject_draft(draft: &SubjectDraft) -> ValidationResult<()> {
    let code = draft.subject_code.trim();
    if code.is_empty() {
        return Err(ValidationError::Invalid("Subject ID is required (e.g. CS101).".into()));
    }
    if code.chars().count() > 32 {
        return Err(ValidationError::Invalid(
            "Subject ID must be 32 characters or fewer.".into(),
        ));
    }
    if draft.subject_name.trim().chars().count() > 120 {
        return Err(ValidationError::Invalid(
            "Subject name must be 120 characters or fewer.".into(),
        ));
    }
    let section = draft.section.trim();
    if section.is_empty() {
        return Err(ValidationError::Invalid("Class section is required.".into()));
    }
    if section.chars().count() > 24 {
        return Err(ValidationError::Invalid(
            "Section must be 24 characters or fewer.".into(),
        ));
    }
    if draft.term.trim().chars().count() > 32 {
        return Err(ValidationError::Invalid(
            "Term must be 32 characters or fewer.".into(),
        ));
    }
    if draft.notes.chars().count() > 4000 {
        return Err(ValidationError::Invalid(
            "Notes must be 4,000 characters or fewer.".into(),
        ));
    }
    validate_color_hex(&draft.color_hex)?;
    if draft.sessions.is_empty() {
        return Err(ValidationError::Invalid(
            "Add at least one class time slot.".into(),
        ));
    }
    for s in &draft.sessions {
        validate_session_input(s)?;
    }
    Ok(())
}

pub fn validate_task_draft(draft: &TaskDraft) -> ValidationResult<()> {
    let title = draft.title.trim();
    if title.is_empty() {
        return Err(ValidationError::Invalid("Task / homework title is required.".into()));
    }
    if title.chars().count() > 200 {
        return Err(ValidationError::Invalid(
            "Title must be 200 characters or fewer.".into(),
        ));
    }
    if draft.description.chars().count() > 5000 {
        return Err(ValidationError::Invalid(
            "Description must be 5,000 characters or fewer.".into(),
        ));
    }
    Ok(())
}

pub fn validate_share_link_draft(draft: &ShareLinkDraft) -> ValidationResult<()> {
    let label = draft.label.trim();
    if label.is_empty() {
        return Err(ValidationError::Invalid("Link label is required.".into()));
    }
    if label.chars().count() > 100 {
        return Err(ValidationError::Invalid(
            "Label must be 100 characters or fewer.".into(),
        ));
    }
    if !draft.include_timetable && !draft.include_tasks && !draft.include_files {
        return Err(ValidationError::Invalid(
            "Select at least one item to share (timetable, tasks, or files).".into(),
        ));
    }
    Ok(())
}

pub fn validate_upload_file(file_name: &str, size_bytes: u64) -> ValidationResult<String> {
    if size_bytes == 0 {
        return Err(ValidationError::Invalid("File is empty.".into()));
    }
    if size_bytes > MAX_FILE_SIZE_BYTES {
        return Err(ValidationError::Invalid(
            "File exceeds the 25 MB upload limit.".into(),
        ));
    }
    let clean = sanitize_file_name(file_name);
    if clean.is_empty() {
        return Err(ValidationError::Invalid("Invalid file name.".into()));
    }
    Ok(clean)
}

/// Removes path components, traversal dots, and unsafe characters for storage paths,
/// preserving valid file extensions even when the base name uses non-ASCII scripts.
pub fn sanitize_file_name(raw: &str) -> String {
    let base = raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(raw)
        .replace("..", "_");

    let (stem_raw, ext_raw) = match base.rfind('.') {
        Some(idx) if idx > 0 && base.len() - idx <= 12 => (&base[..idx], &base[idx + 1..]),
        _ => (base.as_str(), ""),
    };

    let clean_stem = sanitize_token_part(stem_raw);
    let clean_ext: String = ext_raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();

    let stem = if clean_stem.is_empty() {
        "file".to_string()
    } else {
        clean_stem
    };

    if clean_ext.is_empty() {
        stem.chars().take(120).collect()
    } else {
        let keep = 119usize.saturating_sub(clean_ext.len()).max(1);
        let short_stem: String = stem.chars().take(keep).collect();
        format!("{short_stem}.{clean_ext}")
    }
}

fn sanitize_token_part(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_underscore = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' {
            out.push(ch);
            last_underscore = false;
        } else if (ch.is_whitespace() || ch == '_' || ch == '.' || !ch.is_ascii())
            && !last_underscore
            && !out.is_empty()
        {
            out.push('_');
            last_underscore = true;
        }
    }
    out.trim_matches(['_', '.', '-']).to_string()
}

pub fn build_storage_path(user_id: Uuid, subject_id: Uuid, file_id: Uuid, file_name: &str) -> String {
    let safe = sanitize_file_name(file_name);
    format!("{user_id}/{subject_id}/{file_id}_{safe}")
}

/// Guesses a safe MIME type for common study files.
pub fn guess_mime_type(file_name: &str) -> &'static str {
    let ext = file_name
        .rsplit('.')
        .next()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "txt" => "text/plain",
        "md" => "text/markdown",
        "csv" => "text/csv",
        "json" => "application/json",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

/// Converts an HTML `<input type="datetime-local">` value (`YYYY-MM-DDTHH:MM`) into RFC3339 UTC.
pub fn datetime_local_to_rfc3339(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.to_rfc3339());
    }
    let with_sec = if trimmed.len() == 16 {
        format!("{trimmed}:00")
    } else {
        trimmed.to_string()
    };
    let naive = chrono::NaiveDateTime::parse_from_str(&with_sec, "%Y-%m-%dT%H:%M:%S").ok()?;
    let local_res = chrono::Local.from_local_datetime(&naive);
    use chrono::TimeZone;
    match local_res {
        chrono::LocalResult::Single(dt) => Some(dt.to_utc().to_rfc3339()),
        chrono::LocalResult::Ambiguous(dt, _) => Some(dt.to_utc().to_rfc3339()),
        chrono::LocalResult::None => Some(chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(naive, chrono::Utc).to_rfc3339()),
    }
}

/// Formats an RFC3339 timestamp for `<input type="datetime-local">` in local time.
pub fn rfc3339_to_datetime_local(raw: &str) -> String {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(raw) {
        let local = dt.with_timezone(&chrono::Local);
        return local.format("%Y-%m-%dT%H:%M").to_string();
    }
    String::new()
}

/// Formats an RFC3339 timestamp for concise display (`Dec 28, 2026 · 23:59`).
pub fn format_due_display(raw: &str) -> String {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(raw) {
        let local = dt.with_timezone(&chrono::Local);
        return local.format("%b %d, %Y · %H:%M").to_string();
    }
    raw.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{NewSessionInput, ShareLinkDraft, SubjectDraft, TaskDraft, TaskStatus};

    #[test]
    fn parses_and_normalizes_times() {
        assert_eq!(parse_time_minutes("08:30").unwrap(), 510);
        assert_eq!(parse_time_minutes("09:05:00").unwrap(), 545);
        assert_eq!(normalize_time_for_pg("9:5").unwrap(), "09:05:00");
        assert!(parse_time_minutes("24:00").is_err());
        assert!(parse_time_minutes("12:60").is_err());
    }

    #[test]
    fn validates_subject_and_sessions() {
        let valid = SubjectDraft {
            subject_code: "CS101".into(),
            subject_name: "Algorithms".into(),
            section: "1".into(),
            term: "2026/2".into(),
            color_hex: "#4F46E5".into(),
            notes: "".into(),
            sessions: vec![NewSessionInput {
                day_of_week: 1,
                start_time: "09:00".into(),
                end_time: "10:30".into(),
                classroom_number: "EN301".into(),
            }],
        };
        assert!(validate_subject_draft(&valid).is_ok());

        let mut bad_time = valid.clone();
        bad_time.sessions[0].end_time = "08:00".into();
        assert!(validate_subject_draft(&bad_time).is_err());

        let mut no_slots = valid;
        no_slots.sessions.clear();
        assert!(validate_subject_draft(&no_slots).is_err());
    }

    #[test]
    fn sanitizes_file_names_and_enforces_limit() {
        assert_eq!(sanitize_file_name("../../evil/hw 1 (final).pdf"), "hw_1_final.pdf");
        assert_eq!(sanitize_file_name("สไลด์.pptx"), "file.pptx");
        assert!(validate_upload_file("ok.pdf", MAX_FILE_SIZE_BYTES).is_ok());
        assert!(validate_upload_file("big.pdf", MAX_FILE_SIZE_BYTES + 1).is_err());
        assert!(validate_upload_file("empty.pdf", 0).is_err());
    }

    #[test]
    fn validates_task_and_share_link_drafts() {
        let task = TaskDraft {
            title: "Lab 1".into(),
            description: "Submit PDF".into(),
            due_at: None,
            status: TaskStatus::Todo,
        };
        assert!(validate_task_draft(&task).is_ok());

        let empty_share = ShareLinkDraft {
            label: "Study group".into(),
            include_timetable: false,
            include_tasks: false,
            include_files: false,
            expires_at: None,
        };
        assert!(validate_share_link_draft(&empty_share).is_err());
    }
}
