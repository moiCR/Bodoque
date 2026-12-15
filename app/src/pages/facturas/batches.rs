use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Hsla, InteractiveElement, Styled, px, svg};
use gpui_pages::prelude::*;

use crate::api::customers::{format_colones, is_positive_amount};
use crate::components::action_menu::{ActionMenu, ActionMenuItem};
use crate::components::card::{card_surface, card_surface_hover};
use crate::components::icon_button::IconButton;

use super::FacturasPage;

fn grid_columns(viewport_width: f32) -> u16 {
    (((viewport_width - 64.0 + 14.0) / 380.0).floor() as u16).clamp(1, 3)
}

fn batch_metric_cell(
    label: &'static str,
    value: String,
    value_color: Hsla,
    label_color: Hsla,
) -> AnyElement {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().text_xs().text_color(label_color).child(label))
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(value_color)
                .truncate()
                .child(value),
        )
        .into_any_element()
}

pub(super) fn render_batches(
    page: &FacturasPage,
    has_query: bool,
    window: &Window,
    cx: &mut Context<FacturasPage>,
) -> AnyElement {
    let (is_dark, title_fg, muted, muted_fg, border, ring, accent, primary, success, warning, danger) = {
        let theme = cx.theme();
        let is_dark = theme.mode.is_dark();
        (
            is_dark,
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted,
            theme.muted_foreground,
            theme.border,
            theme.ring,
            theme.accent,
            theme.primary,
            theme.success,
            theme.warning,
            theme.danger,
        )
    };

    let hover_bg = card_surface_hover(cx);
    let cols = grid_columns(f32::from(window.viewport_size().width));

    if page.loading && page.batches.is_empty() {
        return div()
            .w_full()
            .grid()
            .grid_cols(cols)
            .items_start()
            .gap(px(14.))
            .children((0..3).map(|_| {
                card_surface(cx)
                    .w_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(Skeleton::new().w(px(190.)).h(px(18.)).rounded(px(6.)))
                    .child(Skeleton::new().secondary().w_full().h(px(14.)).rounded(px(6.)))
                    .child(Skeleton::new().secondary().w_full().h(px(40.)).rounded(px(10.)))
            }))
            .into_any_element();
    }

    if let Some(err_msg) = page.error.clone()
        && page.batches.is_empty()
    {
        return card_surface(cx)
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
                            .child("No se pudieron cargar los cortes"),
                    )
                    .child(div().text_xs().text_color(muted_fg).child(err_msg)),
            )
            .child(
                IconButton::new("facturas-batches-retry", "icons/rotate-ccw.svg")
                    .secondary()
                    .size(px(38.))
                    .icon_size(px(16.))
                    .pill()
                    .tooltip("Reintentar")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.refresh_from_backend(window, cx);
                    })),
            )
            .into_any_element();
    }

    if page.batches.is_empty() {
        let (empty_title, empty_sub, btn_label) = if has_query {
            (
                "Sin coincidencias",
                "No hay cortes globales que coincidan con tu búsqueda.",
                "Limpiar búsqueda",
            )
        } else {
            (
                "Sin cortes globales generados",
                "Genera tu primer corte global para agrupar las compras pendientes en hojas 2×2 listas para imprimir.",
                "Generar corte global",
            )
        };

        return card_surface(cx)
            .w_full()
            .py(px(44.))
            .px(px(24.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .size(px(48.))
                    .rounded(px(14.))
                    .bg(primary.opacity(if is_dark { 0.25 } else { 0.12 }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path("icons/file-text.svg")
                            .size(px(22.))
                            .text_color(if is_dark { accent } else { primary }),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .font_semibold()
                    .text_color(title_fg)
                    .child(empty_title),
            )
            .child(div().text_xs().text_color(muted_fg).child(empty_sub))
            .child(
                Button::new("facturas-batches-empty-action")
                    .primary()
                    .rounded(px(24.))
                    .label(btn_label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if has_query {
                            this.clear_search(window, cx);
                        } else {
                            this.open_generate_form(window, cx);
                        }
                    })),
            )
            .into_any_element();
    }

    let mut grid = div()
        .w_full()
        .grid()
        .grid_cols(cols)
        .items_start()
        .gap(px(14.));

    let batches = page.batches.clone();
    for (idx, batch) in batches.into_iter().enumerate() {
        let has_remaining = is_positive_amount(&batch.remaining_amount);
        let (status_label, status_fg, status_bg) = if !has_remaining && batch.invoices_count > 0 {
            ("Cobrado", success, success.opacity(0.14))
        } else if is_positive_amount(&batch.paid_amount) {
            ("En cobro", accent, accent.opacity(0.14))
        } else {
            ("Pendiente", warning, warning.opacity(0.14))
        };

        let date_line = match (
            batch.start_date.as_deref(),
            batch.default_issue_date.as_deref().or(batch.end_date.as_deref()),
        ) {
            (Some(start), Some(end)) if start != end => format!("Período {start} → {end}"),
            (_, Some(issue)) => format!("Emisión {issue}"),
            _ => "Sin fecha de emisión".to_string(),
        };

        let is_busy_pdf = page.batch_pdf_busy_id.as_deref() == Some(batch.id.as_str());
        let id_dl = batch.id.clone();
        let name_dl = batch.name.clone();
        let id_print = batch.id.clone();
        let name_print = batch.name.clone();
        let id_filter = batch.id.clone();

        let menu = ActionMenu::new(("facturas-batch-menu", idx))
            .tooltip("Acciones del corte 2×2")
            .item(
                ActionMenuItem::new(
                    if is_busy_pdf {
                        "Generando PDF 2×2..."
                    } else {
                        "Descargar PDF 2×2"
                    },
                    "icons/download.svg",
                )
                .disabled(is_busy_pdf)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.download_or_print_batch(id_dl.clone(), name_dl.clone(), false, window, cx);
                })),
            )
            .item(
                ActionMenuItem::new("Imprimir lote 2×2", "icons/printer.svg")
                    .disabled(is_busy_pdf)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.download_or_print_batch(
                            id_print.clone(),
                            name_print.clone(),
                            true,
                            window,
                            cx,
                        );
                    })),
            )
            .separator()
            .item(
                ActionMenuItem::new("Ver facturas del lote", "icons/file-text.svg").on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.filter_by_batch(id_filter.clone(), cx);
                    }),
                ),
            );

        let paid_color = if is_positive_amount(&batch.paid_amount) {
            success
        } else {
            muted_fg
        };
        let owed_color = if has_remaining { warning } else { muted_fg };

        grid = grid.child(
            card_surface(cx)
                .id(("facturas-batch-card", idx))
                .w_full()
                .min_w_0()
                .p(px(20.))
                .hover(move |s| s.bg(hover_bg).border_color(ring.opacity(0.65)))
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_start()
                                .justify_between()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .flex_wrap()
                                                .items_center()
                                                .gap(px(8.))
                                                .child(
                                                    div()
                                                        .text_base()
                                                        .font_bold()
                                                        .text_color(title_fg)
                                                        .truncate()
                                                        .child(batch.name),
                                                )
                                                .child(
                                                    div()
                                                        .px(px(8.))
                                                        .py(px(2.))
                                                        .rounded(px(7.))
                                                        .bg(status_bg)
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(status_fg)
                                                        .child(status_label),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted_fg)
                                                .truncate()
                                                .child(date_line),
                                        ),
                                )
                                .child(menu),
                        )
                        .child(
                            div()
                                .w_full()
                                .rounded(px(12.))
                                .p(px(10.))
                                .bg(muted.opacity(0.6))
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(title_fg)
                                        .child(format!(
                                            "{} clientes · {} productos",
                                            batch.invoices_count, batch.items_count
                                        )),
                                )
                                .child(div().text_xs().text_color(muted_fg).child(format!(
                                    "{} pagadas · {} abonadas · {} pendientes",
                                    batch.paid_count, batch.partial_count, batch.pending_count
                                ))),
                        ),
                )
                .child(div().w_full().h(px(1.)).bg(border.opacity(0.45)))
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(3)
                        .gap(px(10.))
                        .child(batch_metric_cell(
                            "Total",
                            format_colones(&batch.total_amount),
                            title_fg,
                            muted_fg,
                        ))
                        .child(batch_metric_cell(
                            "Cobrado",
                            format_colones(&batch.paid_amount),
                            paid_color,
                            muted_fg,
                        ))
                        .child(batch_metric_cell(
                            "Debe",
                            format_colones(&batch.remaining_amount),
                            owed_color,
                            muted_fg,
                        )),
                ),
        );
    }

    grid.into_any_element()
}
