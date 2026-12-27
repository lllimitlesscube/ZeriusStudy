use std::collections::HashMap;

use dioxus::prelude::*;
use uuid::Uuid;

use zerius_core::{
    compute_hour_bounds, current_local_minutes, format_hhmm_display, format_minutes_display,
    hex_to_rgb, layout_day_sessions, ClassSession, DayOfWeek, Subject,
};

use crate::components::icons::{IconAlert, IconCalendar, IconClock, IconMapPin};
use crate::state::AppState;

const PX_PER_HOUR: f32 = 66.0;
const H_PX_PER_HOUR: f32 = 96.0;
const H_MIN_TRACK_PX: f32 = 700.0;
const H_LANE_HEIGHT: f32 = 68.0;
const H_LANE_GAP: f32 = 6.0;
const H_ROW_PAD_Y: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TimetableOrientation {
    /// Days stacked vertically on the left (`Mon`, `Tue`, `Wed`...) with hours across the top.
    #[default]
    Rows,
    /// Days across the top (`Mon Tue Wed`...) with hours down the left.
    Columns,
}

#[component]
pub fn TimetableView(
    subjects: Vec<Subject>,
    sessions: Vec<ClassSession>,
    show_weekends: bool,
    #[props(default = TimetableOrientation::Rows)] orientation: TimetableOrientation,
    #[props(default = true)] highlight_today: bool,
    on_select_subject: EventHandler<Uuid>,
) -> Element {
    let state = use_context::<AppState>();
    let prefs = state.prefs.read().clone();
    let use_12h = prefs.use_12h_time;
    let show_room = prefs.show_room;
    let show_section = prefs.show_section;
    let show_now_pref = prefs.show_now_line;
    let sunday_first = prefs.sunday_first;

    let today = DayOfWeek::today();
    let now_mins = current_local_minutes();

    let mut selected_day = use_signal(move || match orientation {
        TimetableOrientation::Rows => None,
        TimetableOrientation::Columns => {
            if show_weekends || DayOfWeek::WEEKDAYS.contains(&today) {
                Some(today)
            } else {
                Some(DayOfWeek::Monday)
            }
        }
    });

    let subject_map: HashMap<Uuid, Subject> =
        subjects.iter().cloned().map(|s| (s.id, s)).collect();

    let days: Vec<DayOfWeek> = if show_weekends {
        DayOfWeek::all_starting(sunday_first).to_vec()
    } else {
        DayOfWeek::WEEKDAYS.to_vec()
    };

    let current_sel = *selected_day.read();
    if let Some(sel) = current_sel {
        if !days.contains(&sel) {
            selected_day.set(Some(DayOfWeek::Monday));
        }
    }

    let (start_hour, end_hour) = compute_hour_bounds(&sessions);
    let total_hours = (end_hour - start_hour) as f32;
    let total_mins = total_hours * 60.0;
    let start_total_min = (start_hour * 60) as f32;
    let end_total_min = end_hour * 60;

    let show_now_line =
        highlight_today && show_now_pref && now_mins >= start_hour * 60 && now_mins <= end_total_min;
    let now_pct = ((now_mins as f32 - start_total_min) / total_mins) * 100.0;
    let now_top_px = ((now_mins as f32 - start_total_min) / 60.0) * PX_PER_HOUR;

    let min_track_px = (total_hours * H_PX_PER_HOUR).max(H_MIN_TRACK_PX);
    let body_height = total_hours * PX_PER_HOUR;
    let grid_cols_style = format!("grid-template-columns: repeat({}, minmax(0, 1fr));", days.len());

    let active_mobile_day = *selected_day.read();
    let mobile_days_to_show: Vec<DayOfWeek> = match active_mobile_day {
        None => days.clone(),
        Some(d) => vec![d],
    };

    rsx! {
        if orientation == TimetableOrientation::Rows {
            // Horizontal Day-Rows layout
            div { class: "desktop-timetable timetable-wrapper",
                div { class: "h-timetable",
                    div { class: "h-time-header",
                        div { class: "h-corner-cell", "Day" }
                        div { class: "h-time-axis", style: "min-width: {min_track_px:.0}px;",
                            for h in start_hour..=end_hour {
                                {
                                    let pct = ((h - start_hour) as f32 / total_hours) * 100.0;
                                    let label = format_minutes_display(h * 60, use_12h);
                                    let cls = if h == start_hour {
                                        "h-time-label first"
                                    } else if h == end_hour {
                                        "h-time-label last"
                                    } else {
                                        "h-time-label"
                                    };
                                    rsx! {
                                        div {
                                            key: "htick-{h}",
                                            class: "{cls}",
                                            style: "left: {pct:.4}%;",
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    for day in days.iter().copied() {
                        {
                            let day_items = layout_day_sessions(&sessions, day);
                            let day_num = day.number();
                            let is_today = highlight_today && day == today;
                            let lane_count = day_items
                                .iter()
                                .map(|i| i.lane_count)
                                .max()
                                .unwrap_or(1)
                                .max(1);
                            let row_h = H_ROW_PAD_Y * 2.0
                                + lane_count as f32 * H_LANE_HEIGHT
                                + (lane_count.saturating_sub(1)) as f32 * H_LANE_GAP;
                            let track_style = format!(
                                "min-width: {min_track_px:.0}px; height: {row_h:.1}px;"
                            );

                            rsx! {
                                div {
                                    key: "hrow-{day_num}",
                                    class: if is_today { "h-day-row today" } else { "h-day-row" },
                                    div {
                                        class: if is_today { "h-day-label today" } else { "h-day-label" },
                                        span { class: "h-day-name", "{day.short_label()}" }
                                        if is_today {
                                            span { class: "today-pill", "Today" }
                                        }
                                    }
                                    div { class: "h-day-track", style: "{track_style}",
                                        for h in start_hour..end_hour {
                                            {
                                                let pct = ((h - start_hour) as f32 / total_hours) * 100.0;
                                                let half_pct = ((h - start_hour) as f32 + 0.5) / total_hours * 100.0;
                                                rsx! {
                                                    div {
                                                        key: "vline-{h}",
                                                        class: "v-hour-line",
                                                        style: "left: {pct:.4}%;",
                                                    }
                                                    div {
                                                        class: "v-half-hour-line",
                                                        style: "left: {half_pct:.4}%;",
                                                    }
                                                }
                                            }
                                        }

                                        if is_today && show_now_line {
                                            div {
                                                class: "v-now-line",
                                                style: "left: {now_pct:.4}%;",
                                                div { class: "v-now-dot" }
                                            }
                                        }

                                        for item in day_items {
                                            {
                                                let subj = subject_map.get(&item.session.subject_id);
                                                let code = subj.map(|s| s.subject_code.as_str()).unwrap_or("CLASS");
                                                let name = subj.map(|s| s.subject_name.as_str()).unwrap_or("");
                                                let section = subj.map(|s| s.section.as_str()).unwrap_or("");
                                                let color = subj.map(|s| s.color_hex.as_str()).unwrap_or("#4F46E5");
                                                let (r, g, b) = hex_to_rgb(color);

                                                let left_pct = ((item.start_minutes as f32 - start_total_min) / total_mins) * 100.0;
                                                let width_pct = ((item.end_minutes - item.start_minutes) as f32 / total_mins) * 100.0;
                                                let top_px = H_ROW_PAD_Y + item.lane_index as f32 * (H_LANE_HEIGHT + H_LANE_GAP);
                                                let style = format!(
                                                    "left:calc({left_pct:.4}% + 2px);width:calc({width_pct:.4}% - 4px);top:{top_px:.1}px;height:{H_LANE_HEIGHT:.1}px;--accent:{color};--accent-rgb:{r}, {g}, {b};"
                                                );
                                                let block_class = if item.has_conflict {
                                                    "h-session-block conflict"
                                                } else {
                                                    "h-session-block"
                                                };
                                                let sid = item.session.subject_id;
                                                let start_lbl = format_hhmm_display(&item.session.start_time, use_12h);
                                                let end_lbl = format_hhmm_display(&item.session.end_time, use_12h);
                                                let time_range = format!("{start_lbl}–{end_lbl}");
                                                let room = item.session.classroom_number.clone();
                                                let meta_line = if show_room {
                                                    format!("{time_range} · Rm {room}")
                                                } else {
                                                    time_range.clone()
                                                };

                                                rsx! {
                                                    button {
                                                        key: "hs-{item.session.id}",
                                                        r#type: "button",
                                                        class: "{block_class}",
                                                        style: "{style}",
                                                        title: "{code} {name} ({time_range}) · Rm {room} · Sec {section}",
                                                        onclick: move |_| on_select_subject.call(sid),
                                                        div { class: "session-code",
                                                            "{code}"
                                                            if item.has_conflict {
                                                                span { style: "color:var(--danger);display:inline-flex;",
                                                                    IconAlert { size: 12 }
                                                                }
                                                            }
                                                            if show_section && !section.is_empty() {
                                                                span { class: "h-sec-pill", "Sec {section}" }
                                                            }
                                                        }
                                                        if !name.is_empty() {
                                                            div { class: "session-name", "{name}" }
                                                        }
                                                        div { class: "session-meta", "{meta_line}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            // Vertical Day-Columns view
            div { class: "desktop-timetable timetable-wrapper",
                div { class: "timetable-grid",
                    div { class: "time-axis",
                        div { class: "time-axis-header" }
                        div { class: "time-axis-body", style: "height: {body_height}px;",
                            for h in start_hour..=end_hour {
                                {
                                    let top = (h - start_hour) as f32 * PX_PER_HOUR;
                                    let label = format_minutes_display(h * 60, use_12h);
                                    rsx! {
                                        div {
                                            key: "{h}",
                                            class: "time-axis-label",
                                            style: "top: {top}px;",
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "days-columns", style: "{grid_cols_style}",
                        for day in days.iter().copied() {
                            {
                                let day_items = layout_day_sessions(&sessions, day);
                                let day_num = day.number();
                                let is_today = highlight_today && day == today;
                                rsx! {
                                    div {
                                        key: "{day_num}",
                                        class: if is_today { "day-col today" } else { "day-col" },
                                        div {
                                            class: if is_today { "day-col-header today" } else { "day-col-header" },
                                            "{day.short_label()}"
                                            if is_today {
                                                span { class: "today-pill", "Today" }
                                            }
                                        }
                                        div { class: "day-col-body", style: "height: {body_height}px;",
                                            for h in start_hour..end_hour {
                                                {
                                                    let top = (h - start_hour) as f32 * PX_PER_HOUR;
                                                    let half_top = top + PX_PER_HOUR / 2.0;
                                                    rsx! {
                                                        div {
                                                            key: "line-{h}",
                                                            class: "hour-line",
                                                            style: "top: {top}px;",
                                                        }
                                                        div {
                                                            class: "half-hour-line",
                                                            style: "top: {half_top}px;",
                                                        }
                                                    }
                                                }
                                            }

                                            if is_today && show_now_line {
                                                div {
                                                    class: "now-line",
                                                    style: "top: {now_top_px:.1}px;",
                                                    div { class: "now-dot" }
                                                }
                                            }

                                            for item in day_items {
                                                {
                                                    let subj = subject_map.get(&item.session.subject_id);
                                                    let code = subj.map(|s| s.subject_code.as_str()).unwrap_or("CLASS");
                                                    let name = subj.map(|s| s.subject_name.as_str()).unwrap_or("");
                                                    let section = subj.map(|s| s.section.as_str()).unwrap_or("");
                                                    let color = subj.map(|s| s.color_hex.as_str()).unwrap_or("#4F46E5");
                                                    let (r, g, b) = hex_to_rgb(color);

                                                    let top_px = ((item.start_minutes as f32 - start_total_min) / 60.0) * PX_PER_HOUR + 1.0;
                                                    let raw_h = ((item.end_minutes - item.start_minutes) as f32 / 60.0) * PX_PER_HOUR - 2.0;
                                                    let height_px = raw_h.max(32.0);

                                                    let lane_w = 100.0 / item.lane_count as f32;
                                                    let left_pct = lane_w * item.lane_index as f32;
                                                    let style = format!(
                                                        "top:{top_px:.1}px;height:{height_px:.1}px;left:calc({left_pct:.2}% + 3px);width:calc({lane_w:.2}% - 6px);--accent:{color};--accent-rgb:{r}, {g}, {b};"
                                                    );
                                                    let block_class = if item.has_conflict {
                                                        "session-block conflict"
                                                    } else {
                                                        "session-block"
                                                    };
                                                    let sid = item.session.subject_id;
                                                    let start_lbl = format_hhmm_display(&item.session.start_time, use_12h);
                                                    let end_lbl = format_hhmm_display(&item.session.end_time, use_12h);
                                                    let time_range = format!("{start_lbl}–{end_lbl}");
                                                    let room = item.session.classroom_number.clone();
                                                    let sub_meta = match (show_room, show_section) {
                                                        (true, true) => format!("Rm {room} · Sec {section}"),
                                                        (true, false) => format!("Rm {room}"),
                                                        (false, true) => format!("Sec {section}"),
                                                        (false, false) => String::new(),
                                                    };

                                                    rsx! {
                                                        button {
                                                            key: "{item.session.id}",
                                                            r#type: "button",
                                                            class: "{block_class}",
                                                            style: "{style}",
                                                            onclick: move |_| on_select_subject.call(sid),
                                                            div { class: "session-code",
                                                                "{code}"
                                                                if item.has_conflict {
                                                                    span { style: "color:var(--danger);display:inline-flex;",
                                                                        IconAlert { size: 12 }
                                                                    }
                                                                }
                                                            }
                                                            if !name.is_empty() && height_px >= 60.0 {
                                                                div { class: "session-name", "{name}" }
                                                            }
                                                            div { class: "session-meta", "{time_range}" }
                                                            if !sub_meta.is_empty() && height_px >= 48.0 {
                                                                div { class: "session-meta", "{sub_meta}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Mobile day tabs ("All" stacks Mon/Tue/Wed vertically) + agenda cards
        div { class: "mobile-timetable",
            div { class: "day-strip",
                button {
                    r#type: "button",
                    class: if active_mobile_day.is_none() { "day-pill active" } else { "day-pill" },
                    onclick: move |_| selected_day.set(None),
                    "All"
                }
                for day in days.iter().copied() {
                    {
                        let is_active = active_mobile_day == Some(day);
                        let is_today = highlight_today && day == today;
                        let day_num = day.number();
                        let cls = match (is_active, is_today) {
                            (true, _) => "day-pill active",
                            (false, true) => "day-pill today",
                            _ => "day-pill",
                        };
                        rsx! {
                            button {
                                key: "tab-{day_num}",
                                r#type: "button",
                                class: "{cls}",
                                onclick: move |_| selected_day.set(Some(day)),
                                "{day.short_label()}"
                            }
                        }
                    }
                }
            }

            if active_mobile_day.is_none() {
                for day in mobile_days_to_show {
                    {
                        let day_items = layout_day_sessions(&sessions, day);
                        let is_today = highlight_today && day == today;
                        let day_num = day.number();
                        rsx! {
                            div { key: "mgrp-{day_num}", class: "mobile-day-group",
                                div {
                                    class: if is_today { "mobile-day-heading today" } else { "mobile-day-heading" },
                                    span { "{day.short_label()}" }
                                    span { class: "muted", style: "font-weight:500;", "{day.full_label()}" }
                                    if is_today {
                                        span { class: "today-pill", "Today" }
                                    }
                                }
                                if day_items.is_empty() {
                                    div { class: "mobile-day-empty", "No classes scheduled" }
                                } else {
                                    for item in day_items {
                                        {
                                            let subj = subject_map.get(&item.session.subject_id);
                                            let code = subj.map(|s| s.subject_code.as_str()).unwrap_or("CLASS");
                                            let name = subj.map(|s| s.subject_name.as_str()).unwrap_or("");
                                            let section = subj.map(|s| s.section.as_str()).unwrap_or("");
                                            let color = subj.map(|s| s.color_hex.as_str()).unwrap_or("#4F46E5");
                                            let (r, g, b) = hex_to_rgb(color);
                                            let sid = item.session.subject_id;
                                            let start = format_hhmm_display(&item.session.start_time, use_12h);
                                            let end = format_hhmm_display(&item.session.end_time, use_12h);
                                            let room = item.session.classroom_number.clone();

                                            rsx! {
                                                button {
                                                    key: "mall-{item.session.id}",
                                                    r#type: "button",
                                                    class: "agenda-card",
                                                    style: "--accent:{color};--accent-rgb:{r}, {g}, {b};",
                                                    onclick: move |_| on_select_subject.call(sid),
                                                    div { style: "min-width:0;display:flex;flex-direction:column;gap:3px;",
                                                        div { class: "row-gap",
                                                            strong { style: "font-size:14.5px;", "{code}" }
                                                            if show_section {
                                                                span { class: "badge", "Sec {section}" }
                                                            }
                                                            if item.has_conflict {
                                                                span { class: "badge badge-danger",
                                                                    IconAlert { size: 11 }
                                                                    "Overlap"
                                                                }
                                                            }
                                                        }
                                                        if !name.is_empty() {
                                                            div { style: "color:var(--text-secondary);font-size:13px;", "{name}" }
                                                        }
                                                        if show_room {
                                                            div { class: "muted", style: "display:inline-flex;align-items:center;gap:4px;",
                                                                IconMapPin { size: 12 }
                                                                "Room {room}"
                                                            }
                                                        }
                                                    }
                                                    div { class: "agenda-time",
                                                        IconClock { size: 13 }
                                                        "{start}–{end}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else if let Some(single_day) = active_mobile_day {
                {
                    let day_items = layout_day_sessions(&sessions, single_day);
                    if day_items.is_empty() {
                        rsx! {
                            div { class: "empty-state", style: "padding: 32px 16px;",
                                div { class: "empty-icon", IconCalendar { size: 22 } }
                                p { class: "empty-title", "No classes on {single_day.full_label()}" }
                                p { class: "empty-desc", style: "margin-bottom:0;",
                                    "Enjoy your open study block or pick another day."
                                }
                            }
                        }
                    } else {
                        rsx! {
                            for item in day_items {
                                {
                                    let subj = subject_map.get(&item.session.subject_id);
                                    let code = subj.map(|s| s.subject_code.as_str()).unwrap_or("CLASS");
                                    let name = subj.map(|s| s.subject_name.as_str()).unwrap_or("");
                                    let section = subj.map(|s| s.section.as_str()).unwrap_or("");
                                    let color = subj.map(|s| s.color_hex.as_str()).unwrap_or("#4F46E5");
                                    let (r, g, b) = hex_to_rgb(color);
                                    let sid = item.session.subject_id;
                                    let start = format_hhmm_display(&item.session.start_time, use_12h);
                                    let end = format_hhmm_display(&item.session.end_time, use_12h);
                                    let room = item.session.classroom_number.clone();

                                    rsx! {
                                        button {
                                            key: "mob-{item.session.id}",
                                            r#type: "button",
                                            class: "agenda-card",
                                            style: "--accent:{color};--accent-rgb:{r}, {g}, {b};",
                                            onclick: move |_| on_select_subject.call(sid),
                                            div { style: "min-width:0;display:flex;flex-direction:column;gap:3px;",
                                                div { class: "row-gap",
                                                    strong { style: "font-size:14.5px;", "{code}" }
                                                    if show_section {
                                                        span { class: "badge", "Sec {section}" }
                                                    }
                                                    if item.has_conflict {
                                                        span { class: "badge badge-danger",
                                                            IconAlert { size: 11 }
                                                            "Overlap"
                                                        }
                                                    }
                                                }
                                                if !name.is_empty() {
                                                    div { style: "color:var(--text-secondary);font-size:13px;", "{name}" }
                                                }
                                                if show_room {
                                                    div { class: "muted", style: "display:inline-flex;align-items:center;gap:4px;",
                                                        IconMapPin { size: 12 }
                                                        "Room {room}"
                                                    }
                                                }
                                            }
                                            div { class: "agenda-time",
                                                IconClock { size: 13 }
                                                "{start}–{end}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
