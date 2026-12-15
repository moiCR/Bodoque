use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{App, Background, Div, Hsla, Styled, div, linear_color_stop, linear_gradient, px};

use crate::ui::UiExt;

pub const CARD_RADIUS: f32 = 24.0;

pub fn card_colors(cx: &App) -> (Hsla, Hsla, Hsla) {
    let theme = cx.theme();
    let is_dark = theme.mode.is_dark();
    if is_dark {
        (theme.muted, theme.popover, theme.border.opacity(0.85))
    } else {
        (
            theme.popover,
            theme.muted.opacity(0.45),
            theme.border.opacity(0.85),
        )
    }
}

pub fn card_surface(cx: &App) -> Div {
    let (raised, surface, border) = card_colors(cx);
    div()
        .rounded(px(CARD_RADIUS))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(raised, 0.0),
            linear_color_stop(surface, 1.0),
        ))
        .border_1()
        .border_color(border)
        .shadow_md()
}

pub fn card_surface_hover(cx: &App) -> Background {
    let theme = cx.theme();
    let mode = theme.mode;
    let is_dark = mode.is_dark();
    let hover = cx.ui().surface_hover(mode).unwrap_or(theme.muted);
    if is_dark {
        linear_gradient(
            180.0,
            linear_color_stop(hover, 0.0),
            linear_color_stop(theme.muted, 1.0),
        )
    } else {
        linear_gradient(
            180.0,
            linear_color_stop(theme.popover, 0.0),
            linear_color_stop(hover, 1.0),
        )
    }
}
