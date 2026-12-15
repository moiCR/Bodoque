use std::time::Instant;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    BoxShadow, InteractiveElement, black, linear_color_stop, linear_gradient, point, px, white,
};
use gpui_pages::prelude::*;

use crate::ui::UiExt;

mod items;
mod motion;

pub use items::{NAV_ITEMS, NavItem, active_nav_index};
pub use motion::{
    DOCK_BALL_RADIUS, DOCK_BALL_SIZE, DOCK_EXPANDED_RADIUS, DOCK_EXPANDED_WIDTH, DOCK_HEIGHT,
    DOCK_PADDING, DockEntranceFrame, DockItemAnim, ICON_SIZE, ITEM_GAP, ITEM_RADIUS, ITEM_SIZE,
    ITEM_STRIDE, TOTAL_ENTER_MS, indicator_rect, sample_entrance,
};

use items::{DockColors, render_divider, render_nav_group, render_settings_group};
use motion::ENTRANCE_SLOT_COUNT;

pub fn render_dock(
    active_path: &str,
    dock_epoch: u64,
    entered_at: Option<Instant>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let reduce_motion = cx.reduce_motion();
    let elapsed_ms = if reduce_motion {
        TOTAL_ENTER_MS
    } else {
        entered_at
            .map(|start| {
                cx.background_executor()
                    .now()
                    .saturating_duration_since(start)
                    .as_secs_f32()
                    * 1000.0
            })
            .unwrap_or(TOTAL_ENTER_MS)
    };

    let frame = sample_entrance(elapsed_ms, ENTRANCE_SLOT_COUNT);
    if !frame.finished && !reduce_motion {
        window.request_animation_frame();
    }

    let colors = {
        let theme = cx.theme();
        let ui = cx.ui();
        let mode = theme.mode;
        let is_dark = mode.is_dark();
        DockColors {
            is_dark,
            bg: theme.background,
            surface: theme.popover,
            border: theme.border,
            muted_fg: theme.muted_foreground,
            primary: theme.primary,
            primary_fg: theme.primary_foreground,
            primary_border: ui.primary_border(mode),
            item_hover_bg: if is_dark {
                white().opacity(0.07)
            } else {
                black().opacity(0.05)
            },
        }
    };

    let active_idx = active_nav_index(active_path);
    let nav_group = render_nav_group(active_idx, dock_epoch, &frame, &colors, window, cx);
    let divider_el = render_divider(&frame, &colors);
    let utility_group = render_settings_group(&frame, &colors);

    let dot_el = (frame.dot_opacity > 0.001).then(|| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .opacity(frame.dot_opacity)
            .child(div().size(px(10.)).rounded_full().bg(colors.primary))
    });

    let glass_bg = if colors.is_dark {
        linear_gradient(
            180.0,
            linear_color_stop(colors.surface.opacity(0.84), 0.0),
            linear_color_stop(colors.bg.opacity(0.92), 1.0),
        )
    } else {
        linear_gradient(
            180.0,
            linear_color_stop(colors.surface.opacity(0.90), 0.0),
            linear_color_stop(colors.surface.opacity(0.76), 1.0),
        )
    };

    let glass_rim = if colors.is_dark {
        white().opacity(0.09)
    } else {
        colors.border.opacity(0.55)
    };

    let dock_shadows = if colors.is_dark {
        vec![
            BoxShadow {
                color: black().opacity(0.65),
                offset: point(px(0.), px(14.)),
                blur_radius: px(32.),
                spread_radius: px(-2.),
                inset: false,
            },
            BoxShadow {
                color: black().opacity(0.35),
                offset: point(px(0.), px(2.)),
                blur_radius: px(10.),
                spread_radius: px(0.),
                inset: false,
            },
            BoxShadow {
                color: white().opacity(0.11),
                offset: point(px(0.), px(1.)),
                blur_radius: px(2.),
                spread_radius: px(0.),
                inset: true,
            },
        ]
    } else {
        vec![
            BoxShadow {
                color: black().opacity(0.12),
                offset: point(px(0.), px(12.)),
                blur_radius: px(28.),
                spread_radius: px(-2.),
                inset: false,
            },
            BoxShadow {
                color: black().opacity(0.05),
                offset: point(px(0.), px(2.)),
                blur_radius: px(8.),
                spread_radius: px(0.),
                inset: false,
            },
            BoxShadow {
                color: white().opacity(0.85),
                offset: point(px(0.), px(1.)),
                blur_radius: px(2.),
                spread_radius: px(0.),
                inset: true,
            },
        ]
    };

    div()
        .id("bodoque-dock-shell")
        .block_mouse_except_scroll()
        .relative()
        .top(px(frame.dock_offset_y))
        .w(px(frame.width))
        .h(px(frame.height))
        .rounded(px(frame.radius))
        .bg(glass_bg)
        .border_1()
        .border_color(glass_rim)
        .shadow(dock_shadows)
        .opacity(frame.dock_opacity)
        .child(
            div()
                .relative()
                .size_full()
                .rounded(px(frame.radius))
                .overflow_hidden()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .children(dot_el)
                .child(
                    div()
                        .w(px(DOCK_EXPANDED_WIDTH))
                        .h(px(DOCK_HEIGHT))
                        .flex_shrink_0()
                        .p(px(DOCK_PADDING))
                        .flex()
                        .flex_row()
                        .items_center()
                        .child(nav_group)
                        .child(divider_el)
                        .child(utility_group),
                ),
        )
}
