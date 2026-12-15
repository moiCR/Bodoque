use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Hsla, InteractiveElement, StatefulInteractiveElement as _, Styled, px, svg};
use gpui_pages::prelude::*;

use crate::api::customers::{format_colones, is_positive_amount};
use crate::components::card::card_surface;
use crate::ui::UiExt;

use super::CustomerDetailPage;

fn invoice_status_badge(
    status: &str,
    accent: Hsla,
    success: Hsla,
    warning: Hsla,
    danger: Hsla,
    muted_fg: Hsla,
) -> (&'static str, Hsla, Hsla) {
    match status {
        "paid" => ("Pagada", success, success.opacity(0.14)),
        "partial" => ("Abonada", accent, accent.opacity(0.14)),
        "overdue" => ("Vencida", danger, danger.opacity(0.14)),
        "cancelled" => ("Cancelada", muted_fg, muted_fg.opacity(0.12)),
        _ => ("Pendiente", warning, warning.opacity(0.14)),
    }
}

pub(super) fn render_invoices(
    page: &CustomerDetailPage,
    cx: &mut Context<CustomerDetailPage>,
) -> AnyElement {
    let (
        is_dark,
        title_fg,
        muted,
        muted_fg,
        accent,
        primary,
        primary_fg,
        primary_border,
        primary_hover,
        success,
        warning,
        danger,
    ) = {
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
            theme.muted,
            theme.muted_foreground,
            theme.accent,
            theme.primary,
            theme.primary_foreground,
            ui.primary_border(mode),
            theme.primary_hover,
            theme.success,
            theme.warning,
            theme.danger,
        )
    };

    let summary = &page.invoices_summary;

    let range_text = match (
        summary.last_invoice_issue_date.as_deref(),
        summary.uninvoiced_count,
    ) {
        (Some(last), n) if n > 0 => format!(
            "Desde {last} hasta hoy · {n} productos sin facturar ({})",
            format_colones(&summary.uninvoiced_total)
        ),
        (None, n) if n > 0 => format!(
            "Primera factura · {n} productos sin facturar ({})",
            format_colones(&summary.uninvoiced_total)
        ),
        _ => "Al día — no hay compras pendientes de facturar".to_string(),
    };

    let top_banner = card_surface(cx)
        .w_full()
        .p(px(18.))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(title_fg)
                        .child(format!(
                            "{} pagadas · {} abonadas · {} pendientes",
                            summary.paid_count, summary.partial_count, summary.pending_count
                        )),
                )
                .child(div().text_xs().text_color(muted_fg).child(range_text)),
        )
        .when(summary.uninvoiced_count > 0, |el| {
            el.child(
                div()
                    .id("cliente-invoices-generate")
                    .h(px(38.))
                    .px(px(16.))
                    .rounded(px(24.))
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
                    .gap(px(6.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_generate_form(window, cx);
                    }))
                    .child(
                        svg()
                            .path("icons/file-text.svg")
                            .size(px(14.))
                            .text_color(primary_fg),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(primary_fg)
                            .child("Generar factura"),
                    ),
            )
        });

    let body: AnyElement = if page.billing_loading && page.invoices.is_empty() {
        card_surface(cx)
            .w_full()
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(Skeleton::new().w(px(200.)).h(px(16.)).rounded(px(6.)))
            .child(Skeleton::new().secondary().w_full().h(px(54.)).rounded(px(10.)))
            .into_any_element()
    } else if page.invoices.is_empty() {
        card_surface(cx)
            .w_full()
            .py(px(40.))
            .px(px(24.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .size(px(46.))
                    .rounded(px(14.))
                    .bg(primary.opacity(if is_dark { 0.25 } else { 0.12 }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path("icons/file-text.svg")
                            .size(px(20.))
                            .text_color(if is_dark { accent } else { primary }),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .font_semibold()
                    .text_color(title_fg)
                    .child("Sin facturas emitidas"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted_fg)
                    .child("Cuando registres compras, puedes generar una factura automáticamente desde la última emisión hasta hoy."),
            )
            .into_any_element()
    } else {
        let mut list = div().w_full().flex().flex_col().gap(px(12.));
        let invoices = page.invoices.clone();
        for (idx, inv) in invoices.into_iter().enumerate() {
            let (status_label, status_fg, status_bg) =
                invoice_status_badge(&inv.status, accent, success, warning, danger, muted_fg);
            let range_label = match inv.period_start.as_deref() {
                Some(start) if start != inv.issue_date => {
                    format!("Período {start} → {}", inv.issue_date)
                }
                _ => format!("Emitida {}", inv.issue_date),
            };
            let has_remaining =
                is_positive_amount(&inv.remaining_amount) && inv.status != "cancelled";
            let inv_id_pay = inv.id.clone();
            let inv_id_dl = inv.id.clone();
            let inv_id_print = inv.id.clone();
            let inv_num = inv.invoice_number;
            let inv_remaining = inv.remaining_amount.clone();
            let is_busy_pdf = page.pdf_busy_id.as_deref() == Some(inv.id.as_str());

            let mut item_rows = div().flex().flex_col().gap(px(4.));
            for item in inv.items.iter().take(4) {
                item_rows = item_rows.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .text_xs()
                        .child(
                            div()
                                .text_color(title_fg)
                                .truncate()
                                .child(format!("{}× {}", item.quantity, item.description)),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_color(muted_fg)
                                .child(format_colones(&item.line_total)),
                        ),
                );
            }
            if inv.items.len() > 4 {
                item_rows = item_rows.child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(format!("+ {} producto(s) más...", inv.items.len() - 4)),
                );
            }

            list = list.child(
                card_surface(cx)
                    .id(("cliente-invoice-card", idx))
                    .w_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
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
                                    .gap(px(3.))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(
                                                div()
                                                    .text_base()
                                                    .font_bold()
                                                    .text_color(title_fg)
                                                    .child(format!("Factura #{}", inv.invoice_number)),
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
                                    .child(div().text_xs().text_color(muted_fg).child(format!(
                                        "{range_label}  ·  Vence {}  ·  {} productos",
                                        inv.due_date, inv.items_count
                                    ))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.))
                                    .when(has_remaining, |el| {
                                        el.child(
                                            Button::new(("inv-pay", idx))
                                                .primary()
                                                .rounded(px(24.))
                                                .label("Abonar")
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.open_payment_form(
                                                        inv_id_pay.clone(),
                                                        inv_num,
                                                        inv_remaining.clone(),
                                                        window,
                                                        cx,
                                                    );
                                                })),
                                        )
                                    })
                                    .child(
                                        Button::new(("inv-download", idx))
                                            .secondary()
                                            .rounded(px(24.))
                                            .label(if is_busy_pdf {
                                                "Generando..."
                                            } else {
                                                "Descargar"
                                            })
                                            .loading(is_busy_pdf)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.download_or_print_invoice(
                                                    inv_id_dl.clone(),
                                                    inv_num,
                                                    false,
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        Button::new(("inv-print", idx))
                                            .secondary()
                                            .rounded(px(24.))
                                            .label("Imprimir")
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.download_or_print_invoice(
                                                    inv_id_print.clone(),
                                                    inv_num,
                                                    true,
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .rounded(px(12.))
                            .p(px(12.))
                            .bg(muted.opacity(0.6))
                            .child(item_rows),
                    )
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(3)
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(div().text_xs().text_color(muted_fg).child("Total"))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_bold()
                                            .text_color(title_fg)
                                            .child(format_colones(&inv.total)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(div().text_xs().text_color(muted_fg).child("Pagado"))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(if is_positive_amount(&inv.paid_amount) {
                                                success
                                            } else {
                                                muted_fg
                                            })
                                            .child(format_colones(&inv.paid_amount)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(div().text_xs().text_color(muted_fg).child("Debe"))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(if has_remaining { warning } else { muted_fg })
                                            .child(format_colones(&inv.remaining_amount)),
                                    ),
                            ),
                    ),
            );
        }
        list.into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(top_banner)
        .child(body)
        .into_any_element()
}
