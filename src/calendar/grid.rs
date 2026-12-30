use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use jiff::ToSpan;
use jiff::civil::Date;

use super::store::{Event, midnight};
use super::{Calendar, View, button, control, week_start};
use crate::theme::*;

const HOUR_HEIGHT: f32 = 52.;
const GUTTER: f32 = 52.;
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

pub(super) fn time_y(minute: i64) -> Pixels {
    px(minute as f32 * HOUR_HEIGHT / 60.)
}

fn column() -> Div {
    div()
        .flex_1()
        .min_w_0()
        .border_l_1()
        .border_color(rgb(BORDER))
}

fn day_number(today: bool) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(23.))
        .when(today, |b| {
            b.rounded_full()
                .bg(rgb(ACCENT))
                .text_color(rgb(CANVAS))
                .font_weight(FontWeight::SEMIBOLD)
        })
}

impl Calendar {
    fn events_on(&self, date: Date) -> Vec<&Event> {
        let mut events: Vec<_> = self
            .events
            .iter()
            .filter(|event| event.occurs_on(date))
            .collect();
        events.sort_unstable_by_key(|event| (!event.all_day, event.start, event.id));
        events
    }

    fn event_button(&self, event: &Event, label: String, cx: &Context<Self>) -> Stateful<Div> {
        let id = event.id;
        let details = if event.all_day {
            format!("{}, all day", event.title)
        } else {
            format!(
                "{}, {} to {}",
                event.title,
                event.start.strftime("%H:%M"),
                event.end.strftime("%H:%M")
            )
        };
        control(("event", id), details)
            .w_full()
            .h(px(21.))
            .px(px(5.))
            .bg(rgb(SELECTED))
            .text_color(rgb(TEXT))
            .border_l_2()
            .border_color(rgb(ACCENT))
            .text_size(px(11.))
            .overflow_hidden()
            .hover(|b| b.bg(rgb(0x234663)))
            .child(div().truncate().child(label))
            .on_click(cx.listener(move |cal, _, window, cx| {
                cx.stop_propagation();
                if let Some(event) = cal.events.iter().find(|event| event.id == id) {
                    cal.open_editor(event.clone(), Some(id), window, cx);
                }
            }))
    }

    pub(super) fn mini_month(&self, today: Date, cx: &Context<Self>) -> Div {
        let first = week_start(self.date.first_of_month());
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(188.))
            .p(px(9.))
            .gap(px(8.))
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.date.strftime("%b %Y").to_string()),
                    )
                    .children([false, true].map(|forward| {
                        let (id, label, text) = if forward {
                            ("mini-next", "Next month", "Next")
                        } else {
                            ("mini-prev", "Previous month", "Prev")
                        };
                        button(id, label)
                            .px(px(5.))
                            .text_size(px(11.))
                            .child(text)
                            .on_click(cx.listener(move |cal, _, _, cx| {
                                cal.move_date(forward, true);
                                cx.notify();
                            }))
                    })),
            )
            .child(div().flex().children(WEEKDAYS.map(|day| {
                div()
                    .flex_1()
                    .text_center()
                    .text_size(px(10.))
                    .text_color(rgb(MUTED))
                    .child(day)
            })))
            .children((0..6).map(|row| {
                div().flex().children((0..7).map(move |col| {
                    let date = first + (row * 7 + col).days();
                    button(
                        ("mini-day", (row * 7 + col) as usize),
                        date.strftime("%A, %-d %B %Y").to_string(),
                    )
                    .flex_1()
                    .min_w_0()
                    .px_0()
                    .h(px(23.))
                    .justify_center()
                    .text_size(px(11.))
                    .when(date.month() != self.date.month(), |b| {
                        b.text_color(rgb(MUTED))
                    })
                    .when(date == self.date, |b| b.bg(rgb(SELECTED)))
                    .child(day_number(date == today).child(date.day().to_string()))
                    .on_click(cx.listener(move |cal, _, _, cx| {
                        cal.select(date);
                        cx.notify();
                    }))
                }))
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .mt(px(6.))
                    .text_size(px(12.))
                    .text_color(rgb(MUTED))
                    .child(div().size(px(8.)).bg(rgb(ACCENT)))
                    .child("Local calendar"),
            )
    }

    pub(super) fn month_grid(&self, today: Date, compact: bool, cx: &Context<Self>) -> Div {
        let start = self.date.first_of_month();
        let first = week_start(start);
        let leading_days = start.weekday().to_monday_zero_offset();
        let weeks = (leading_days + start.days_in_month() + 6) / 7;
        let visible_events = if compact { 1 } else { 2 };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .h(px(28.))
                    .children(WEEKDAYS.map(|day| {
                        column()
                            .px(px(8.))
                            .text_size(px(11.))
                            .text_color(rgb(MUTED))
                            .child(day)
                    })),
            )
            .child(
                div()
                    .id("month-scroll")
                    .track_scroll(&self.month_scroll)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children((0..weeks).map(|row| {
                        div()
                            .flex()
                            .flex_1()
                            .min_h(px(if compact { 70. } else { 94. }))
                            .border_t_1()
                            .border_color(rgb(BORDER))
                            .children((0..7).map(move |col| {
                                let offset = row * 7 + col;
                                let date = first + offset.days();
                                let events = self.events_on(date);
                                let extra = events.len().saturating_sub(visible_events);
                                column()
                                    .id(("month-cell", offset as usize))
                                    .p(px(3.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .when(date.month() != self.date.month(), |cell| {
                                        cell.bg(rgb(SIDEBAR)).text_color(rgb(MUTED))
                                    })
                                    .when(self.can_edit(), |cell| {
                                        cell.on_click(cx.listener(move |cal, _, window, cx| {
                                            cal.new_event(date, 9 * 60, false, window, cx);
                                        }))
                                    })
                                    .child(
                                        button(
                                            "open-day",
                                            date.strftime("%A, %-d %B %Y").to_string(),
                                        )
                                        .h(px(23.))
                                        .w(px(25.))
                                        .px_0()
                                        .justify_center()
                                        .child(
                                            day_number(date == today).child(date.day().to_string()),
                                        )
                                        .on_click(
                                            cx.listener(move |cal, _, _, cx| {
                                                cx.stop_propagation();
                                                cal.date = date;
                                                cal.view = View::Day;
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .children(events.into_iter().take(visible_events).map(
                                        |event| self.event_button(event, event.title.clone(), cx),
                                    ))
                                    .when(extra > 0, |cell| {
                                        cell.child(
                                            button("more-events", "See all events for this day")
                                                .h(px(15.))
                                                .px(px(3.))
                                                .text_size(px(10.))
                                                .child(format!("+{extra} more"))
                                                .on_click(cx.listener(move |cal, _, _, cx| {
                                                    cx.stop_propagation();
                                                    cal.date = date;
                                                    cal.view = View::Day;
                                                    cx.notify();
                                                })),
                                        )
                                    })
                            }))
                    })),
            )
    }

    pub(super) fn time_grid(&self, today: Date, now: i64, cx: &Context<Self>) -> Div {
        let start = if self.view == View::Day {
            self.date
        } else {
            week_start(self.date)
        };
        let dates: Vec<_> = (0..self.view.days())
            .map(|offset| start + offset.days())
            .collect();
        let events: Vec<_> = dates.iter().map(|date| self.events_on(*date)).collect();
        let all_day_height = events
            .iter()
            .map(|events| events.iter().filter(|event| event.all_day).count())
            .max()
            .unwrap_or(0)
            .clamp(1, 4) as f32
            * 23.
            + 6.;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .h(px(50.))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(div().w(px(GUTTER)).flex_none())
                    .children(dates.iter().enumerate().map(|(index, &date)| {
                        column().child(
                            button(
                                ("column-date", index),
                                date.strftime("%A, %-d %B %Y").to_string(),
                            )
                            .h_full()
                            .gap(px(4.))
                            .px(px(4.))
                            .child(day_number(date == today).child(date.day().to_string()))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(MUTED))
                                    .child(date.strftime("%a").to_string()),
                            )
                            .on_click(cx.listener(
                                move |cal, _, _, cx| {
                                    cal.date = date;
                                    cal.view = View::Day;
                                    cx.notify();
                                },
                            )),
                        )
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .h(px(all_day_height))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .flex_none()
                            .w(px(GUTTER))
                            .pt(px(6.))
                            .pr(px(6.))
                            .text_right()
                            .text_size(px(10.))
                            .text_color(rgb(MUTED))
                            .child("All day"),
                    )
                    .children(dates.iter().zip(&events).enumerate().map(
                        |(index, (&date, events))| {
                            column()
                                .id(("all-day", index))
                                .overflow_y_scroll()
                                .p(px(2.))
                                .when(self.can_edit(), |cell| {
                                    cell.hover(|b| b.bg(rgb(RAISED))).on_click(cx.listener(
                                        move |cal, _, window, cx| {
                                            cal.new_event(date, 0, true, window, cx)
                                        },
                                    ))
                                })
                                .children(events.iter().filter(|event| event.all_day).map(
                                    |event| {
                                        div().mb(px(2.)).child(self.event_button(
                                            event,
                                            event.title.clone(),
                                            cx,
                                        ))
                                    },
                                ))
                        },
                    )),
            )
            .child(
                div()
                    .id("time-grid-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.timeline)
                    .child(
                        div()
                            .flex()
                            .h(time_y(1440))
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(GUTTER))
                                    .children((0..24).map(|hour| {
                                        div()
                                            .h(px(HOUR_HEIGHT))
                                            .pr(px(6.))
                                            .pt(px(2.))
                                            .text_right()
                                            .text_size(px(10.))
                                            .text_color(rgb(MUTED))
                                            .child(format!("{hour:02}:00"))
                                    })),
                            )
                            .children(dates.iter().zip(events).enumerate().map(
                                |(index, (&date, events))| {
                                    column()
                                        .id(("timeline-day", index))
                                        .relative()
                                        .overflow_hidden()
                                        .when(date == today, |cell| cell.bg(rgb(0x151e2a)))
                                        .children((0..48).map(|half_hour| {
                                            let start = half_hour * 30;
                                            div()
                                                .id(("time-slot", half_hour as usize))
                                                .h(px(HOUR_HEIGHT / 2.))
                                                .when(half_hour % 2 == 0, |slot| {
                                                    slot.border_t_1().border_color(rgb(BORDER))
                                                })
                                                .when(self.can_edit(), |slot| {
                                                    slot.cursor_pointer()
                                                        .hover(|b| b.bg(rgb(RAISED)))
                                                        .on_click(cx.listener(
                                                            move |cal, _, window, cx| {
                                                                cal.new_event(
                                                                    date, start, false, window, cx,
                                                                );
                                                            },
                                                        ))
                                                })
                                        }))
                                        .children(timed_placements(date, &events).into_iter().map(
                                            |placement| {
                                                let label = format!(
                                                    "{} {}",
                                                    placement.event.start.strftime("%H:%M"),
                                                    placement.event.title
                                                );
                                                let width = 1. / placement.lanes as f32;
                                                div()
                                                    .absolute()
                                                    .left(relative(width * placement.lane as f32))
                                                    .w(relative(width))
                                                    .top(time_y(placement.start))
                                                    .h(time_y(placement.end - placement.start))
                                                    .pl(px(2.))
                                                    .pr(px(3.))
                                                    .pb(px(1.))
                                                    .child(
                                                        self.event_button(
                                                            placement.event,
                                                            label,
                                                            cx,
                                                        )
                                                        .h_full()
                                                        .items_start(),
                                                    )
                                            },
                                        ))
                                        .when(date == today, |cell| {
                                            cell.child(
                                                div()
                                                    .absolute()
                                                    .left_0()
                                                    .right_0()
                                                    .top(time_y(now))
                                                    .h(px(1.))
                                                    .bg(rgb(ACCENT)),
                                            )
                                        })
                                },
                            )),
                    ),
            )
    }
}

struct Placement<'a> {
    event: &'a Event,
    start: i64,
    end: i64,
    lane: usize,
    lanes: usize,
}

fn timed_placements<'a>(date: Date, events: &[&'a Event]) -> Vec<Placement<'a>> {
    let midnight = midnight(date);
    let mut placements: Vec<Placement<'_>> = Vec::new();
    let mut lane_ends = Vec::new();
    let mut group_start = 0;
    for &event in events.iter().filter(|event| !event.all_day) {
        let start = event.start.duration_since(midnight).as_mins().max(0);
        let end = event
            .end
            .duration_since(midnight)
            .as_mins()
            .max(start + 15)
            .min(1440);
        if lane_ends.iter().all(|&end| end <= start) {
            for placement in &mut placements[group_start..] {
                placement.lanes = lane_ends.len();
            }
            group_start = placements.len();
            lane_ends.clear();
        }
        let lane = lane_ends
            .iter()
            .position(|&end| end <= start)
            .unwrap_or(lane_ends.len());
        if lane == lane_ends.len() {
            lane_ends.push(end);
        } else {
            lane_ends[lane] = end;
        }
        placements.push(Placement {
            event,
            start,
            end,
            lane,
            lanes: 1,
        });
    }
    for placement in &mut placements[group_start..] {
        placement.lanes = lane_ends.len();
    }
    placements
}

#[cfg(test)]
mod tests {
    use super::{Date, Event, midnight, timed_placements};
    use jiff::SignedDuration;

    #[test]
    fn overnight_events_are_clipped_and_overlaps_are_split_into_lanes() {
        let date = Date::new(2026, 12, 30).unwrap();
        let event = |id, start, end| Event {
            id,
            title: format!("Event {id}"),
            start: midnight(date) + SignedDuration::from_mins(start),
            end: midnight(date) + SignedDuration::from_mins(end),
            all_day: false,
            location: String::new(),
            notes: String::new(),
        };
        let overnight = event(1, -60, 120);
        let overlap = event(2, 60, 120);
        let adjacent = event(3, 120, 1440);
        let placements = timed_placements(date, &[&overnight, &overlap, &adjacent]);
        assert_eq!((placements[0].start, placements[0].end), (0, 120));
        assert_eq!((placements[0].lane, placements[0].lanes), (0, 2));
        assert_eq!((placements[1].lane, placements[1].lanes), (1, 2));
        assert_eq!((placements[2].lane, placements[2].lanes), (0, 1));
        assert!(!adjacent.occurs_on(date.tomorrow().unwrap()));
    }
}
