use std::time::{Duration, Instant};

use gpui_kit::base::{Spring, Transition, spring, transition};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    ElementId, InteractiveElement, SpringConfig, SpringState, StatefulInteractiveElement as _, px,
    svg,
};
use gpui_pages::prelude::*;

use crate::auth::AuthExt;
use crate::ui::UiExt;

pub const DOCK_WIDTH: f32 = 52.0;
pub const DOCK_BALL_SIZE: f32 = 52.0;
pub const DOCK_PADDING: f32 = 6.0;
pub const DOCK_RADIUS: f32 = 26.0;
pub const ITEM_SIZE: f32 = 40.0;
pub const ITEM_GAP: f32 = 6.0;
pub const ITEM_STRIDE: f32 = ITEM_SIZE + ITEM_GAP;
pub const ICON_SIZE: f32 = 18.0;
pub const DIVIDER_BLOCK_HEIGHT: f32 = 17.0;

const NAV_COUNT: usize = 3;
const UTILITY_COUNT: usize = 2;
const ENTRANCE_SLOT_COUNT: usize = NAV_COUNT + 1 + UTILITY_COUNT;
const NAV_CONTAINER_HEIGHT: f32 =
    NAV_COUNT as f32 * ITEM_SIZE + (NAV_COUNT - 1) as f32 * ITEM_GAP;
const UTILITY_CONTAINER_HEIGHT: f32 =
    UTILITY_COUNT as f32 * ITEM_SIZE + (UTILITY_COUNT - 1) as f32 * ITEM_GAP;
pub const DOCK_EXPANDED_HEIGHT: f32 =
    DOCK_PADDING * 2.0 + NAV_CONTAINER_HEIGHT + DIVIDER_BLOCK_HEIGHT + UTILITY_CONTAINER_HEIGHT;

pub const TOTAL_ENTER_MS: f32 = 820.0;
const BALL_POP_MS: f32 = 180.0;
const EXPAND_START_MS: f32 = 140.0;
const STAGGER_START_MS: f32 = 220.0;
const STAGGER_STEP_MS: f32 = 52.0;
const ITEM_FADE_MS: f32 = 240.0;

#[derive(Clone, Copy)]
pub struct NavItem {
    pub label: &'static str,
    pub route: &'static str,
    pub icon: &'static str,
}

pub const NAV_ITEMS: [NavItem; NAV_COUNT] = [
    NavItem {
        label: "Inicio",
        route: "/",
        icon: "icons/dashboard.svg",
    },
    NavItem {
        label: "Clientes",
        route: "/clientes",
        icon: "icons/user.svg",
    },
    NavItem {
        label: "Productos",
        route: "/productos",
        icon: "icons/package.svg",
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockItemAnim {
    pub opacity: f32,
    pub offset_y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DockEntranceFrame {
    pub width: f32,
    pub height: f32,
    pub dock_opacity: f32,
    pub dot_opacity: f32,
    pub indicator_opacity: f32,
    pub items: Vec<DockItemAnim>,
    pub finished: bool,
}

pub fn active_nav_index(path: &str) -> usize {
    if path == "/clientes" || path.starts_with("/clientes/") {
        1
    } else if path == "/productos" || path.starts_with("/productos/") {
        2
    } else {
        0
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.25;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

pub fn sample_entrance(elapsed_ms: f32, item_count: usize) -> DockEntranceFrame {
    let elapsed_ms = elapsed_ms.max(0.0);
    let finished = elapsed_ms >= TOTAL_ENTER_MS;

    let pop_t = (elapsed_ms / BALL_POP_MS).clamp(0.0, 1.0);
    let pop_eased = ease_out_back(pop_t);
    let width = if finished {
        DOCK_WIDTH
    } else {
        (24.0 + (DOCK_BALL_SIZE - 24.0) * pop_eased).max(20.0)
    };

    let dock_opacity = ease_out_cubic((elapsed_ms / 140.0).clamp(0.0, 1.0));

    let dot_opacity = if elapsed_ms < 120.0 {
        ease_out_cubic((elapsed_ms / 120.0).clamp(0.0, 1.0))
    } else if elapsed_ms < 140.0 {
        1.0
    } else if elapsed_ms < 250.0 {
        1.0 - ease_out_cubic(((elapsed_ms - 140.0) / 110.0).clamp(0.0, 1.0))
    } else {
        0.0
    };

    let height = if finished {
        DOCK_EXPANDED_HEIGHT
    } else if elapsed_ms < EXPAND_START_MS {
        width
    } else {
        let spring_dt = (elapsed_ms - EXPAND_START_MS) / 1000.0;
        let expand_progress = SpringConfig::new(280.0, 26.0, 1.0)
            .step(
                SpringState {
                    position: 0.0,
                    velocity: 0.0,
                },
                1.0,
                spring_dt,
            )
            .position;
        (DOCK_BALL_SIZE + (DOCK_EXPANDED_HEIGHT - DOCK_BALL_SIZE) * expand_progress).max(width)
    };

    let mut items = Vec::with_capacity(item_count);
    for i in 0..item_count {
        let start = STAGGER_START_MS + i as f32 * STAGGER_STEP_MS;
        let t = if finished {
            1.0
        } else {
            ((elapsed_ms - start) / ITEM_FADE_MS).clamp(0.0, 1.0)
        };
        let eased = ease_out_cubic(t);
        items.push(DockItemAnim {
            opacity: eased,
            offset_y: 6.0 * (1.0 - eased),
        });
    }

    let indicator_opacity = if finished {
        1.0
    } else {
        ease_out_cubic(((elapsed_ms - STAGGER_START_MS) / 260.0).clamp(0.0, 1.0))
    };

    DockEntranceFrame {
        width,
        height,
        dock_opacity,
        dot_opacity,
        indicator_opacity,
        items,
        finished,
    }
}

pub fn indicator_rect(current_y: f32, target_y: f32) -> (f32, f32, f32, f32) {
    let delta = (target_y - current_y).abs();
    let stretch = (delta * 0.12).min(6.0);
    let squeeze = (stretch * 0.25).min(1.5);
    let left = squeeze * 0.5;
    let top = current_y - stretch * 0.5;
    let width = ITEM_SIZE - squeeze;
    let height = ITEM_SIZE + stretch;
    (left, top, width, height)
}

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

    let (
        is_dark,
        surface,
        border,
        muted_fg,
        primary,
        primary_fg,
        primary_border,
        hover_bg,
        danger,
    ) = {
        let theme = cx.theme();
        let ui = cx.ui();
        let mode = theme.mode;
        (
            mode.is_dark(),
            theme.popover,
            theme.border,
            theme.muted_foreground,
            theme.primary,
            theme.primary_foreground,
            ui.primary_border(mode),
            ui.surface_hover(mode).unwrap_or(theme.secondary_hover),
            theme.danger,
        )
    };

    let active_idx = active_nav_index(active_path);
    let target_y = px(active_idx as f32 * ITEM_STRIDE);
    let indicator_y: f32 = spring(
        ElementId::NamedInteger("bodoque-dock-indicator".into(), dock_epoch),
        target_y,
        Spring::new(Duration::from_millis(320))
            .with_damping(0.80)
            .with_epsilon(0.05),
        window,
        cx,
    )
    .into();
    let target_y_f32: f32 = target_y.into();
    let (ind_left, ind_top, ind_w, ind_h) = indicator_rect(indicator_y, target_y_f32);

    let mut nav_container = div()
        .relative()
        .w(px(ITEM_SIZE))
        .h(px(NAV_CONTAINER_HEIGHT))
        .flex()
        .flex_col()
        .gap(px(ITEM_GAP))
        .child(
            div()
                .absolute()
                .left(px(ind_left))
                .top(px(ind_top))
                .w(px(ind_w))
                .h(px(ind_h))
                .rounded_full()
                .bg(primary)
                .when_some(primary_border, |el, color| el.border_1().border_color(color))
                .opacity(frame.indicator_opacity),
        );

    for (i, item) in NAV_ITEMS.iter().enumerate() {
        let is_active = i == active_idx;
        let item_anim = frame.items[i];
        let target_fg = if is_active { primary_fg } else { muted_fg };
        let icon_fg = transition(
            ElementId::NamedInteger("bodoque-dock-nav-fg".into(), i as u64),
            target_fg,
            Transition::new(Duration::from_millis(200)),
            window,
            cx,
        );
        let route = item.route;
        let label = item.label;

        nav_container = nav_container.child(
            div()
                .id(("dock-nav", i))
                .relative()
                .top(px(item_anim.offset_y))
                .size(px(ITEM_SIZE))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .opacity(item_anim.opacity)
                .when(!is_active, |el| el.hover(move |s| s.bg(hover_bg)))
                .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
                .on_click(move |_, window, cx| {
                    if let Some(manager) = router(window, cx) {
                        manager.update(cx, |m, cx| {
                            let _ = m.navigate(route, cx);
                        });
                    }
                })
                .child(
                    svg()
                        .path(item.icon)
                        .size(px(ICON_SIZE))
                        .text_color(icon_fg),
                ),
        );
    }

    let divider_anim = frame.items[NAV_COUNT];
    let divider_el = div()
        .relative()
        .top(px(divider_anim.offset_y))
        .h(px(DIVIDER_BLOCK_HEIGHT))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .opacity(divider_anim.opacity)
        .child(div().w(px(22.)).h(px(1.)).bg(border));

    let theme_anim = frame.items[NAV_COUNT + 1];
    let theme_icon = if is_dark {
        "icons/sun.svg"
    } else {
        "icons/moon.svg"
    };
    let theme_label = if is_dark {
        "Tema claro"
    } else {
        "Tema oscuro"
    };

    let theme_btn = div()
        .id("dock-theme-toggle")
        .relative()
        .top(px(theme_anim.offset_y))
        .size(px(ITEM_SIZE))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .opacity(theme_anim.opacity)
        .hover(move |s| s.bg(hover_bg))
        .tooltip(move |window, cx| Tooltip::new(theme_label).build(window, cx))
        .on_click(|_, _, cx| {
            cx.toggle_theme_mode();
        })
        .child(
            svg()
                .path(theme_icon)
                .size(px(ICON_SIZE))
                .text_color(muted_fg),
        );

    let logout_anim = frame.items[NAV_COUNT + 2];
    let logout_btn = div()
        .id("dock-logout")
        .relative()
        .top(px(logout_anim.offset_y))
        .size(px(ITEM_SIZE))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .opacity(logout_anim.opacity)
        .hover(move |s| s.bg(danger.opacity(0.14)))
        .tooltip(|window, cx| Tooltip::new("Cerrar sesión").build(window, cx))
        .on_click(|_, window, cx| {
            cx.logout();
            if let Some(manager) = router(window, cx) {
                manager.update(cx, |m, cx| {
                    let _ = m.replace("/login", cx);
                });
            }
        })
        .child(
            svg()
                .path("icons/log-out.svg")
                .size(px(ICON_SIZE))
                .text_color(muted_fg),
        );

    let utility_container = div()
        .w(px(ITEM_SIZE))
        .h(px(UTILITY_CONTAINER_HEIGHT))
        .flex()
        .flex_col()
        .gap(px(ITEM_GAP))
        .child(theme_btn)
        .child(logout_btn);

    let dot_el = (frame.dot_opacity > 0.001).then(|| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .opacity(frame.dot_opacity)
            .child(div().size(px(10.)).rounded_full().bg(primary))
    });

    div()
        .relative()
        .overflow_hidden()
        .w(px(frame.width))
        .h(px(frame.height))
        .rounded(px(DOCK_RADIUS))
        .bg(surface)
        .border_1()
        .border_color(border)
        .opacity(frame.dock_opacity)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .children(dot_el)
        .child(
            div()
                .w(px(DOCK_WIDTH))
                .h(px(DOCK_EXPANDED_HEIGHT))
                .flex_shrink_0()
                .p(px(DOCK_PADDING))
                .flex()
                .flex_col()
                .items_center()
                .child(nav_container)
                .child(divider_el)
                .child(utility_container),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_nav_index_matches_routes() {
        assert_eq!(active_nav_index("/"), 0);
        assert_eq!(active_nav_index("/clientes"), 1);
        assert_eq!(active_nav_index("/clientes/42"), 1);
        assert_eq!(active_nav_index("/productos"), 2);
        assert_eq!(active_nav_index("/productos/abc"), 2);
        assert_eq!(active_nav_index("/desconocido"), 0);
    }

    #[test]
    fn entrance_starts_as_ball_and_settles_to_full_dock() {
        let t0 = sample_entrance(0.0, ENTRANCE_SLOT_COUNT);
        assert!(!t0.finished);
        assert!((t0.width - t0.height).abs() < 1e-4);
        assert!(t0.width < DOCK_WIDTH);
        assert_eq!(t0.items.len(), ENTRANCE_SLOT_COUNT);
        assert!(t0.items.iter().all(|item| item.opacity == 0.0));

        let t120 = sample_entrance(120.0, ENTRANCE_SLOT_COUNT);
        assert!(!t120.finished);
        assert!((t120.width - t120.height).abs() < 1e-4);
        assert!(t120.dot_opacity > 0.9);

        let t400 = sample_entrance(400.0, ENTRANCE_SLOT_COUNT);
        assert!(!t400.finished);
        assert!(t400.height > DOCK_BALL_SIZE);
        assert!(t400.height <= DOCK_EXPANDED_HEIGHT + 12.0);
        assert!(t400.items[0].opacity > t400.items[5].opacity);

        let end = sample_entrance(TOTAL_ENTER_MS, ENTRANCE_SLOT_COUNT);
        assert!(end.finished);
        assert_eq!(end.width, DOCK_WIDTH);
        assert_eq!(end.height, DOCK_EXPANDED_HEIGHT);
        assert_eq!(end.dock_opacity, 1.0);
        assert_eq!(end.dot_opacity, 0.0);
        assert_eq!(end.indicator_opacity, 1.0);
        assert!(
            end.items
                .iter()
                .all(|item| item.opacity == 1.0 && item.offset_y == 0.0)
        );
    }

    #[test]
    fn indicator_rect_stretches_in_motion_and_is_exact_at_rest() {
        let rest = indicator_rect(46.0, 46.0);
        assert_eq!(rest, (0.0, 46.0, ITEM_SIZE, ITEM_SIZE));

        let (left, top, width, height) = indicator_rect(10.0, 92.0);
        assert!(height > ITEM_SIZE);
        assert!(width < ITEM_SIZE);
        assert!(left > 0.0);
        assert!(top < 10.0);
    }
}
