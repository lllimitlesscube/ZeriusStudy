use std::collections::HashSet;

use uuid::Uuid;

use crate::models::{ClassSession, DayOfWeek};
use crate::validation::parse_time_minutes;

/// A class session with computed vertical positioning and overlap lane metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionedSession {
    pub session: ClassSession,
    pub start_minutes: u16,
    pub end_minutes: u16,
    pub lane_index: usize,
    pub lane_count: usize,
    pub has_conflict: bool,
}

/// Computes the timetable hour range `(start_hour, end_hour)` spanning `0..=24`.
/// Defaults to `8..=18` and expands if any session starts earlier or ends later.
pub fn compute_hour_bounds(sessions: &[ClassSession]) -> (u16, u16) {
    let mut min_hour: u16 = 8;
    let mut max_hour: u16 = 18;

    for s in sessions {
        if let (Ok(start), Ok(end)) = (parse_time_minutes(&s.start_time), parse_time_minutes(&s.end_time)) {
            let sh = start / 60;
            let eh = (end + 59) / 60;
            if sh < min_hour {
                min_hour = sh;
            }
            if eh > max_hour {
                max_hour = eh;
            }
        }
    }

    (min_hour.min(23), max_hour.clamp(min_hour + 1, 24))
}

/// Returns the IDs of all sessions that overlap with at least one other session on the same day.
pub fn detect_overlapping_sessions(sessions: &[ClassSession]) -> HashSet<Uuid> {
    let mut conflicts = HashSet::new();
    let parsed: Vec<(&ClassSession, u16, u16)> = sessions
        .iter()
        .filter_map(|s| {
            let start = parse_time_minutes(&s.start_time).ok()?;
            let end = parse_time_minutes(&s.end_time).ok()?;
            if end > start {
                Some((s, start, end))
            } else {
                None
            }
        })
        .collect();

    for i in 0..parsed.len() {
        for j in (i + 1)..parsed.len() {
            let (a, a_start, a_end) = parsed[i];
            let (b, b_start, b_end) = parsed[j];
            if a.day_of_week == b.day_of_week && a_start < b_end && b_start < a_end {
                conflicts.insert(a.id);
                conflicts.insert(b.id);
            }
        }
    }
    conflicts
}

/// Checks whether a candidate `(day, start_time, end_time)` overlaps any existing session,
/// optionally ignoring sessions belonging to `ignore_subject_id` (useful during edits).
pub fn find_conflicts_for_slot(
    existing: &[ClassSession],
    day_of_week: u8,
    start_time: &str,
    end_time: &str,
    ignore_subject_id: Option<Uuid>,
) -> Vec<ClassSession> {
    let (Ok(start), Ok(end)) = (parse_time_minutes(start_time), parse_time_minutes(end_time)) else {
        return Vec::new();
    };
    if end <= start {
        return Vec::new();
    }

    existing
        .iter()
        .filter(|s| {
            if ignore_subject_id == Some(s.subject_id) {
                return false;
            }
            if s.day_of_week != day_of_week {
                return false;
            }
            let (Ok(os), Ok(oe)) = (parse_time_minutes(&s.start_time), parse_time_minutes(&s.end_time)) else {
                return false;
            };
            start < oe && os < end
        })
        .cloned()
        .collect()
}

/// Arranges a single day's sessions into side-by-side lanes within each overlap cluster.
pub fn layout_day_sessions(sessions: &[ClassSession], day: DayOfWeek) -> Vec<PositionedSession> {
    let mut day_items: Vec<(ClassSession, u16, u16)> = sessions
        .iter()
        .filter(|s| s.day_of_week == day.number())
        .filter_map(|s| {
            let start = parse_time_minutes(&s.start_time).ok()?;
            let end = parse_time_minutes(&s.end_time).ok()?;
            if end > start {
                Some((s.clone(), start, end))
            } else {
                None
            }
        })
        .collect();

    day_items.sort_by_key(|(_, start, end)| (*start, *end));
    if day_items.is_empty() {
        return Vec::new();
    }

    // Group contiguous overlapping items into clusters so non-overlapping classes stay full-width.
    let mut clusters: Vec<Vec<(ClassSession, u16, u16)>> = Vec::new();
    let mut cluster_max_end: u16 = 0;

    for item in day_items {
        let start = item.1;
        let end = item.2;
        if clusters.is_empty() || start >= cluster_max_end {
            clusters.push(vec![item]);
            cluster_max_end = end;
        } else {
            if let Some(last) = clusters.last_mut() {
                last.push(item);
            }
            if end > cluster_max_end {
                cluster_max_end = end;
            }
        }
    }

    let mut result = Vec::new();
    for cluster in clusters {
        let has_conflict = cluster.len() > 1;
        let mut lane_ends: Vec<u16> = Vec::new();
        let mut assigned: Vec<(ClassSession, u16, u16, usize)> = Vec::with_capacity(cluster.len());

        for (session, start, end) in cluster {
            let lane = lane_ends
                .iter()
                .position(|&lane_end| lane_end <= start)
                .unwrap_or_else(|| {
                    lane_ends.push(0);
                    lane_ends.len() - 1
                });
            lane_ends[lane] = end;
            assigned.push((session, start, end, lane));
        }

        let lane_count = lane_ends.len().max(1);
        for (session, start_minutes, end_minutes, lane_index) in assigned {
            result.push(PositionedSession {
                session,
                start_minutes,
                end_minutes,
                lane_index,
                lane_count,
                has_conflict,
            });
        }
    }

    result
}

/// Live status for the current day's schedule relative to `now_mins`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveClassStatus {
    InProgress {
        session: ClassSession,
        minutes_left: u16,
    },
    UpNext {
        session: ClassSession,
        minutes_until: u16,
    },
}

/// Finds the currently active class (earliest-ending if overlapping) or the next
/// upcoming class later today.
pub fn find_today_live_or_next(
    sessions: &[ClassSession],
    today: DayOfWeek,
    now_mins: u16,
) -> Option<LiveClassStatus> {
    let mut in_progress: Vec<(u16, ClassSession)> = Vec::new();
    let mut upcoming: Vec<(u16, ClassSession)> = Vec::new();

    for s in sessions {
        if s.day_of_week != today.number() {
            continue;
        }
        let (Ok(start), Ok(end)) = (parse_time_minutes(&s.start_time), parse_time_minutes(&s.end_time)) else {
            continue;
        };
        if end <= start {
            continue;
        }
        if start <= now_mins && now_mins < end {
            in_progress.push((end, s.clone()));
        } else if start > now_mins {
            upcoming.push((start, s.clone()));
        }
    }

    if !in_progress.is_empty() {
        in_progress.sort_by_key(|(end, _)| *end);
        let (end, session) = in_progress.remove(0);
        return Some(LiveClassStatus::InProgress {
            session,
            minutes_left: end.saturating_sub(now_mins),
        });
    }

    if !upcoming.is_empty() {
        upcoming.sort_by_key(|(start, _)| *start);
        let (start, session) = upcoming.remove(0);
        return Some(LiveClassStatus::UpNext {
            session,
            minutes_until: start.saturating_sub(now_mins),
        });
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_session(day: u8, start: &str, end: &str, room: &str) -> ClassSession {
        ClassSession {
            id: Uuid::new_v4(),
            subject_id: Uuid::new_v4(),
            user_id: None,
            day_of_week: day,
            start_time: start.into(),
            end_time: end.into(),
            classroom_number: room.into(),
            created_at: None,
        }
    }

    #[test]
    fn computes_dynamic_hour_bounds() {
        let empty = vec![];
        assert_eq!(compute_hour_bounds(&empty), (8, 18));

        let wide = vec![
            mk_session(1, "07:15", "09:00", "A1"),
            mk_session(2, "18:30", "20:15", "B2"),
        ];
        assert_eq!(compute_hour_bounds(&wide), (7, 21));
    }

    #[test]
    fn splits_overlapping_sessions_into_lanes() {
        let a = mk_session(1, "09:00", "10:30", "R1");
        let b = mk_session(1, "10:00", "11:30", "R2");
        let c = mk_session(1, "13:00", "14:00", "R3");

        let conflicts = detect_overlapping_sessions(&[a.clone(), b.clone(), c.clone()]);
        assert!(conflicts.contains(&a.id));
        assert!(conflicts.contains(&b.id));
        assert!(!conflicts.contains(&c.id));

        let laid_out = layout_day_sessions(&[a.clone(), b.clone(), c.clone()], DayOfWeek::Monday);
        assert_eq!(laid_out.len(), 3);
        assert_eq!(laid_out[0].lane_count, 2);
        assert_eq!(laid_out[0].lane_index, 0);
        assert_eq!(laid_out[1].lane_count, 2);
        assert_eq!(laid_out[1].lane_index, 1);
        assert_eq!(laid_out[2].lane_count, 1);
        assert_eq!(laid_out[2].lane_index, 0);
    }

    #[test]
    fn finds_live_or_next_class_today() {
        let morning = mk_session(1, "09:00", "10:30", "R1");
        let afternoon = mk_session(1, "13:00", "14:00", "R2");
        let other_day = mk_session(2, "08:00", "10:00", "R3");
        let all = vec![morning.clone(), afternoon.clone(), other_day];

        assert_eq!(
            find_today_live_or_next(&all, DayOfWeek::Monday, 9 * 60 + 45),
            Some(LiveClassStatus::InProgress {
                session: morning.clone(),
                minutes_left: 45,
            })
        );
        assert_eq!(
            find_today_live_or_next(&all, DayOfWeek::Monday, 12 * 60 + 20),
            Some(LiveClassStatus::UpNext {
                session: afternoon.clone(),
                minutes_until: 40,
            })
        );
        assert_eq!(
            find_today_live_or_next(&all, DayOfWeek::Monday, 15 * 60),
            None
        );
    }
}
