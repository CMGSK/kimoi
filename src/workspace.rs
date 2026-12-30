use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::calendar::Calendar;
use crate::calls::Calls;
use crate::chat::Chat;
use crate::preview::{self, PreviewRow};
use crate::theme::*;
use crate::top_bar::{self, TopBar};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Chat,
    Activity,
    Calendar,
    Calls,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Activity, Self::Chat, Self::Calendar, Self::Calls];

    fn label(self) -> &'static str {
        match self {
            Self::Chat => "Chat",
            Self::Activity => "Activity",
            Self::Calendar => "Calendar",
            Self::Calls => "Calls",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Chat => IconName::MessagesSquare,
            Self::Activity => IconName::Bell,
            Self::Calendar => IconName::CalendarDays,
            Self::Calls => IconName::Phone,
        }
    }
}

pub struct Workspace {
    tab: Tab,
    chat: Entity<Chat>,
    calendar: Entity<Calendar>,
    calls: Entity<Calls>,
    top_bar: Entity<TopBar>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            tab: Tab::Chat,
            chat: cx.new(|_| Chat::new()),
            calendar: cx.new(Calendar::new),
            calls: cx.new(|cx| Calls::new(window, cx)),
            top_bar: cx.new(TopBar::new),
        }
    }

    fn rail(&self, cx: &Context<Self>) -> Stateful<Div> {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(54.))
            .px(px(4.))
            .py(px(4.))
            .gap(px(4.))
            .id("workspace-tabs")
            .role(Role::TabList)
            .children(Tab::ALL.map(|tab| {
                navigation_button(tab.label(), self.tab == tab)
                    .aria_label(tab.label())
                    .role(Role::Tab)
                    .aria_selected(self.tab == tab)
                    .justify_center()
                    .h(px(36.))
                    .child(Icon::new(tab.icon()).size(px(18.)))
                    .tooltip(move |_, cx| cx.new(|_| TabHint(tab.label())).into())
                    .tooltip_show_delay(Duration::from_secs(2))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        if view.tab != tab {
                            view.tab = tab;
                            cx.notify();
                        }
                    }))
            }))
            .child(
                div()
                    .id("OneDrive")
                    .role(Role::Tab)
                    .aria_label("OneDrive")
                    .aria_disabled(true)
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(36.))
                    .text_color(rgb(MUTED))
                    .child(Icon::new(IconName::Cloud).size(px(18.)).opacity(0.45))
                    .tooltip(|_, cx| cx.new(|_| TabHint("OneDrive")).into())
                    .tooltip_show_delay(Duration::from_secs(2)),
            )
    }
}

struct TabHint(&'static str);

impl Render for TabHint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(RAISED))
            .border_1()
            .border_color(rgb(BORDER))
            .px(px(8.))
            .py(px(4.))
            .text_color(rgb(TEXT))
            .text_size(px(12.))
            .child(self.0)
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = match self.tab {
            Tab::Chat => self.chat.clone().into_any_element(),
            Tab::Activity => preview_panel(self.tab, "Recent activity", preview::NOTIFICATIONS)
                .into_any_element(),
            Tab::Calendar => self.calendar.clone().into_any_element(),
            Tab::Calls => self.calls.clone().into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .pt(top_bar::HEIGHT)
            .px(px(12.))
            .pb(px(12.))
            .bg(rgb(CANVAS))
            .text_color(rgb(TEXT))
            .text_size(px(14.))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.rail(cx))
                    .child(panel),
            )
            .child(self.top_bar.clone())
    }
}

fn preview_panel(tab: Tab, subtitle: &'static str, rows: &[PreviewRow]) -> Div {
    pane(PANEL)
        .flex_1()
        .min_w_0()
        .child(panel_header(None, tab.label(), subtitle))
        .child(
            div()
                .id((ElementId::from("preview-list"), tab.label()))
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(18.))
                .children(rows.iter().map(|row| {
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .border_b_1()
                        .border_color(rgb(BORDER))
                        .py(px(10.))
                        .child(
                            div()
                                .min_w_0()
                                .child(
                                    div()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(row.title),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(rgb(MUTED))
                                        .child(row.detail),
                                ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(12.))
                                .text_color(rgb(MUTED))
                                .child(row.trailing),
                        )
                })),
        )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui_kit::{AssetSource, SvgRenderer, assets::IconName};

    use super::Tab;
    use crate::AppAssets;

    #[test]
    fn workspace_icons_render() {
        let renderer = SvgRenderer::new(Arc::new(AppAssets));
        let icons = Tab::ALL
            .map(Tab::icon)
            .into_iter()
            .chain([IconName::Cloud, IconName::Ellipsis]);

        for icon in icons {
            let path = icon.path();
            let svg = AppAssets
                .load(&path)
                .unwrap_or_else(|error| panic!("Could not load {path}: {error}"))
                .unwrap_or_else(|| panic!("Missing icon {path}"));
            let image = renderer
                .render_single_frame(&svg, 1.)
                .unwrap_or_else(|error| panic!("Could not render {path}: {error}"));
            let pixels = image.as_bytes(0).expect("Expected a rasterized SVG frame");
            assert!(
                pixels.chunks_exact(4).any(|pixel| pixel[3] != 0),
                "{path} is blank"
            );
        }
    }
}
