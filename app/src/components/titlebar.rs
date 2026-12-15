use gpui_kit::component::{ActiveTheme as _, StyledExt as _, window_corner_radii};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, WindowControlArea, div, px, svg,
};

use crate::ui::UiExt;

#[derive(IntoElement)]
pub struct AppTitlebar {
    title: SharedString,
}

impl AppTitlebar {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

impl RenderOnce for AppTitlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (bg, title_fg, muted_fg, danger, danger_fg, surface_hover) = {
            let theme = cx.theme();
            let mode = theme.mode;
            let is_dark = mode.is_dark();
            (
                theme.background,
                if is_dark {
                    theme.primary_foreground
                } else {
                    theme.foreground
                },
                theme.muted_foreground,
                theme.danger,
                theme.danger_foreground,
                cx.ui().surface_hover(mode).unwrap_or(theme.muted),
            )
        };

        let radii = window_corner_radii(window, cx);
        let left_pad = if cfg!(target_os = "macos") {
            px(80.)
        } else {
            px(16.)
        };

        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .h(px(44.))
            .w_full()
            .flex_shrink_0()
            .rounded_tl(radii.top_left)
            .rounded_tr(radii.top_right)
            .bg(bg)
            .child(
                div()
                    .id("app-titlebar-drag")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .pl(left_pad)
                    .pr(px(12.))
                    .window_control_area(WindowControlArea::Drag)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .font_medium()
                            .text_color(muted_fg)
                            .truncate()
                            .child(self.title),
                    ),
            )
            .when(!cfg!(target_os = "macos"), |el| {
                el.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .h_full()
                        .flex_shrink_0()
                        .child(
                            div()
                                .id("titlebar-min")
                                .group("titlebar-min")
                                .window_control_area(WindowControlArea::Min)
                                .when(cfg!(target_os = "linux"), |btn| {
                                    btn.on_click(|_, window, _| window.minimize_window())
                                })
                                .w(px(48.))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(move |s| s.bg(surface_hover))
                                .child(
                                    svg()
                                        .path("icons/minus.svg")
                                        .size(px(16.))
                                        .text_color(muted_fg)
                                        .group_hover("titlebar-min", move |s| {
                                            s.text_color(title_fg)
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .id("titlebar-max")
                                .group("titlebar-max")
                                .window_control_area(WindowControlArea::Max)
                                .when(cfg!(target_os = "linux"), |btn| {
                                    btn.on_click(|_, window, _| window.zoom_window())
                                })
                                .w(px(48.))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(move |s| s.bg(surface_hover))
                                .child(
                                    svg()
                                        .path("icons/square.svg")
                                        .size(px(14.))
                                        .text_color(muted_fg)
                                        .group_hover("titlebar-max", move |s| {
                                            s.text_color(title_fg)
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .id("titlebar-close")
                                .group("titlebar-close")
                                .window_control_area(WindowControlArea::Close)
                                .when(cfg!(target_os = "linux"), |btn| {
                                    btn.on_click(|_, window, _| window.remove_window())
                                })
                                .w(px(48.))
                                .h_full()
                                .rounded_tr(radii.top_right)
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(move |s| s.bg(danger))
                                .child(
                                    svg()
                                        .path("icons/close.svg")
                                        .size(px(16.))
                                        .text_color(muted_fg)
                                        .group_hover("titlebar-close", move |s| {
                                            s.text_color(danger_fg)
                                        }),
                                ),
                        ),
                )
            })
    }
}
