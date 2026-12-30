use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub const CANVAS: u32 = 0x0a0c0f;
pub const SIDEBAR: u32 = 0x0e1116;
pub const PANEL: u32 = 0x13171e;
pub const RAISED: u32 = 0x1b222c;
pub const BORDER: u32 = 0x293340;
pub const TEXT: u32 = 0xf1f5fa;
pub const MUTED: u32 = 0xa2afbf;
pub const ACCENT: u32 = 0x62baff;
pub const SELECTED: u32 = 0x14283b;

pub fn pane(background: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .min_h_0()
        .bg(rgb(background))
        .overflow_hidden()
}

pub fn avatar(initials: &'static str, color: u32, side: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .rounded_full()
        .items_center()
        .justify_center()
        .size(px(side))
        .bg(rgb(color))
        .text_color(rgb(TEXT))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initials)
}

pub fn navigation_button(id: &'static str, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .border_1()
        .border_color(transparent_black())
        .text_color(rgb(MUTED))
        .cursor_pointer()
        .when(selected, |row| {
            row.bg(rgb(SELECTED))
                .text_color(rgb(ACCENT))
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!selected, |row| {
            row.hover(|style| style.bg(rgb(RAISED)).text_color(rgb(TEXT)))
        })
        .focus_visible(|style| style.border_color(rgb(ACCENT)))
}

pub fn panel_header(leading: Option<Div>, title: &'static str, subtitle: &'static str) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(11.))
        .px(px(20.))
        .py(px(6.))
        .border_b_1()
        .border_color(rgb(BORDER))
        .children(leading)
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(MUTED))
                        .child(subtitle),
                ),
        )
}
