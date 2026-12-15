use std::time::Duration;

use gpui_kit::base::{Transition, transition};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{Entity, Focusable as _, InteractiveElement, MouseButton, px};
use gpui_pages::prelude::*;

pub const FIELD_RADIUS: f32 = 14.0;
pub const FIELD_HEIGHT: f32 = 62.0;

pub fn integrated_field(
    id: &'static str,
    label: &'static str,
    state: &Entity<InputState>,
    masked: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let focus_handle = state.read(cx).focus_handle(cx);
    let is_focused = focus_handle.is_focused(window);

    let (is_dark, surface, border, ring, muted_fg, accent) = {
        let theme = cx.theme();
        (
            theme.mode.is_dark(),
            theme.popover,
            theme.border,
            theme.ring,
            theme.muted_foreground,
            theme.accent,
        )
    };

    let target_border = if is_focused {
        ring
    } else {
        border.opacity(0.75)
    };
    let target_bg = if is_focused {
        surface.opacity(if is_dark { 0.72 } else { 1.0 })
    } else {
        surface.opacity(if is_dark { 0.35 } else { 0.72 })
    };
    let target_label_fg = if is_focused { accent } else { muted_fg };

    let policy = Transition::new(Duration::from_millis(180));
    let animated_border = transition((id, "border"), target_border, policy.clone(), window, cx);
    let animated_bg = transition((id, "bg"), target_bg, policy.clone(), window, cx);
    let animated_label_fg = transition((id, "label"), target_label_fg, policy, window, cx);

    div()
        .id(id)
        .w_full()
        .h(px(FIELD_HEIGHT))
        .rounded(px(FIELD_RADIUS))
        .px(px(16.))
        .py(px(9.))
        .bg(animated_bg)
        .border_1()
        .border_color(animated_border)
        .cursor_text()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            focus_handle.focus(window, cx);
        })
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(animated_label_fg)
                .child(label),
        )
        .child(
            Input::new(state)
                .appearance(false)
                .p_0()
                .when(masked, |input| input.mask_toggle()),
        )
}
