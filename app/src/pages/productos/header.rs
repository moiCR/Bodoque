use std::time::Duration;

use gpui_kit::base::{Transition, transition};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, Focusable as _, InteractiveElement, MouseButton, StatefulInteractiveElement as _, px,
    svg,
};
use gpui_pages::prelude::*;

use crate::components::field::FIELD_RADIUS;
use crate::components::icon_button::IconButton;
use crate::components::tooltip::action_tooltip;
use crate::ui::UiExt;

use super::ProductosPage;

pub(super) fn render_header(page: &ProductosPage, cx: &mut Context<ProductosPage>) -> AnyElement {
    let (title_fg, muted_fg) = {
        let theme = cx.theme();
        (
            if theme.mode.is_dark() {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted_foreground,
        )
    };

    let count_text = if page.refreshing && page.products.is_empty() {
        "Actualizando catálogo...".to_string()
    } else {
        let n = page.products.len();
        if n == 1 {
            "1 producto".to_string()
        } else {
            format!("{n} productos")
        }
    };

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(30.))
                        .line_height(px(36.))
                        .font_bold()
                        .text_color(title_fg)
                        .child("Productos"),
                )
                .child(div().text_xs().text_color(muted_fg).child(count_text)),
        )
        .child(
            IconButton::new("productos-new-btn", "icons/plus.svg")
                .primary()
                .size(px(40.))
                .icon_size(px(17.))
                .pill()
                .tooltip("Nuevo producto")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_create_form(window, cx);
                })),
        )
        .into_any_element()
}

pub(super) fn render_controls(
    page: &ProductosPage,
    has_query: bool,
    window: &mut Window,
    cx: &mut Context<ProductosPage>,
) -> AnyElement {
    let (is_dark, surface, muted_fg, border, ring, accent, primary, primary_border) = {
        let theme = cx.theme();
        let ui = cx.ui();
        let mode = theme.mode;
        (
            mode.is_dark(),
            theme.popover,
            theme.muted_foreground,
            theme.border,
            theme.ring,
            theme.accent,
            theme.primary,
            ui.primary_border(mode),
        )
    };

    let card_bg = surface.opacity(if is_dark { 0.42 } else { 0.85 });
    let card_hover_bg = surface.opacity(if is_dark { 0.72 } else { 1.0 });
    let card_border = border.opacity(if is_dark { 0.72 } else { 0.85 });

    let search_bar_el: AnyElement = if let Some(state) = page.search_input.clone() {
        let focus_handle = state.read(cx).focus_handle(cx);
        let is_focused = focus_handle.is_focused(window);
        let policy = Transition::new(Duration::from_millis(180));
        let s_border = transition(
            "productos-search-border",
            if is_focused { ring } else { card_border },
            policy.clone(),
            window,
            &mut *cx,
        );
        let s_bg = transition(
            "productos-search-bg",
            if is_focused { card_hover_bg } else { card_bg },
            policy.clone(),
            window,
            &mut *cx,
        );
        let s_icon = transition(
            "productos-search-icon",
            if is_focused { accent } else { muted_fg },
            policy,
            window,
            &mut *cx,
        );

        div()
            .id("productos-search-box")
            .flex_1()
            .h(px(46.))
            .rounded(px(FIELD_RADIUS))
            .px(px(14.))
            .bg(s_bg)
            .border_1()
            .border_color(s_border)
            .cursor_text()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                focus_handle.focus(window, cx);
            })
            .child(
                svg()
                    .path("icons/search.svg")
                    .size(px(16.))
                    .text_color(s_icon),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&state).appearance(false).p_0()),
            )
            .when(has_query, |el| {
                el.child(
                    IconButton::new("productos-search-clear", "icons/close.svg")
                        .ghost()
                        .size(px(26.))
                        .icon_size(px(13.))
                        .rounded(px(8.))
                        .tooltip("Limpiar búsqueda")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.clear_search(window, cx);
                        })),
                )
            })
            .into_any_element()
    } else {
        div().flex_1().h(px(46.)).into_any_element()
    };

    let filter_bg = if page.include_inactive {
        primary.opacity(if is_dark { 0.30 } else { 0.14 })
    } else {
        card_bg
    };
    let filter_border = if page.include_inactive {
        primary_border
            .unwrap_or(primary)
            .opacity(if is_dark { 0.55 } else { 0.35 })
    } else {
        card_border
    };
    let filter_fg = if page.include_inactive {
        if is_dark { accent } else { primary }
    } else {
        muted_fg
    };
    let inactive_tooltip = if page.include_inactive {
        "Ocultar productos inactivos"
    } else {
        "Mostrar productos inactivos"
    };

    div()
        .mt(px(18.))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .child(search_bar_el)
        .child(
            div()
                .id("productos-toggle-inactive")
                .h(px(46.))
                .px(px(16.))
                .rounded(px(FIELD_RADIUS))
                .bg(filter_bg)
                .border_1()
                .border_color(filter_border)
                .hover(move |s| s.bg(card_hover_bg))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_medium()
                .text_color(filter_fg)
                .tooltip(move |_, cx| action_tooltip(inactive_tooltip, cx))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.include_inactive = !this.include_inactive;
                    this.sync_visible_products(cx);
                }))
                .child("Inactivos"),
        )
        .child(
            IconButton::new("productos-refresh-btn", "icons/rotate-ccw.svg")
                .secondary()
                .size(px(46.))
                .icon_size(px(16.))
                .rounded(px(FIELD_RADIUS))
                .active(page.refreshing)
                .disabled(page.refreshing)
                .tooltip(if page.refreshing {
                    "Actualizando catálogo..."
                } else {
                    "Actualizar catálogo"
                })
                .on_click(cx.listener(|this, _, window, cx| {
                    this.refresh_from_backend(window, cx);
                })),
        )
        .into_any_element()
}
