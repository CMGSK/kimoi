use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;

use kimoi::auth::{AuthConfig, RUNTIME, Session, SignInError};

use crate::theme::{MUTED, TEXT};

pub struct Account {
    state: State,
}

enum State {
    SignedOut(Option<String>),
    SigningIn { _pending: PendingSignIn },
    SignedIn(Box<Session>),
}

struct PendingSignIn {
    abort: tokio::task::AbortHandle,
    _task: Task<()>,
}

impl Drop for PendingSignIn {
    fn drop(&mut self) {
        self.abort.abort();
    }
}

impl Account {
    pub fn new() -> Self {
        Self {
            state: State::SignedOut(None),
        }
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        let config = match AuthConfig::from_environment() {
            Ok(config) => config,
            Err(error) => {
                self.state = State::SignedOut(Some(error.to_string()));
                cx.notify();
                return;
            }
        };
        let request = RUNTIME.spawn(config.sign_in());
        let abort = request.abort_handle();
        let task = cx.spawn(async move |account, cx| {
            let result = request.await.unwrap_or(Err(SignInError::Network));
            account
                .update(cx, |view, cx| {
                    view.state = match result {
                        Ok(session) => State::SignedIn(Box::new(session)),
                        Err(error) => State::SignedOut(Some(error.to_string())),
                    };
                    cx.notify();
                })
                .ok();
        });
        self.state = State::SigningIn {
            _pending: PendingSignIn { abort, _task: task },
        };
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.state = State::SignedOut(None);
        cx.notify();
    }
}

impl Render for Account {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = div()
            .flex()
            .items_center()
            .justify_end()
            .min_w_0()
            .gap(px(8.))
            .text_size(px(13.));
        match &self.state {
            State::SignedOut(error) => row
                .children(error.as_ref().map(|message| {
                    div()
                        .truncate()
                        .text_color(rgb(TEXT))
                        .child(message.clone())
                }))
                .child(
                    Button::new("sign-in")
                        .ghost()
                        .flex_none()
                        .h(px(32.))
                        .label("Sign in")
                        .on_click(cx.listener(|view, _, _, cx| view.sign_in(cx))),
                ),
            State::SigningIn { .. } => row
                .child(
                    div()
                        .truncate()
                        .text_color(rgb(MUTED))
                        .child("Complete sign-in in your browser"),
                )
                .child(
                    Button::new("cancel-sign-in")
                        .ghost()
                        .flex_none()
                        .h(px(32.))
                        .label("Cancel")
                        .on_click(cx.listener(|view, _, _, cx| view.reset(cx))),
                ),
            State::SignedIn(session) => {
                let profile = &session.profile;
                let name = if profile.display_name.trim().is_empty() {
                    &profile.user_principal_name
                } else {
                    &profile.display_name
                };
                row.child(div().truncate().text_color(rgb(TEXT)).child(name.clone()))
                    .child(
                        Button::new("sign-out")
                            .ghost()
                            .flex_none()
                            .h(px(32.))
                            .label("Sign out")
                            .on_click(cx.listener(|view, _, _, cx| view.reset(cx))),
                    )
            }
        }
    }
}
