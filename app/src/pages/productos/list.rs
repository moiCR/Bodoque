use std::time::Instant;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Styled, px, svg};
use gpui_pages::prelude::*;

use crate::components::card::card_surface;
use crate::ui::UiExt;

use super::ProductosPage;
use super::card::render_product_card;

pub(super) fn grid_columns(viewport_width: f32) -> u16 {
    (((viewport_width - 64.0 + 14.0) / 340.0).floor() as u16).clamp(1, 4)
}

pub(super) fn render_list(
    page: &ProductosPage,
    now: Instant,
    has_query: bool,
    window: &Window,
    cx: &mut Context<ProductosPage>,
) -> (AnyElement, bool) {
    let reduce_motion = cx.reduce_motion();
    let cols = grid_columns(f32::from(window.viewport_size().width));

    let (is_dark, title_fg, muted_fg, accent, primary, primary_border, danger) = {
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
            theme.accent,
            theme.primary,
            ui.primary_border(mode),
            theme.danger,
        )
    };

    if page.refreshing && page.products.is_empty() {
        let mut skeletons = div().w_full().grid().grid_cols(cols).gap(px(14.));
        for _ in 0..6 {
            skeletons = skeletons.child(
                card_surface(cx)
                    .w_full()
                    .p(px(18.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(Skeleton::new().w(px(160.)).h(px(16.)).rounded(px(6.)))
                    .child(Skeleton::new().w(px(210.)).h(px(12.)).rounded(px(6.)))
                    .child(
                        Skeleton::new()
                            .secondary()
                            .w_full()
                            .h(px(30.))
                            .rounded(px(10.)),
                    ),
            );
        }
        return (skeletons.into_any_element(), false);
    }

    if let Some(err_msg) = page.error.clone() {
        let el = card_surface(cx)
            .w_full()
            .p(px(20.))
            .border_color(danger.opacity(0.35))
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
                            .child("No se pudieron cargar los productos"),
                    )
                    .child(div().text_xs().text_color(muted_fg).child(err_msg)),
            )
            .child(
                Button::new("productos-retry")
                    .secondary()
                    .rounded(px(24.))
                    .label("Reintentar")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.refresh_from_backend(window, cx);
                    })),
            )
            .into_any_element();
        return (el, false);
    }

    if page.products.is_empty() {
        let (empty_title, empty_sub, empty_btn_label) = if has_query {
            (
                "Sin coincidencias",
                "No hay productos que coincidan con tu búsqueda.",
                "Limpiar búsqueda",
            )
        } else {
            (
                "Aún no hay productos",
                "Agrega productos al catálogo para seleccionarlos en las compras de tus clientes.",
                "Nuevo producto",
            )
        };

        let el = card_surface(cx)
            .w_full()
            .py(px(44.))
            .px(px(24.))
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
                            .path("icons/package.svg")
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
                Button::new("productos-empty-action")
                    .primary()
                    .rounded(px(24.))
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
    let items = page.products.clone();
    for (idx, product) in items.into_iter().enumerate() {
        let (card_el, animating) =
            render_product_card(idx, product, elapsed_ms, reduce_motion, cx);
        if animating {
            list_anim_running = true;
        }
        cards_grid = cards_grid.child(card_el);
    }

    (cards_grid.into_any_element(), list_anim_running)
}
