use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::preview::{CALL_HISTORY, CallRecord, CallType, PERSONAL_CHATS};
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HistoryFilter {
    All,
    Individual,
    Groups,
    Missed,
    Incoming,
    Outgoing,
}

impl HistoryFilter {
    const ALL: [Self; 6] = [
        Self::All,
        Self::Individual,
        Self::Groups,
        Self::Missed,
        Self::Incoming,
        Self::Outgoing,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Individual => "Individual",
            Self::Groups => "Groups",
            Self::Missed => "Missed",
            Self::Incoming => "Incoming",
            Self::Outgoing => "Outgoing",
        }
    }

    fn includes(self, record: &CallRecord) -> bool {
        match self {
            Self::All => true,
            Self::Individual => record.participants.len() == 1,
            Self::Groups => record.participants.len() > 1,
            Self::Missed => matches!(record.kind, CallType::Missed),
            Self::Incoming => matches!(record.kind, CallType::Incoming),
            Self::Outgoing => matches!(record.kind, CallType::Outgoing),
        }
    }
}

pub struct Calls {
    query: Entity<InputState>,
    recipients: Vec<usize>,
    filter: HistoryFilter,
    speed_dial: Vec<usize>,
    adding_speed_dial: bool,
    _query_subscription: Subscription,
}

impl Calls {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Type a name"));
        let subscription =
            cx.subscribe_in(&query, window, |view, _, event, window, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => {
                    let matches = view.matches(cx);
                    if let [contact] = matches.as_slice() {
                        view.add_recipient(*contact, window, cx);
                    }
                }
                _ => {}
            });
        Self {
            query,
            recipients: Vec::new(),
            filter: HistoryFilter::All,
            speed_dial: vec![0],
            adding_speed_dial: false,
            _query_subscription: subscription,
        }
    }

    fn matches(&self, cx: &App) -> Vec<usize> {
        let value = self.query.read(cx).value();
        let query = value.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }

        PERSONAL_CHATS
            .iter()
            .enumerate()
            .filter(|(index, contact)| {
                !self.recipients.contains(index)
                    && query
                        .split_whitespace()
                        .all(|word| contact.title.to_lowercase().contains(word))
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn add_recipient(&mut self, contact: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.recipients.contains(&contact) {
            self.recipients.push(contact);
        }
        self.clear_query(window, cx);
    }

    fn clear_query(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    fn dialer(&self, cx: &Context<Self>) -> Div {
        let matches = self.matches(cx);
        let searching = !self.query.read(cx).value().trim().is_empty();
        let label = if self.recipients.len() > 1 {
            "Group call"
        } else {
            "Call"
        };
        section(SIDEBAR, 0.25)
            .child(header("Make a call"))
            .child(
                div()
                    .id("call-recipients")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(12.))
                    .child(
                        Input::new(&self.query)
                            .id("call-name")
                            .aria_label("Type a name"),
                    )
                    .when(searching && matches.is_empty(), |pane| {
                        pane.child(secondary("No matching people"))
                    })
                    .children(matches.into_iter().map(|index| {
                        let name = PERSONAL_CHATS[index].title;
                        contact_button(
                            ("call-match", index),
                            index,
                            format!("Add {name} to the call"),
                        )
                        .on_click(cx.listener(
                            move |view, _, window, cx| view.add_recipient(index, window, cx),
                        ))
                    }))
                    .children(self.recipients.iter().map(|&index| {
                        let name = PERSONAL_CHATS[index].title;
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(4.))
                            .bg(rgb(SELECTED))
                            .pl(px(8.))
                            .child(div().flex_1().min_w_0().truncate().child(name))
                            .child(
                                control(("remove-recipient", index), format!("Remove {name}"))
                                    .px(px(6.))
                                    .child("×")
                                    .on_click(cx.listener(move |view, _, _, cx| {
                                        view.recipients.retain(|&recipient| recipient != index);
                                        cx.notify();
                                    })),
                            )
                    })),
            )
            .child(
                div()
                    .flex_none()
                    .p(px(12.))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .id("place-call")
                            .role(Role::Button)
                            .aria_disabled(true)
                            .aria_label(label)
                            .flex()
                            .gap(px(7.))
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .bg(rgb(RAISED))
                            .text_color(rgb(MUTED))
                            .child(Icon::new(IconName::Phone).size(px(14.)))
                            .child(label),
                    )
                    .child(secondary("Calling is unavailable in the offline preview.").mt(px(7.))),
            )
    }

    fn history(&self, cx: &Context<Self>) -> Div {
        let rows: Vec<_> = CALL_HISTORY
            .iter()
            .enumerate()
            .filter(|(_, row)| self.filter.includes(row))
            .collect();
        section(PANEL, 0.5)
            .child(header("History"))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_wrap()
                    .gap(px(3.))
                    .p(px(8.))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .children(HistoryFilter::ALL.map(|filter| {
                        control(
                            (ElementId::from("call-filter"), filter.label()),
                            filter.label(),
                        )
                        .h(px(27.))
                        .px(px(6.))
                        .when(self.filter == filter, |button| {
                            button.bg(rgb(SELECTED)).text_color(rgb(ACCENT))
                        })
                        .child(filter.label())
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.filter = filter;
                            cx.notify();
                        }))
                    })),
            )
            .child(
                div()
                    .id("call-history")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .px(px(12.))
                    .when(rows.is_empty(), |pane| {
                        pane.child(secondary("No calls match this filter.").mt(px(12.)))
                    })
                    .children(rows.into_iter().map(|(index, record)| {
                        let names = record
                            .participants
                            .iter()
                            .map(|&index| PERSONAL_CHATS[index].title)
                            .collect::<Vec<_>>()
                            .join(", ");
                        let direction = match record.kind {
                            CallType::Incoming => "Incoming",
                            CallType::Outgoing => "Outgoing",
                            CallType::Missed => "Missed",
                        };
                        let detail = match record.duration {
                            Some(duration) => format!("{direction} · {duration}"),
                            None => direction.into(),
                        };
                        bare_control(
                            ("call-history-row", index),
                            format!("{names}, {detail}, {}. Select for a call.", record.when),
                        )
                        .h(px(52.))
                        .px(px(4.))
                        .gap(px(8.))
                        .focus_visible(|style| style.bg(rgb(SELECTED)).text_color(rgb(ACCENT)))
                        .child(Icon::new(IconName::Phone).size(px(14.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(div().truncate().child(names))
                                .child(secondary(detail)),
                        )
                        .child(secondary(record.when).flex_none())
                        .on_click(cx.listener(
                            move |view, _, window, cx| {
                                view.recipients = record.participants.to_vec();
                                view.clear_query(window, cx);
                            },
                        ))
                    })),
            )
    }

    fn speed_dial(&self, cx: &Context<Self>) -> Div {
        let available: Vec<_> = (0..PERSONAL_CHATS.len())
            .filter(|index| !self.speed_dial.contains(index))
            .collect();
        section(SIDEBAR, 0.25)
            .child(
                header("Speed dial")
                    .justify_between()
                    .when(!available.is_empty(), |header| {
                        let label = if self.adding_speed_dial {
                            "Done"
                        } else {
                            "Add"
                        };
                        header.child(control("add-speed-dial", label).child(label).on_click(
                            cx.listener(|view, _, _, cx| {
                                view.adding_speed_dial = !view.adding_speed_dial;
                                cx.notify();
                            }),
                        ))
                    }),
            )
            .child(
                div()
                    .id("speed-dial-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(5.))
                    .p(px(8.))
                    .when(
                        self.speed_dial.is_empty() && !self.adding_speed_dial,
                        |pane| pane.child(secondary("No speed dial contacts")),
                    )
                    .children(self.speed_dial.iter().map(|&index| {
                        let name = PERSONAL_CHATS[index].title;
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(2.))
                            .child(
                                contact_button(
                                    ("speed-dial-contact", index),
                                    index,
                                    format!("Add {name} to the call"),
                                )
                                .flex_1()
                                .min_w_0()
                                .on_click(cx.listener(
                                    move |view, _, window, cx| {
                                        view.add_recipient(index, window, cx)
                                    },
                                )),
                            )
                            .child(
                                control(
                                    ("remove-speed-dial", index),
                                    format!("Remove {name} from speed dial"),
                                )
                                .px(px(4.))
                                .child("×")
                                .on_click(cx.listener(
                                    move |view, _, _, cx| {
                                        view.speed_dial.retain(|&contact| contact != index);
                                        cx.notify();
                                    },
                                )),
                            )
                    }))
                    .when(self.adding_speed_dial, |pane| {
                        pane.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .pt(px(6.))
                                .border_t_1()
                                .border_color(rgb(BORDER))
                                .children(available.into_iter().map(|index| {
                                    let name = PERSONAL_CHATS[index].title;
                                    contact_button(
                                        ("speed-dial-option", index),
                                        index,
                                        format!("Add {name} to speed dial"),
                                    )
                                    .on_click(cx.listener(
                                        move |view, _, _, cx| {
                                            view.speed_dial.push(index);
                                            view.adding_speed_dial = false;
                                            cx.notify();
                                        },
                                    ))
                                })),
                        )
                    }),
            )
    }
}

impl Render for Calls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(self.dialer(cx).border_r_1().border_color(rgb(BORDER)))
            .child(self.history(cx))
            .child(self.speed_dial(cx).border_l_1().border_color(rgb(BORDER)))
    }
}

fn section(background: u32, width: f32) -> Div {
    pane(background).flex_none().min_w_0().w(relative(width))
}

fn header(title: &'static str) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(46.))
        .px(px(12.))
        .border_b_1()
        .border_color(rgb(BORDER))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

fn secondary(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.))
        .text_color(rgb(MUTED))
        .child(text.into())
}

fn control(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Stateful<Div> {
    bare_control(id, name)
        .border_1()
        .border_color(transparent_black())
        .focus_visible(|style| style.border_color(rgb(ACCENT)))
}

fn bare_control(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .flex()
        .flex_none()
        .items_center()
        .h(px(30.))
        .px(px(8.))
        .text_size(px(12.))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(RAISED)))
}

fn contact_button(id: impl Into<ElementId>, index: usize, label: String) -> Stateful<Div> {
    let contact = &PERSONAL_CHATS[index];
    control(id, label)
        .h(px(34.))
        .px(px(4.))
        .gap(px(6.))
        .child(avatar(contact.initials, contact.color, 22.))
        .child(div().truncate().child(contact.title))
}
