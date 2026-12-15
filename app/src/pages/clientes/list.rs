use std::time::Instant;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, px, svg};
use gpui_pages::prelude::*;

use crate::ui::UiExt;

use super::ClientesPage;
use super::card::render_customer_card;

pub(super) fn grid_columns(viewport_width: f32) -> u16 {
    if viewport_width < 720.0 {
        1
    } else if viewport_width < 1120.0 {
        2
    } else if viewport_width < 1520.0 {
        3
    } else {
        4
    }
}

pub(super) fn render_list(
    page: &ClientesPage,
    now: Instant,
    has_query: bool,
    window: &Window,
    cx: &mut Context<ClientesPage>,
) -> (AnyElement, bool) {
    let reduce_motion = cx.reduce_motion();
    let cols = grid_columns(f32::from(window.viewport_size().width));

    let (is_dark, title_fg, surface, muted_fg, border, accent, primary, primary_border, danger) = {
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
            theme.popover,
            theme.muted_foreground,
            theme.border,
            theme.accent,
            theme.primary,
            ui.primary_border(mode),
            theme.danger,
        )
    };

    let card_bg = surface.opacity(if is_dark { 0.44 } else { 0.88 });
    let card_border = border.opacity(if is_dark { 0.72 } else { 0.85 });

    if page.loading && page.customers.is_empty() {
        let mut skeletons = div().w_full().grid().grid_cols(cols).gap(px(14.));
        for i in 0..6 {
            let alpha = 0.45 - (i % 3) as f32 * 0.06;
            skeletons = skeletons.child(
                div()
                    .w_full()
                    .h(px(138.))
                    .rounded(px(16.))
                    .bg(surface.opacity(alpha))
                    .border_1()
                    .border_color(border.opacity(0.40)),
            );
        }
        return (skeletons.into_any_element(), false);
    }

    if let Some(err_msg) = page.error.clone() {
        let el = div()
            .w_full()
            .rounded(px(16.))
            .p(px(20.))
            .bg(danger.opacity(0.08))
            .border_1()
            .border_color(danger.opacity(0.28))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(danger)
                            .child("No se pudieron cargar los clientes"),
                    )
                    .child(div().text_xs().text_color(muted_fg).child(err_msg)),
            )
            .child(
                Button::new("clientes-retry")
                    .secondary()
                    .rounded(px(12.))
                    .label("Reintentar")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.fetch_customers(window, cx);
                    })),
            )
            .into_any_element();
        return (el, false);
    }

    if page.customers.is_empty() {
        let (empty_title, empty_sub, empty_btn_label) = if has_query {
            (
                "Sin coincidencias",
                "No hay clientes que coincidan con tu búsqueda.",
                "Limpiar búsqueda",
            )
        } else {
            (
                "Aún no hay clientes",
                "Agrega tu primer cliente para empezar a facturar.",
                "Nuevo cliente",
            )
        };

        let el = div()
            .w_full()
            .rounded(px(18.))
            .py(px(44.))
            .px(px(24.))
            .bg(card_bg)
            .border_1()
            .border_color(card_border)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .child(
                div()
                    .size(px(48.))
                    .rounded(px(14.))
                    .bg(primary.opacity(if is_dark { 0.25 } else { 0.12 }))
                    .border_1()
                    .border_color(
                        primary_border
                            .unwrap_or(primary)
                            .opacity(if is_dark { 0.35 } else { 0.20 }),
                    )
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path("icons/user.svg")
                            .size(px(22.))
                            .text_color(if is_dark { accent } else { primary }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(title_fg)
                            .child(empty_title),
                    )
                    .child(div().text_xs().text_color(muted_fg).child(empty_sub)),
            )
            .child(
                Button::new("clientes-empty-action")
                    .primary()
                    .rounded(px(12.))
                    .label(empty_btn_label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if has_query {
                            this.clear_search(window, cx);
                        } else {
                            this.open_create_form(window, cx);
                        }
                    })),
            )
            .into_any_element();
        return (el, false);
    }

    let elapsed_ms = if reduce_motion {
        10_000.0
    } else {
        page.list_anim_at
            .map(|start| now.saturating_duration_since(start).as_secs_f32() * 1000.0)
            .unwrap_or(10_000.0)
    };

    let mut list_anim_running = false;
    let mut cards_grid = div().w_full().grid().grid_cols(cols).gap(px(14.));
    let items = page.customers.clone();
    for (idx, customer) in items.into_iter().enumerate() {
        let (card_el, animating) =
            render_customer_card(idx, customer, elapsed_ms, reduce_motion, cx);
        if animating {
            list_anim_running = true;
        }
        cards_grid = cards_grid.child(card_el);
    }

    (cards_grid.into_any_element(), list_anim_running)
}
