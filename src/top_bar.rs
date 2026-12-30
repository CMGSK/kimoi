use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::preview::{SESSION_INITIALS, SESSION_NAME, YOU};
use crate::theme::{MUTED, RAISED, TEXT, avatar, navigation_button};

pub const HEIGHT: Pixels = px(48.);

pub struct TopBar {
    options_open: bool,
    options_focus: FocusHandle,
    quit_focus: FocusHandle,
}

impl TopBar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            options_open: false,
            options_focus: cx.focus_handle(),
            quit_focus: cx.focus_handle(),
        }
    }

    fn set_options_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.options_open = open;
        if open {
            self.quit_focus.focus(window, cx);
        } else {
            self.options_focus.focus(window, cx);
        }
        cx.notify();
    }
}

impl Render for TopBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .absolute()
            .inset_0()
            .when(self.options_open, |layer| {
                layer.child(div().absolute().inset_0().occlude().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|bar, _, window, cx| bar.set_options_open(false, window, cx)),
                ))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(HEIGHT)
                    .px(px(20.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(MUTED))
                            .child("Offline preview"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .relative()
                                    .on_key_down(cx.listener(
                                        |bar, event: &KeyDownEvent, window, cx| {
                                            if bar.options_open && event.keystroke.key == "escape" {
                                                cx.stop_propagation();
                                                bar.set_options_open(false, window, cx);
                                            }
                                        },
                                    ))
                                    .child(
                                        navigation_button("options", self.options_open)
                                            .track_focus(&self.options_focus)
                                            .role(Role::Button)
                                            .aria_label("Options")
                                            .aria_expanded(self.options_open)
                                            .size(px(32.))
                                            .justify_center()
                                            .child(Icon::new(IconName::Ellipsis).size(px(18.)))
                                            .on_click(cx.listener(|bar, _, window, cx| {
                                                bar.set_options_open(!bar.options_open, window, cx);
                                            })),
                                    )
                                    .when(self.options_open, |options| {
                                        options.child(
                                            div()
                                                .absolute()
                                                .right_0()
                                                .top(px(36.))
                                                .w(px(144.))
                                                .occlude()
                                                .bg(rgb(RAISED))
                                                .p(px(4.))
                                                .child(
                                                    navigation_button("quit", false)
                                                        .track_focus(&self.quit_focus)
                                                        .role(Role::Button)
                                                        .h(px(32.))
                                                        .px(px(8.))
                                                        .text_color(rgb(TEXT))
                                                        .child("Quit Kimoi")
                                                        .on_click(|_, _, cx| cx.quit()),
                                                ),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .text_size(px(13.))
                                    .child(SESSION_NAME)
                                    .child(avatar(SESSION_INITIALS, YOU, 28.)),
                            ),
                    ),
            )
    }
}
