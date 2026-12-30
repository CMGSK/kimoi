use gpui_kit::*;

use crate::preview::{self, Conversation, Message};
use crate::theme::*;

pub struct Chat {
    selected: &'static Conversation,
}

impl Chat {
    pub fn new() -> Self {
        Self {
            selected: &preview::PERSONAL_CHATS[0],
        }
    }

    fn sidebar(&self, cx: &Context<Self>) -> Div {
        pane(SIDEBAR)
            .w(px(216.))
            .border_r_1()
            .border_color(rgb(BORDER))
            .flex_none()
            .child(
                div()
                    .id("chat-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(6.))
                    .children(preview::CHAT_GROUPS.iter().map(|(label, conversations)| {
                        div()
                            .mb(px(8.))
                            .child(
                                div()
                                    .px(px(8.))
                                    .py(px(5.))
                                    .text_color(rgb(MUTED))
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(*label),
                            )
                            .children(conversations.iter().map(|conversation| {
                                navigation_button(
                                    conversation.id,
                                    self.selected.id == conversation.id,
                                )
                                .role(Role::Button)
                                .aria_label(conversation.title)
                                .min_w_0()
                                .h(px(32.))
                                .px(px(7.))
                                .mb(px(2.))
                                .gap(px(8.))
                                .text_size(px(13.))
                                .child(avatar(conversation.initials, conversation.color, 24.))
                                .child(div().min_w_0().truncate().child(conversation.title))
                                .on_click(cx.listener(
                                    move |view, _, _, cx| {
                                        if view.selected.id != conversation.id {
                                            view.selected = conversation;
                                            cx.notify();
                                        }
                                    },
                                ))
                            }))
                    })),
            )
    }
}

impl Render for Chat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(self.sidebar(cx))
            .child(conversation_panel(self.selected))
    }
}

fn conversation_panel(conversation: &'static Conversation) -> Div {
    pane(PANEL)
        .flex_1()
        .min_w_0()
        .child(panel_header(
            Some(avatar(conversation.initials, conversation.color, 30.)),
            conversation.title,
            conversation.subtitle,
        ))
        .child(
            div()
                .id((ElementId::from("timeline"), conversation.id))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(22.))
                .py(px(18.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .pb(px(17.))
                        .text_size(px(12.))
                        .text_color(rgb(MUTED))
                        .child(div().flex_1().h(px(1.)).bg(rgb(BORDER)))
                        .child("Today")
                        .child(div().flex_1().h(px(1.)).bg(rgb(BORDER))),
                )
                .children(
                    conversation
                        .messages
                        .chunk_by(|previous, next| previous.author == next.author)
                        .map(message_group),
                ),
        )
        .child(
            div()
                .flex_none()
                .border_t_1()
                .border_color(rgb(BORDER))
                .px(px(22.))
                .py(px(12.))
                .text_color(rgb(MUTED))
                .text_size(px(12.))
                .child("Messaging is unavailable in this preview"),
        )
}

fn message_group(messages: &[Message]) -> Div {
    let first = &messages[0];

    div()
        .flex()
        .gap(px(8.))
        .pb(px(8.))
        .child(avatar(first.initials, first.color, 28.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(1.))
                .line_height(px(18.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(first.author))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(MUTED))
                                .child(first.time),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .children(messages.iter().map(|message| div().child(message.body))),
                ),
        )
}
