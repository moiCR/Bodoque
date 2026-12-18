use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Spring, Transition, spring, transition};
use gpui_kit::{
    AnyElement, BoxShadow, ClickEvent, ElementId, Hsla, InteractiveElement,
    StatefulInteractiveElement as _, point, px, svg, white,
};
use gpui_pages::prelude::*;

use crate::components::tooltip::action_tooltip;

use super::motion::{
    DIVIDER_BLOCK_WIDTH, DockEntranceFrame, ICON_SIZE, ITEM_GAP, ITEM_RADIUS, ITEM_SIZE,
    ITEM_STRIDE, NAV_CONTAINER_WIDTH, NAV_COUNT, UTILITY_CONTAINER_WIDTH, indicator_rect,
};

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
        icon: "icons/house.svg",
    },
    NavItem {
        label: "Clientes",
        route: "/clientes",
        icon: "icons/user.svg",
    },
    NavItem {
        label: "Facturas",
        route: "/facturas",
        icon: "icons/file-text.svg",
    },
    NavItem {
        label: "Productos",
        route: "/productos",
        icon: "icons/package.svg",
    },
];

pub fn active_nav_index(path: &str) -> usize {
    if path == "/clientes" || path.starts_with("/clientes/") {
        1
    } else if path == "/facturas" || path.starts_with("/facturas/") {
        2
    } else if path == "/productos" || path.starts_with("/productos/") {
        3
    } else {
        0
    }
}

pub(super) struct DockColors {
    pub(super) is_dark: bool,
    pub(super) bg: Hsla,
    pub(super) surface: Hsla,
    pub(super) border: Hsla,
    pub(super) muted_fg: Hsla,
    pub(super) primary: Hsla,
    pub(super) primary_fg: Hsla,
    pub(super) primary_border: Option<Hsla>,
    pub(super) item_hover_bg: Hsla,
}

pub(super) fn render_nav_group(
    active_idx: usize,
    dock_epoch: u64,
    frame: &DockEntranceFrame,
    colors: &DockColors,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let target_x = px(active_idx as f32 * ITEM_STRIDE);
    let indicator_x: f32 = spring(
        ElementId::NamedInteger("bodoque-dock-indicator".into(), dock_epoch),
        target_x,
        Spring::new(Duration::from_millis(320))
            .with_damping(0.80)
            .with_epsilon(0.05),
        window,
        cx,
    )
    .into();
    let target_x_f32: f32 = target_x.into();
    let (ind_left, ind_top, ind_w, ind_h) = indicator_rect(indicator_x, target_x_f32);

    let indicator_fill = if colors.is_dark {
        colors.primary.opacity(0.90)
    } else {
        colors.primary
    };
    let indicator_shadows = vec![
        BoxShadow {
            color: colors
                .primary
                .opacity(if colors.is_dark { 0.35 } else { 0.22 }),
            offset: point(px(0.), px(2.)),
            blur_radius: px(12.),
            spread_radius: px(0.),
            inset: false,
        },
        BoxShadow {
            color: white().opacity(0.16),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
            inset: true,
        },
    ];

    let mut nav_container = div()
        .relative()
        .w(px(NAV_CONTAINER_WIDTH))
        .h(px(ITEM_SIZE))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(ITEM_GAP))
        .child(
            div()
                .absolute()
                .left(px(ind_left))
                .top(px(ind_top))
                .w(px(ind_w))
                .h(px(ind_h))
                .rounded(px(ITEM_RADIUS))
                .bg(indicator_fill)
                .when_some(colors.primary_border, |el, color| {
                    el.border_1().border_color(color.opacity(if colors.is_dark {
                        0.45
                    } else {
                        0.20
                    }))
                })
                .shadow(indicator_shadows)
                .opacity(frame.indicator_opacity),
        );

    let item_hover_bg = colors.item_hover_bg;
    for (i, item) in NAV_ITEMS.iter().enumerate() {
        let is_active = i == active_idx;
        let item_anim = frame.items[i];
        let target_fg = if is_active {
            colors.primary_fg
        } else {
            colors.muted_fg
        };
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
                .rounded(px(ITEM_RADIUS))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .opacity(item_anim.opacity)
                .when(!is_active, |el| el.hover(move |s| s.bg(item_hover_bg)))
                .tooltip(move |_, cx| action_tooltip(label, cx))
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

    nav_container.into_any_element()
}

pub(super) fn render_divider(frame: &DockEntranceFrame, colors: &DockColors) -> AnyElement {
    let divider_anim = frame.items[NAV_COUNT];
    div()
        .relative()
        .top(px(divider_anim.offset_y))
        .w(px(DIVIDER_BLOCK_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .opacity(divider_anim.opacity)
        .child(div().w(px(1.)).h(px(20.)).bg(colors.border.opacity(0.45)))
        .into_any_element()
}

pub type SettingsClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

pub(super) fn render_settings_group(
    frame: &DockEntranceFrame,
    colors: &DockColors,
    on_open_settings: SettingsClickHandler,
) -> AnyElement {
    let settings_anim = frame.items[NAV_COUNT + 1];
    let item_hover_bg = colors.item_hover_bg;

    let settings_btn = div()
        .id("dock-settings")
        .relative()
        .top(px(settings_anim.offset_y))
        .size(px(ITEM_SIZE))
        .rounded(px(ITEM_RADIUS))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .opacity(settings_anim.opacity)
        .hover(move |s| s.bg(item_hover_bg))
        .tooltip(|_, cx| action_tooltip("Ajustes", cx))
        .on_click(move |event, window, cx| {
            on_open_settings(event, window, cx);
        })
        .child(
            svg()
                .path("icons/settings.svg")
                .size(px(ICON_SIZE))
                .text_color(colors.muted_fg),
        );

    div()
        .w(px(UTILITY_CONTAINER_WIDTH))
        .h(px(ITEM_SIZE))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(ITEM_GAP))
        .child(settings_btn)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_nav_index_matches_routes() {
        assert_eq!(active_nav_index("/"), 0);
        assert_eq!(active_nav_index("/clientes"), 1);
        assert_eq!(active_nav_index("/clientes/42"), 1);
        assert_eq!(active_nav_index("/facturas"), 2);
        assert_eq!(active_nav_index("/facturas/abc"), 2);
        assert_eq!(active_nav_index("/productos"), 3);
        assert_eq!(active_nav_index("/productos/abc"), 3);
        assert_eq!(active_nav_index("/desconocido"), 0);
    }
}
