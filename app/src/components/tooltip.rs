use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::StyledExt as _;
use gpui_kit::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, px,
};

pub struct ActionTooltip {
    label: SharedString,
}

impl ActionTooltip {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

impl Render for ActionTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title_fg, bg, border) = {
            let theme = cx.theme();
            let is_dark = theme.mode.is_dark();
            (
                if is_dark {
                    theme.primary_foreground
                } else {
                    theme.foreground
                },
                theme.popover,
                theme.border.opacity(if is_dark { 0.85 } else { 0.90 }),
            )
        };

        div()
            .px(px(10.))
            .py(px(5.))
            .rounded(px(9.))
            .bg(bg)
            .border_1()
            .border_color(border)
            .shadow_md()
            .text_xs()
            .font_medium()
            .text_color(title_fg)
            .child(self.label.clone())
    }
}

pub fn action_tooltip(label: impl Into<SharedString>, cx: &mut App) -> AnyView {
    let label = label.into();
    cx.new(|_| ActionTooltip::new(label)).into()
}
