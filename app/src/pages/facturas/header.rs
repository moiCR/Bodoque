use std::time::Duration;

use gpui_kit::base::{Transition, transition};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Focusable as _, InteractiveElement, MouseButton, px, svg};
use gpui_pages::prelude::*;

use crate::api::customers::format_colones;
use crate::components::field::FIELD_RADIUS;
use crate::components::icon_button::IconButton;

use super::FacturasPage;

pub(super) fn render_header(page: &FacturasPage, cx: &mut Context<FacturasPage>) -> AnyElement {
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

    let s = &page.summary;
    let subtitle = if page.loading && page.batches.is_empty() && page.invoices.is_empty() {
        "Cargando facturación global...".to_string()
    } else if s.pending_customers_count > 0 {
        format!(
            "{} cortes · {} facturas · {} clientes por facturar ({})",
            s.total_batches,
            s.total_invoices,
            s.pending_customers_count,
            format_colones(&s.pending_total)
        )
    } else {
        format!(
            "{} cortes · {} facturas · Pendiente de cobro {}",
            s.total_batches,
            s.total_invoices,
            format_colones(&s.remaining_amount)
        )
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
                        .child("Facturas"),
                )
                .child(div().text_xs().text_color(muted_fg).child(subtitle)),
        )
        .child(
            IconButton::new("facturas-new-batch-btn", "icons/plus.svg")
                .primary()
                .size(px(40.))
                .icon_size(px(17.))
                .pill()
                .tooltip("Generar corte global")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_generate_form(window, cx);
                })),
        )
        .into_any_element()
}

pub(super) fn render_controls(
    page: &FacturasPage,
    has_query: bool,
    window: &mut Window,
    cx: &mut Context<FacturasPage>,
) -> AnyElement {
    let (is_dark, surface, muted_fg, border, ring, accent) = {
        let theme = cx.theme();
        (
            theme.mode.is_dark(),
            theme.popover,
            theme.muted_foreground,
            theme.border,
            theme.ring,
            theme.accent,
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
            "facturas-search-border",
            if is_focused { ring } else { card_border },
            policy.clone(),
            window,
            &mut *cx,
        );
        let s_bg = transition(
            "facturas-search-bg",
            if is_focused { card_hover_bg } else { card_bg },
            policy.clone(),
            window,
            &mut *cx,
        );
        let s_icon = transition(
            "facturas-search-icon",
            if is_focused { accent } else { muted_fg },
            policy,
            window,
            &mut *cx,
        );

        div()
            .id("facturas-search-box")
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
                    IconButton::new("facturas-search-clear", "icons/close.svg")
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

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .child(search_bar_el)
        .child(
            IconButton::new("facturas-refresh-btn", "icons/rotate-ccw.svg")
                .secondary()
                .size(px(46.))
                .icon_size(px(16.))
                .rounded(px(FIELD_RADIUS))
                .active(page.loading)
                .disabled(page.loading)
                .tooltip(if page.loading {
                    "Actualizando facturas..."
                } else {
                    "Actualizar facturas"
                })
                .on_click(cx.listener(|this, _, window, cx| {
                    this.refresh_from_backend(window, cx);
                })),
        )
        .into_any_element()
}
