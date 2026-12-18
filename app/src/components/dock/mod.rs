use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::{Spring, spring};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AnyElement, BoxShadow, ElementId, InteractiveElement, black, linear_color_stop,
    linear_gradient, point, px, white,
};
use gpui_pages::prelude::*;

use crate::auth::AuthExt;
use crate::pages::layout::RootLayout;
use crate::ui::UiExt;

mod items;
mod motion;
mod settings_menu;
mod settings_profile;
mod settings_state;
mod settings_users;

pub use items::{NAV_ITEMS, NavItem, active_nav_index};
pub use motion::{
    DOCK_BALL_RADIUS, DOCK_BALL_SIZE, DOCK_EXPANDED_RADIUS, DOCK_EXPANDED_WIDTH, DOCK_HEIGHT,
    DOCK_PADDING, DockEntranceFrame, DockItemAnim, ICON_SIZE, ISLAND_RADIUS, ITEM_GAP, ITEM_RADIUS,
    ITEM_SIZE, ITEM_STRIDE, MORPH_CLOSE_MS, MORPH_OPEN_MS, SettingsView, TOTAL_ENTER_MS,
    VIEW_TRANSITION_MS, indicator_rect, island_target_size, sample_entrance, sample_island_morph,
    sample_view_transition,
};
pub use settings_state::DockSettingsState;

use items::{DockColors, render_divider, render_nav_group, render_settings_group};
use motion::ENTRANCE_SLOT_COUNT;
use settings_menu::render_settings_menu;
use settings_profile::{ProfileViewProps, render_settings_profile};
use settings_users::{
    UserFormViewProps, UsersListViewProps, render_settings_user_form, render_settings_users,
};

pub(crate) fn render_dock_overlay(
    active_path: &str,
    dock_epoch: u64,
    entered_at: Option<Instant>,
    dock_settings: &DockSettingsState,
    window: &mut Window,
    cx: &mut Context<RootLayout>,
) -> (Option<AnyElement>, AnyElement) {
    let (
        settings_open,
        settings_view,
        morph_changed_at,
        view_changed_at,
        view_direction,
        profile_props,
        users_props,
        user_form_props,
    ) = {
        let ds = dock_settings;
        let profile_props = ds.profile_form.as_ref().map(|f| ProfileViewProps {
            name_input: f.name_input.clone(),
            lastname_input: f.lastname_input.clone(),
            username_input: f.username_input.clone(),
            email_input: f.email_input.clone(),
            current_password_input: f.current_password_input.clone(),
            new_password_input: f.new_password_input.clone(),
            saving: f.saving,
        });
        let users_props = UsersListViewProps {
            loading: ds.users_loading,
            error: ds.users_error.clone(),
        };
        let user_form_props = ds.user_form.as_ref().map(|f| UserFormViewProps {
            editing_id: f.editing_id.clone(),
            name_input: f.name_input.clone(),
            lastname_input: f.lastname_input.clone(),
            username_input: f.username_input.clone(),
            email_input: f.email_input.clone(),
            password_input: f.password_input.clone(),
            role: f.role,
            is_active: f.is_active,
            saving: f.saving,
        });
        (
            ds.open,
            ds.view,
            ds.morph_changed_at,
            ds.view_changed_at,
            ds.view_direction,
            profile_props,
            users_props,
            user_form_props,
        )
    };

    let is_admin = cx.auth_user().is_some_and(|u| u.role == "admin");
    let viewport_h = f32::from(window.viewport_size().height);
    let (target_w, target_h, target_r) =
        island_target_size(settings_open, settings_view, is_admin, viewport_h);
    let (panel_w, panel_h, _) = island_target_size(true, settings_view, is_admin, viewport_h);

    let now = cx.background_executor().now();
    let reduce_motion = cx.reduce_motion();
    let elapsed_ms = if reduce_motion {
        TOTAL_ENTER_MS
    } else {
        entered_at
            .map(|start| now.saturating_duration_since(start).as_secs_f32() * 1000.0)
            .unwrap_or(TOTAL_ENTER_MS)
    };

    let morph_elapsed_ms = if reduce_motion {
        if settings_open {
            MORPH_OPEN_MS
        } else {
            MORPH_CLOSE_MS
        }
    } else {
        morph_changed_at
            .map(|start| now.saturating_duration_since(start).as_secs_f32() * 1000.0)
            .unwrap_or(if settings_open {
                MORPH_OPEN_MS
            } else {
                MORPH_CLOSE_MS
            })
    };

    let view_elapsed_ms = if reduce_motion {
        VIEW_TRANSITION_MS
    } else {
        view_changed_at
            .map(|start| now.saturating_duration_since(start).as_secs_f32() * 1000.0)
            .unwrap_or(VIEW_TRANSITION_MS)
    };

    let frame = sample_entrance(elapsed_ms, ENTRANCE_SLOT_COUNT);
    let morph = sample_island_morph(settings_open, morph_elapsed_ms);
    let view_anim = sample_view_transition(view_elapsed_ms, view_direction);
    if (!frame.finished || !morph.finished || !view_anim.finished) && !reduce_motion {
        window.request_animation_frame();
    }

    let morph_spring = Spring::new(Duration::from_millis(400))
        .with_damping(0.84)
        .with_epsilon(0.25);

    let (shell_w, shell_h, shell_r, scrim_alpha, dock_alpha, panel_alpha) = if !frame.finished {
        (frame.width, frame.height, frame.radius, 0.0, 1.0, 0.0)
    } else if reduce_motion {
        let open_f = if settings_open { 1.0 } else { 0.0 };
        (target_w, target_h, target_r, open_f, 1.0 - open_f, open_f)
    } else {
        let w: f32 = spring(
            ElementId::NamedInteger("bodoque-island-w".into(), dock_epoch),
            px(target_w),
            morph_spring,
            window,
            &mut *cx,
        )
        .into();
        let h: f32 = spring(
            ElementId::NamedInteger("bodoque-island-h".into(), dock_epoch),
            px(target_h),
            morph_spring,
            window,
            &mut *cx,
        )
        .into();
        let r: f32 = spring(
            ElementId::NamedInteger("bodoque-island-r".into(), dock_epoch),
            px(target_r),
            morph_spring,
            window,
            &mut *cx,
        )
        .into();
        (
            w.max(DOCK_BALL_SIZE),
            h.max(DOCK_HEIGHT),
            r.clamp(12.0, 36.0),
            morph.scrim_alpha,
            morph.dock_alpha,
            morph.panel_alpha,
        )
    };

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

    let on_open_settings = Rc::new(cx.listener(|layout, _, _, cx| {
        layout
            .dock_settings
            .open_menu(cx.background_executor().now());
        cx.notify();
    }));

    let nav_group = render_nav_group(
        active_nav_index(active_path),
        dock_epoch,
        &frame,
        &colors,
        window,
        &mut *cx,
    );
    let divider_el = render_divider(&frame, &colors);
    let utility_group = render_settings_group(&frame, &colors, on_open_settings);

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

    let dock_layer = (dock_alpha > 0.01).then(|| {
        div()
            .absolute()
            .bottom(px(-morph.dock_offset_y))
            .w(px(DOCK_EXPANDED_WIDTH))
            .h(px(DOCK_HEIGHT))
            .p(px(DOCK_PADDING))
            .flex()
            .flex_row()
            .items_center()
            .opacity(dock_alpha)
            .child(nav_group)
            .child(divider_el)
            .child(utility_group)
    });

    let panel_layer = (panel_alpha > 0.01).then(|| {
        let content = match settings_view {
            SettingsView::Menu => render_settings_menu(cx),
            SettingsView::Profile => match profile_props {
                Some(props) => render_settings_profile(props, window, cx),
                None => render_settings_menu(cx),
            },
            SettingsView::Users => render_settings_users(users_props, cx),
            SettingsView::UserForm => match user_form_props {
                Some(props) => render_settings_user_form(props, window, cx),
                None => render_settings_users(users_props, cx),
            },
        };

        div()
            .absolute()
            .bottom(px(-morph.panel_offset_y))
            .left(px(view_anim.offset_x))
            .w(px(panel_w))
            .h(px(panel_h))
            .opacity((panel_alpha * view_anim.opacity).clamp(0.0, 1.0))
            .child(content)
    });

    let glass_bg = if colors.is_dark {
        linear_gradient(
            180.0,
            linear_color_stop(
                colors
                    .surface
                    .opacity(if settings_open { 0.94 } else { 0.84 }),
                0.0,
            ),
            linear_color_stop(
                colors.bg.opacity(if settings_open { 0.97 } else { 0.92 }),
                1.0,
            ),
        )
    } else {
        linear_gradient(
            180.0,
            linear_color_stop(
                colors
                    .surface
                    .opacity(if settings_open { 0.96 } else { 0.90 }),
                0.0,
            ),
            linear_color_stop(
                colors
                    .surface
                    .opacity(if settings_open { 0.92 } else { 0.76 }),
                1.0,
            ),
        )
    };

    let glass_rim = if colors.is_dark {
        white().opacity(if settings_open { 0.12 } else { 0.09 })
    } else {
        colors
            .border
            .opacity(if settings_open { 0.72 } else { 0.55 })
    };

    let dock_shadows = if colors.is_dark {
        vec![
            BoxShadow {
                color: black().opacity(if settings_open { 0.72 } else { 0.65 }),
                offset: point(px(0.), px(if settings_open { 20. } else { 14. })),
                blur_radius: px(if settings_open { 48. } else { 32. }),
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
                color: black().opacity(if settings_open { 0.18 } else { 0.12 }),
                offset: point(px(0.), px(if settings_open { 18. } else { 12. })),
                blur_radius: px(if settings_open { 42. } else { 28. }),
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

    let scrim = (scrim_alpha > 0.01).then(|| {
        div()
            .id("bodoque-island-scrim-layer")
            .absolute()
            .inset_0()
            .bg(black().opacity(0.42 * scrim_alpha))
            .cursor_default()
            .on_click(cx.listener(|layout, _, _, cx| {
                layout.dock_settings.close(cx.background_executor().now());
                cx.notify();
            }))
            .into_any_element()
    });

    let island = div()
        .id("bodoque-dock-shell")
        .block_mouse_except_scroll()
        .relative()
        .top(px(frame.dock_offset_y))
        .w(px(shell_w))
        .h(px(shell_h))
        .rounded(px(shell_r))
        .bg(glass_bg)
        .border_1()
        .border_color(glass_rim)
        .shadow(dock_shadows)
        .opacity(frame.dock_opacity)
        .child(
            div()
                .relative()
                .size_full()
                .rounded(px(shell_r))
                .overflow_hidden()
                .flex()
                .flex_col()
                .items_center()
                .justify_end()
                .children(dot_el)
                .children(dock_layer)
                .children(panel_layer),
        )
        .into_any_element();

    (scrim, island)
}
