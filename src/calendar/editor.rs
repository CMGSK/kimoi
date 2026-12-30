use gpui_kit::base::Disableable;
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::{Sizable, checkbox::Checkbox};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use jiff::civil::{Date, Time};

use super::store::Event;
use super::{Calendar, button, primary};
use crate::theme::*;

pub(super) struct Editor {
    pub id: Option<u64>,
    pub all_day: bool,
    title: Entity<InputState>,
    start_date: Entity<InputState>,
    start_time: Entity<InputState>,
    end_date: Entity<InputState>,
    end_time: Entity<InputState>,
    location: Entity<InputState>,
    notes: Entity<TextareaState>,
    confirm_delete: bool,
}

impl Editor {
    pub fn new(
        event: Event,
        id: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Calendar>,
    ) -> Self {
        let end_date = if event.all_day {
            event.end.date().yesterday().unwrap()
        } else {
            event.end.date()
        };
        let notes = cx.new(|cx| TextareaState::new(window, cx).default_value(event.notes));
        let mut input = |value: String, hint| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value)
                    .placeholder(hint)
            })
        };
        let editor = Self {
            id,
            all_day: event.all_day,
            title: input(event.title, "Event title"),
            start_date: input(event.start.strftime("%Y-%m-%d").to_string(), "YYYY-MM-DD"),
            start_time: input(event.start.strftime("%H:%M").to_string(), "HH:MM"),
            end_date: input(end_date.strftime("%Y-%m-%d").to_string(), "YYYY-MM-DD"),
            end_time: input(event.end.strftime("%H:%M").to_string(), "HH:MM"),
            location: input(event.location, "Add a location"),
            notes,
            confirm_delete: false,
        };
        editor.title.read(cx).focus_handle(cx).focus(window, cx);
        editor
    }

    pub fn event(&self, id: u64, cx: &App) -> Result<Event, &'static str> {
        let title = self.title.read(cx).value().trim().to_owned();
        if title.is_empty() {
            return Err("Enter an event title.");
        }
        let date = |input: &Entity<InputState>| {
            Date::strptime("%Y-%m-%d", input.read(cx).value().trim())
                .ok()
                .filter(|date| (1900..=9998).contains(&date.year()))
                .ok_or("Enter dates in YYYY-MM-DD format (1900–9998).")
        };
        let time = |input: &Entity<InputState>| {
            Time::strptime("%H:%M", input.read(cx).value().trim())
                .map_err(|_| "Enter times in 24-hour HH:MM format.")
        };
        let start = date(&self.start_date)?;
        let end = date(&self.end_date)?;
        let (start, end) = if self.all_day {
            (
                super::store::midnight(start),
                super::store::midnight(end.tomorrow().unwrap()),
            )
        } else {
            (
                start.to_datetime(time(&self.start_time)?),
                end.to_datetime(time(&self.end_time)?),
            )
        };
        if end <= start {
            return Err("The event must end after it starts.");
        }
        Ok(Event {
            id,
            title,
            start,
            end,
            all_day: self.all_day,
            location: self.location.read(cx).value().trim().to_owned(),
            notes: self.notes.read(cx).value().trim().to_owned(),
        })
    }

    pub fn render(
        &self,
        saving: bool,
        error: Option<&SharedString>,
        cx: &Context<Calendar>,
    ) -> Div {
        let field = |label: &'static str, state: &Entity<InputState>| {
            div()
                .flex_1()
                .min_w_0()
                .child(field_label(label))
                .child(Input::new(state).aria_label(label).disabled(saving))
        };
        let dates = |label, date, time_label, time| {
            div()
                .flex()
                .gap(px(12.))
                .child(field(label, date))
                .when(!self.all_day, |row| row.child(field(time_label, time)))
        };
        let form = div()
            .max_w(px(560.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(field("Title", &self.title))
            .child(
                Checkbox::new("all-day")
                    .label("All day")
                    .checked(self.all_day)
                    .disabled(saving)
                    .on_click({
                        let calendar = cx.entity();
                        move |checked, _, cx| {
                            calendar.update(cx, |cal, cx| {
                                if let Some(editor) = &mut cal.editor {
                                    editor.all_day = *checked;
                                }
                                cal.editor_error = None;
                                cx.notify();
                            })
                        }
                    }),
            )
            .child(dates(
                "Start date",
                &self.start_date,
                "Start time (24-hour)",
                &self.start_time,
            ))
            .child(dates(
                "End date",
                &self.end_date,
                "End time (24-hour)",
                &self.end_time,
            ))
            .child(field("Location", &self.location))
            .child(
                div().child(field_label("Notes")).child(
                    Textarea::new(&self.notes)
                        .aria_label("Notes")
                        .small()
                        .h(px(76.))
                        .disabled(saving),
                ),
            );

        let actions = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                primary("save-event", if saving { "Saving…" } else { "Save" })
                    .aria_disabled(saving)
                    .when(!saving, |b| {
                        b.on_click(cx.listener(|cal, _, _, cx| cal.save_event(cx)))
                    }),
            )
            .child(
                button("cancel-event", "Cancel")
                    .child("Cancel")
                    .aria_disabled(saving)
                    .when(!saving, |b| {
                        b.on_click(cx.listener(|cal, _, _, cx| cal.close_editor(cx)))
                    }),
            )
            .when(self.id.is_some() && !saving, |row| {
                let label = if self.confirm_delete {
                    "Confirm deletion"
                } else {
                    "Delete"
                };
                row.child(
                    button("delete-event", label)
                        .text_color(rgb(0xffa098))
                        .child(label)
                        .on_click(cx.listener(|cal, _, _, cx| {
                            let editor = cal.editor.as_mut().unwrap();
                            if editor.confirm_delete {
                                cal.delete_event(cx);
                            } else {
                                editor.confirm_delete = true;
                                cx.notify();
                            }
                        })),
                )
            });

        div()
            .flex()
            .flex_col()
            .min_h_0()
            .flex_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(16.))
                    .h(px(50.))
                    .flex_none()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(
                        button("back-to-calendar", "Back to calendar")
                            .child("Back to calendar")
                            .aria_disabled(saving)
                            .when(!saving, |b| {
                                b.on_click(cx.listener(|cal, _, _, cx| cal.close_editor(cx)))
                            }),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if self.id.is_some() {
                                "Edit event"
                            } else {
                                "New event"
                            }),
                    ),
            )
            .child(
                div()
                    .id("calendar-form-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(20.))
                    .child(form),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .px(px(20.))
                    .py(px(8.))
                    .children(error.map(|error| {
                        div()
                            .id("calendar-editor-error")
                            .role(Role::Alert)
                            .text_color(rgb(0xffa098))
                            .child(error.clone())
                    }))
                    .when(self.confirm_delete && !saving, |footer| {
                        footer.child("Delete this event?")
                    })
                    .child(actions),
            )
    }
}

fn field_label(label: &'static str) -> Div {
    div()
        .mb(px(5.))
        .text_size(px(12.))
        .text_color(rgb(MUTED))
        .child(label)
}
