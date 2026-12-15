use std::time::Duration;

use gpui_kit::base::{Transition, transition};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, Focusable as _, InteractiveElement, MouseButton, StatefulInteractiveElement as _,
    black, px, svg, white,
};
use gpui_pages::prelude::*;

use crate::components::field::FIELD_RADIUS;
use crate::ui::UiExt;

use super::ClientesPage;

pub(super) fn render_header(page: &ClientesPage, cx: &mut Context<ClientesPage>) -> AnyElement {
    let (is_dark, title_fg, muted_fg, primary, primary_fg, primary_border, primary_hover) = {
        let theme = cx.theme();
        let ui = cx.ui();
        let mode = theme.mode;
        let is_dark = mode.is_dark();
        (
            is_dark,
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted_foreground,
            theme.primary,
            theme.primary_foreground,
            ui.primary_border(mode),
            theme.primary_hover,
        )
    };

    let count_text = if page.loading && page.customers.is_empty() {
        "Cargando clientes...".to_string()
    } else {
        let n = page.customers.len();
        if n == 1 {
            "1 cliente".to_string()
        } else {
            format!("{n} clientes")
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
                        .child("Clientes"),
                )
                .child(div().text_xs().text_color(muted_fg).child(count_text)),
        )
        .child(
            div()
                .id("clientes-new-btn")
                .h(px(40.))
                .px(px(14.))
                .rounded(px(12.))
                .bg(primary)
                .when_some(primary_border, |el, color| {
                    el.border_1()
                        .border_color(color.opacity(if is_dark { 0.45 } else { 0.20 }))
                })
                .hover(move |s| s.bg(primary_hover))
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(7.))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_create_form(window, cx);
                }))
                .child(
                    svg()
                        .path("icons/plus.svg")
                        .size(px(15.))
                        .text_color(primary_fg),
                )
                .child(
                    div()
                        .text_sm()
                        .font_medium()
                        .text_color(primary_fg)
                        .child("Nuevo cliente"),
                ),
        )
        .into_any_element()
}

pub(super) fn render_controls(
    page: &ClientesPage,
    has_query: bool,
    window: &mut Window,
    cx: &mut Context<ClientesPage>,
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

    let hover_bg = if is_dark {
        white().opacity(0.05)
    } else {
        black().opacity(0.03)
    };
    let card_bg = surface.opacity(if is_dark { 0.42 } else { 0.85 });
    let card_hover_bg = surface.opacity(if is_dark { 0.72 } else { 1.0 });
    let card_border = border.opacity(if is_dark { 0.72 } else { 0.85 });

    let search_bar_el: AnyElement = if let Some(state) = page.search_input.clone() {
        let focus_handle = state.read(cx).focus_handle(cx);
        let is_focused = focus_handle.is_focused(window);
        let policy = Transition::new(Duration::from_millis(180));
        let s_border = transition(
            "clientes-search-border",
            if is_focused { ring } else { card_border },
            policy.clone(),
            window,
            &mut *cx,
        );
        let s_bg = transition(
            "clientes-search-bg",
            if is_focused { card_hover_bg } else { card_bg },
            policy.clone(),
            window,
            &mut *cx,
        );
        let s_icon = transition(
            "clientes-search-icon",
            if is_focused { accent } else { muted_fg },
            policy,
            window,
            &mut *cx,
        );

        div()
            .id("clientes-search-box")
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
                    div()
                        .id("clientes-search-clear")
                        .size(px(26.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.clear_search(window, cx);
                        }))
                        .child(
                            svg()
                                .path("icons/close.svg")
                                .size(px(13.))
                                .text_color(muted_fg),
                        ),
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

    div()
        .mt(px(18.))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .child(search_bar_el)
        .child(
            div()
                .id("clientes-toggle-inactive")
                .h(px(46.))
                .px(px(14.))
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
                .on_click(cx.listener(|this, _, window, cx| {
                    this.include_inactive = !this.include_inactive;
                    this.fetch_customers(window, cx);
                }))
                .child("Inactivos"),
        )
        .into_any_element()
}
