mod editor;
mod grid;
mod store;

use std::io;
use std::path::PathBuf;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use jiff::civil::{Date, Time};
use jiff::{SignedDuration, ToSpan, ZonedDateTime};

use self::editor::Editor;
use self::store::{Event, midnight};
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Day,
    WorkWeek,
    Week,
    Month,
}

impl View {
    const ALL: [Self; 4] = [Self::Day, Self::WorkWeek, Self::Week, Self::Month];

    fn label(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::WorkWeek => "Work week",
            Self::Week => "Week",
            Self::Month => "Month",
        }
    }

    fn days(self) -> i64 {
        match self {
            Self::Day => 1,
            Self::WorkWeek => 5,
            Self::Week | Self::Month => 7,
        }
    }
}

pub struct Calendar {
    date: Date,
    view: View,
    events: Vec<Event>,
    path: Option<PathBuf>,
    loading: bool,
    saving: bool,
    store_error: Option<SharedString>,
    editor_error: Option<SharedString>,
    editor: Option<Editor>,
    timeline: ScrollHandle,
    month_scroll: ScrollHandle,
}

impl Calendar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut calendar = Self {
            date: ZonedDateTime::now().date(),
            view: View::WorkWeek,
            events: Vec::new(),
            path: None,
            loading: false,
            saving: false,
            store_error: None,
            editor_error: None,
            editor: None,
            timeline: ScrollHandle::new(),
            month_scroll: ScrollHandle::new(),
        };
        calendar.reset_scroll(8 * 60);
        calendar.load(cx);
        calendar
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        self.store_error = None;
        let task = cx.background_executor().spawn(async {
            let path = store::path()?;
            let events = store::load(&path)?;
            Ok::<_, io::Error>((path, events))
        });
        cx.spawn(async move |entity, cx| {
            let result = task.await;
            let _ = entity.update(cx, |calendar, cx| {
                calendar.loading = false;
                match result {
                    Ok((path, events)) => {
                        calendar.path = Some(path);
                        calendar.events = events;
                    }
                    Err(error) => {
                        calendar.store_error =
                            Some(format!("Could not open the local calendar. {error}").into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn can_edit(&self) -> bool {
        self.path.is_some() && !self.saving
    }

    fn open_editor(
        &mut self,
        event: Event,
        id: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.can_edit() {
            self.editor = Some(Editor::new(event, id, window, cx));
            self.editor_error = None;
            cx.notify();
        }
    }

    fn new_event(
        &mut self,
        date: Date,
        minute: i64,
        all_day: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = midnight(date) + SignedDuration::from_mins(minute);
        let end = start + SignedDuration::from_mins(if all_day { 1440 } else { 60 });
        self.open_editor(
            Event {
                id: 0,
                title: String::new(),
                start,
                end,
                all_day,
                location: String::new(),
                notes: String::new(),
            },
            None,
            window,
            cx,
        );
    }

    fn close_editor(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        self.editor_error = None;
        cx.notify();
    }

    fn save_event(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else { return };
        let id = editor
            .id
            .unwrap_or_else(|| self.events.iter().map(|event| event.id).max().unwrap_or(0) + 1);
        let event = match editor.event(id, cx) {
            Ok(event) => event,
            Err(error) => {
                self.editor_error = Some(error.into());
                cx.notify();
                return;
            }
        };
        let mut events = self.events.clone();
        events.retain(|existing| existing.id != id);
        let destination = (event.start.date(), minute(event.start.time()));
        events.push(event);
        self.persist(events, Some(destination), cx);
    }

    fn delete_event(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.editor.as_ref().and_then(|editor| editor.id) else {
            return;
        };
        let events = self
            .events
            .iter()
            .filter(|event| event.id != id)
            .cloned()
            .collect();
        self.persist(events, None, cx);
    }

    fn persist(
        &mut self,
        events: Vec<Event>,
        destination: Option<(Date, i64)>,
        cx: &mut Context<Self>,
    ) {
        if !self.can_edit() {
            return;
        }
        let path = self.path.clone().unwrap();
        self.saving = true;
        self.editor_error = None;
        let task = cx.background_executor().spawn(async move {
            store::save(&path, &events)?;
            Ok::<_, io::Error>(events)
        });
        cx.spawn(async move |entity, cx| {
            let result = task.await;
            let _ = entity.update(cx, |calendar, cx| {
                calendar.saving = false;
                match result {
                    Ok(events) => {
                        calendar.events = events;
                        if let Some((date, minute)) = destination {
                            calendar.select(date);
                            calendar.reset_scroll(minute.saturating_sub(60).max(0));
                        }
                        calendar.close_editor(cx);
                    }
                    Err(error) => {
                        calendar.editor_error =
                            Some(format!("Could not save your changes. {error}").into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn reset_scroll(&self, minute: i64) {
        self.timeline
            .set_offset(point(px(0.), -grid::time_y(minute)));
    }

    fn reveal_month_date(&self) {
        let first = week_start(self.date.first_of_month());
        let row = (self.date - first).get_days() as usize / 7;
        self.month_scroll.scroll_to_item(row);
    }

    fn select(&mut self, date: Date) {
        self.date = date;
        if self.view == View::Month {
            self.reveal_month_date();
        }
        if self.view == View::WorkWeek && date.weekday().to_monday_zero_offset() >= 5 {
            self.view = View::Day;
        }
    }

    fn move_date(&mut self, forward: bool, month: bool) {
        let step = if month || self.view == View::Month {
            1.month()
        } else if self.view == View::Day {
            1.day()
        } else {
            1.week()
        };
        let next = self.date.checked_add(if forward { step } else { -step });
        if let Ok(date) = next
            && (1900..=9998).contains(&date.year())
        {
            if month {
                self.select(date);
            } else {
                self.date = date;
                if self.view == View::Month {
                    self.month_scroll.set_offset(point(px(0.), px(0.)));
                }
            }
        }
    }

    fn heading(&self) -> String {
        match self.view {
            View::Day => self.date.strftime("%-d %B %Y").to_string(),
            View::Month => self.date.strftime("%B %Y").to_string(),
            View::WorkWeek | View::Week => {
                let first = week_start(self.date);
                let last = first + (self.view.days() - 1).days();
                if first.month() == last.month() {
                    format!("{}–{}", first.strftime("%-d"), last.strftime("%-d %B %Y"))
                } else if first.year() == last.year() {
                    format!(
                        "{} – {}",
                        first.strftime("%-d %b"),
                        last.strftime("%-d %b %Y")
                    )
                } else {
                    format!(
                        "{} – {}",
                        first.strftime("%-d %b %Y"),
                        last.strftime("%-d %b %Y")
                    )
                }
            }
        }
    }
}

impl Render for Calendar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = ZonedDateTime::now();
        let today = now.date();
        pane(PANEL)
            .flex_1()
            .min_w_0()
            .child(if let Some(editor) = &self.editor {
                editor
                    .render(self.saving, self.editor_error.as_ref(), cx)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .h(px(50.))
                            .px(px(12.))
                            .gap(px(6.))
                            .border_b_1()
                            .border_color(rgb(BORDER))
                            .child(button("calendar-today", "Today").child("Today").on_click(
                                cx.listener(move |cal, _, _, cx| {
                                    cal.select(today);
                                    cal.reset_scroll(8 * 60);
                                    cx.notify();
                                }),
                            ))
                            .children([false, true].map(|forward| {
                                let (id, label, text) = if forward {
                                    ("next", "Next period", "Next")
                                } else {
                                    ("previous", "Previous period", "Previous")
                                };
                                button(id, label).child(text).on_click(cx.listener(
                                    move |cal, _, _, cx| {
                                        cal.move_date(forward, false);
                                        cx.notify();
                                    },
                                ))
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(4.))
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.heading()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(2.))
                                    .children(View::ALL.map(|view| {
                                        button(view.label(), view.label())
                                            .when(self.view == view, |b| {
                                                b.bg(rgb(SELECTED)).text_color(rgb(ACCENT))
                                            })
                                            .child(view.label())
                                            .on_click(cx.listener(move |cal, _, _, cx| {
                                                cal.view = view;
                                                if view == View::Month {
                                                    cal.reveal_month_date();
                                                }
                                                cx.notify();
                                            }))
                                    })),
                            )
                            .child(
                                primary("new-event", "New event")
                                    .aria_disabled(!self.can_edit())
                                    .when(!self.can_edit(), |b| {
                                        b.bg(rgb(RAISED)).text_color(rgb(MUTED))
                                    })
                                    .when(self.can_edit(), |b| {
                                        b.on_click(cx.listener(|cal, _, window, cx| {
                                            cal.new_event(cal.date, 9 * 60, false, window, cx)
                                        }))
                                    }),
                            ),
                    )
                    .when(self.loading, |panel| {
                        panel.child(div().px(px(16.)).py(px(8.)).child("Loading calendar…"))
                    })
                    .when_some(self.store_error.clone(), |panel, error| {
                        panel.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .px(px(12.))
                                .bg(rgb(RAISED))
                                .child(div().flex_1().child(error))
                                .child(
                                    button("retry-calendar", "Retry")
                                        .child("Retry")
                                        .on_click(cx.listener(|cal, _, _, cx| cal.load(cx))),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .child(self.mini_month(today, cx))
                            .child(if self.view == View::Month {
                                self.month_grid(today, window.viewport_size().height < px(620.), cx)
                                    .into_any_element()
                            } else {
                                self.time_grid(today, minute(now.time()), cx)
                                    .into_any_element()
                            }),
                    )
                    .into_any_element()
            })
    }
}

fn week_start(date: Date) -> Date {
    date - date.weekday().to_monday_zero_offset().days()
}

fn minute(time: Time) -> i64 {
    i64::from(time.hour()) * 60 + i64::from(time.minute())
}

fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    control(id, label).hover(|style| style.bg(rgb(RAISED)))
}

fn control(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .flex()
        .flex_none()
        .items_center()
        .h(px(30.))
        .px(px(9.))
        .text_size(px(13.))
        .cursor_pointer()
        .border_1()
        .border_color(transparent_black())
        .focus_visible(|style| style.border_color(rgb(ACCENT)))
}

fn primary(id: &'static str, label: &'static str) -> Stateful<Div> {
    control(id, label)
        .bg(rgb(ACCENT))
        .text_color(rgb(CANVAS))
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|style| style.bg(rgb(0x8acbff)))
        .child(label)
}
