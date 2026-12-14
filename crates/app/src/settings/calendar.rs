use gpui_kit::component::v_flex;
use gpui_kit::*;

use std::collections::HashMap;

use app_base::format::{WeekdayWidth, clock_format, weekday_name};
use chrono::{NaiveTime, Weekday};
use gpui_kit::component::h_flex;
use gpui_kit::prelude::FluentBuilder as _;

use super::rows::{Choice, caption, control_row, select, select_with_width, toggle_row};
use crate::app_state::AppState;
use crate::call::calendar_prefs::{CalendarPrefs, DefaultView, TimeScale, WeekendWorkWeek};
use crate::i18n::tr;
use crate::theme;

pub fn render_view(app: &Entity<AppState>, cx: &App) -> Div {
    let prefs = app.read(cx).calendar_prefs.clone();
    v_flex()
        .w_full()
        .child(caption(tr("settings.calendar.section_view")))
        .children(view_rows(
            app,
            &prefs,
            app.read(cx).calendar_layout().first_day,
        ))
        .child(open_expanded_row(app, prefs.open_expanded))
}

/// Not in Teams, whose card always comes first: for people who always want the full details.
fn open_expanded_row(app: &Entity<AppState>, on: bool) -> impl IntoElement {
    let app = app.clone();
    toggle_row(
        "settings-calendar-open-expanded",
        tr("settings.calendar.open_expanded"),
        tr("settings.calendar.open_expanded_detail"),
        theme::text_muted(),
        on,
    )
    .on_click(move |_, _, cx| {
        app.update(cx, |state, cx| {
            state.update_calendar_behaviour(|prefs| prefs.open_expanded = !prefs.open_expanded, cx)
        })
    })
}

const CHIP_SIZE: f32 = 32.;
const TIME_SELECT_WIDTH: f32 = 104.;

/// Default view, work days and hours, time scale, weekend Work week.
fn view_rows(app: &Entity<AppState>, prefs: &CalendarPrefs, first_day: Weekday) -> Vec<Div> {
    vec![
        control_row(
            tr("settings.calendar.default_view"),
            tr("settings.calendar.default_view_detail"),
            select(
                "settings-calendar-default-view",
                default_view_label(prefs.default_view),
                false,
                DefaultView::ALL
                    .into_iter()
                    .map(|view| {
                        prefs_choice(
                            app,
                            default_view_label(view),
                            prefs.default_view == view,
                            move |prefs| prefs.default_view = view,
                        )
                    })
                    .collect(),
            ),
        ),
        control_row(
            tr("settings.calendar.work_days"),
            tr("settings.calendar.mailbox_detail"),
            work_day_chips(app, prefs, first_day),
        ),
        control_row(
            tr("settings.calendar.work_hours"),
            tr("settings.calendar.mailbox_detail"),
            h_flex()
                .gap(px(8.))
                .child(work_time_select(app, prefs, true))
                .child(work_time_select(app, prefs, false)),
        ),
        control_row(
            tr("settings.calendar.time_scale"),
            tr("settings.calendar.time_scale_detail"),
            select(
                "settings-calendar-time-scale",
                time_scale_label(prefs.time_scale),
                false,
                TimeScale::ALL
                    .into_iter()
                    .map(|scale| {
                        prefs_choice(
                            app,
                            time_scale_label(scale),
                            prefs.time_scale == scale,
                            move |prefs| prefs.time_scale = scale,
                        )
                    })
                    .collect(),
            ),
        ),
        control_row(
            tr("settings.calendar.weekend"),
            tr("settings.calendar.weekend_detail"),
            select(
                "settings-calendar-weekend",
                weekend_label(prefs.weekend_work_week),
                false,
                [WeekendWorkWeek::NextWeek, WeekendWorkWeek::ThisWeek]
                    .into_iter()
                    .map(|rule| {
                        prefs_choice(
                            app,
                            weekend_label(rule),
                            prefs.weekend_work_week == rule,
                            move |prefs| prefs.weekend_work_week = rule,
                        )
                    })
                    .collect(),
            ),
        ),
    ]
}

fn prefs_choice(
    app: &Entity<AppState>,
    label: String,
    checked: bool,
    change: impl Fn(&mut CalendarPrefs) + 'static,
) -> Choice {
    let app = app.clone();
    let change = std::rc::Rc::new(change);
    Choice::new(label, checked, move |cx| {
        let change = change.clone();
        app.update(cx, |state, cx| {
            state.update_calendar_prefs(|prefs| change(prefs), cx)
        });
    })
}

fn default_view_label(view: DefaultView) -> String {
    view.span()
        .map_or_else(|| tr("settings.calendar.last_used"), |span| span.label())
}

fn time_scale_label(scale: TimeScale) -> String {
    let mut args = HashMap::new();
    args.insert("count".to_owned(), scale.minutes().to_string());
    crate::i18n::tr_args("settings.calendar.minutes", &args)
}

fn weekend_label(rule: WeekendWorkWeek) -> String {
    match rule {
        WeekendWorkWeek::NextWeek => tr("settings.calendar.weekend_next"),
        WeekendWorkWeek::ThisWeek => tr("settings.calendar.weekend_this"),
    }
}

/// Seven day chips from the first day of week; the last work day cannot be turned off.
fn work_day_chips(app: &Entity<AppState>, prefs: &CalendarPrefs, first_day: Weekday) -> Div {
    let layout = prefs.layout(first_day);
    h_flex()
        .gap(px(4.))
        .children(layout.weekdays().into_iter().map(|day| {
            let on = prefs.work_hours.is_work_day(day);
            let last = on && prefs.work_hours.days.len() == 1;
            let app = app.clone();
            let hours = prefs.work_hours.clone();
            div()
                .id(SharedString::from(format!(
                    "settings-calendar-work-day-{day}"
                )))
                .size(px(CHIP_SIZE))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .map(|chip| {
                    if on {
                        chip.bg(theme::accent()).text_color(theme::on_accent())
                    } else {
                        chip.bg(theme::surface_raised())
                            .text_color(theme::text_soft())
                            .hover(|chip| chip.bg(theme::popup_hover()))
                    }
                })
                .when(!last, |chip| {
                    chip.cursor_pointer().on_click(move |_, _, cx| {
                        let mut hours = hours.clone();
                        if on {
                            hours.days.retain(|existing| *existing != day);
                        } else {
                            hours.days.push(day);
                            hours.days.sort_by_key(Weekday::num_days_from_monday);
                        }
                        app.update(cx, |state, cx| state.set_work_hours(hours, cx));
                    })
                })
                .child(weekday_name(day, WeekdayWidth::Short))
        }))
}

/// Start or end of work in 30-minute steps; end choices stay after the start.
fn work_time_select(
    app: &Entity<AppState>,
    prefs: &CalendarPrefs,
    start: bool,
) -> impl IntoElement {
    let hours = prefs.work_hours.clone();
    let current = if start { hours.start } else { hours.end };
    let choices = (0..48)
        .filter_map(|step| NaiveTime::from_hms_opt(step / 2, (step % 2) * 30, 0))
        .filter(|time| {
            if start {
                *time < hours.end
            } else {
                *time > hours.start
            }
        })
        .map(|time| {
            let app = app.clone();
            let mut wanted = hours.clone();
            if start {
                wanted.start = time;
            } else {
                wanted.end = time;
            }
            Choice::new(
                time.format(clock_format()).to_string(),
                time == current,
                move |cx| {
                    let wanted = wanted.clone();
                    app.update(cx, |state, cx| state.set_work_hours(wanted, cx));
                },
            )
        })
        .collect();
    select_with_width(
        if start {
            "settings-calendar-work-start"
        } else {
            "settings-calendar-work-end"
        },
        current.format(clock_format()).to_string(),
        TIME_SELECT_WIDTH,
        false,
        choices,
    )
}
