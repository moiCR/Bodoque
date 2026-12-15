use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, InteractiveElement, StatefulInteractiveElement as _, Styled, px, svg};
use gpui_pages::prelude::*;

use crate::api::customers::format_colones;
use crate::components::card::{card_surface, card_surface_hover};
use crate::ui::UiExt;

use super::CustomerDetailPage;

fn purchase_badge_style(
    invoice_number: Option<i32>,
    invoice_status: Option<&str>,
    is_dark: bool,
    accent: gpui_kit::Hsla,
    success: gpui_kit::Hsla,
    warning: gpui_kit::Hsla,
    muted_fg: gpui_kit::Hsla,
) -> (String, gpui_kit::Hsla, gpui_kit::Hsla) {
    let Some(num) = invoice_number else {
        return (
            "Sin facturar".to_string(),
            accent,
            accent.opacity(if is_dark { 0.16 } else { 0.12 }),
        );
    };
    match invoice_status.unwrap_or("pending") {
        "paid" => (
            format!("Factura #{num} · Pagada"),
            success,
            success.opacity(0.14),
        ),
        "partial" => (
            format!("Factura #{num} · Abonada"),
            accent,
            accent.opacity(0.14),
        ),
        "cancelled" => (
            format!("Factura #{num} · Cancelada"),
            muted_fg,
            muted_fg.opacity(0.12),
        ),
        _ => (
            format!("Factura #{num} · Pendiente"),
            warning,
            warning.opacity(0.14),
        ),
    }
}

fn purchase_payment_badge_style(
    payment_status: &str,
    accent: gpui_kit::Hsla,
    success: gpui_kit::Hsla,
    warning: gpui_kit::Hsla,
) -> (&'static str, gpui_kit::Hsla, gpui_kit::Hsla) {
    match payment_status {
        "paid" => ("Pagado", success, success.opacity(0.14)),
        "partial" => ("Abonado", accent, accent.opacity(0.14)),
        _ => ("Debe", warning, warning.opacity(0.14)),
    }
}

pub(super) fn render_purchases(
    page: &CustomerDetailPage,
    cx: &mut Context<CustomerDetailPage>,
) -> AnyElement {
    let (
        is_dark,
        title_fg,
        muted,
        muted_fg,
        border,
        ring,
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
            theme.border,
            theme.ring,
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

    let hover_bg = card_surface_hover(cx);

    let summary = &page.purchase_summary;
    let summary_text = if summary.uninvoiced_count > 0 {
        format!(
            "{} sin facturar ({}) · {} productos en total",
            summary.uninvoiced_count,
            format_colones(&summary.uninvoiced_total),
            summary.total_count
        )
    } else {
        format!("{} productos comprados en total", summary.total_count)
    };

    let toolbar = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(div().text_xs().text_color(muted_fg).child(summary_text))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .when(summary.uninvoiced_count > 0, |el| {
                    el.child(
                        Button::new("cliente-purchases-generate")
                            .secondary()
                            .rounded(px(24.))
                            .label("Generar factura")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_generate_form(window, cx);
                            })),
                    )
                })
                .child(
                    div()
                        .id("cliente-purchases-new")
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
                            this.open_purchase_form(window, cx);
                        }))
                        .child(
                            svg()
                                .path("icons/plus.svg")
                                .size(px(14.))
                                .text_color(primary_fg),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(primary_fg)
                                .child("Nueva compra"),
                        ),
                ),
        );

    let body: AnyElement = if page.billing_loading && page.purchases.is_empty() {
        card_surface(cx)
            .w_full()
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(Skeleton::new().w(px(220.)).h(px(16.)).rounded(px(6.)))
            .child(Skeleton::new().secondary().w_full().h(px(36.)).rounded(px(10.)))
            .into_any_element()
    } else if page.purchases.is_empty() {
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
                            .path("icons/package.svg")
                            .size(px(20.))
                            .text_color(if is_dark { accent } else { primary }),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .font_semibold()
                    .text_color(title_fg)
                    .child("Sin compras registradas"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted_fg)
                    .child("Agrega productos que este cliente compró o va a comprar para incluirlos en su próxima factura."),
            )
            .into_any_element()
    } else {
        let mut list = div().w_full().flex().flex_col().gap(px(10.));
        let items = page.purchases.clone();
        for (idx, item) in items.into_iter().enumerate() {
            let (badge_text, badge_fg, badge_bg) = purchase_badge_style(
                item.invoice_number,
                item.invoice_status.as_deref(),
                is_dark,
                accent,
                success,
                warning,
                muted_fg,
            );
            let is_uninvoiced = item.invoice_id.is_none();
            let is_delivered = item.is_delivered;
            let is_paid = item.payment_status == "paid";
            let (pay_text, pay_fg, pay_bg) =
                purchase_payment_badge_style(&item.payment_status, accent, success, warning);

            let deliv_fg = if is_delivered { success } else { muted_fg };
            let deliv_bg = if is_delivered {
                success.opacity(0.14)
            } else {
                muted
            };
            let deliv_border = if is_delivered {
                success.opacity(0.32)
            } else {
                border.opacity(0.7)
            };

            let pid_deliv = item.id.clone();
            let pid_full = item.id.clone();
            let pid_abono = item.id.clone();
            let desc_abono = item.description.clone();
            let total_abono = item.line_total.clone();
            let rem_abono = item.remaining_amount.clone();
            let purchase_id = item.id.clone();

            let mut meta_parts = vec![item.purchased_at.clone()];
            if let Some(code) = item.product_code.as_deref().filter(|s| !s.is_empty()) {
                meta_parts.push(code.to_string());
            }
            if let Some(variant) = item.variant_label.as_deref().filter(|s| !s.is_empty()) {
                meta_parts.push(variant.to_string());
            }
            if let Some(note) = item.note.as_deref().filter(|s| !s.is_empty()) {
                meta_parts.push(note.to_string());
            }
            let meta_line = meta_parts.join("  ·  ");
            let qty_line = if is_paid {
                format!("{} × {}  ·  Pagado", item.quantity, format_colones(&item.unit_price))
            } else {
                format!(
                    "{} × {}  ·  Abonado {}  ·  Debe {}",
                    item.quantity,
                    format_colones(&item.unit_price),
                    format_colones(&item.paid_amount),
                    format_colones(&item.remaining_amount)
                )
            };

            list = list.child(
                card_surface(cx)
                    .id(("cliente-purchase-row", idx))
                    .w_full()
                    .px(px(18.))
                    .py(px(15.))
                    .hover(move |s| s.bg(hover_bg).border_color(ring.opacity(0.55)))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(14.))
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
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(title_fg)
                                            .truncate()
                                            .child(item.description),
                                    )
                                    .child(
                                        div()
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded(px(7.))
                                            .bg(badge_bg)
                                            .text_xs()
                                            .font_medium()
                                            .text_color(badge_fg)
                                            .child(badge_text),
                                    )
                                    .child(
                                        div()
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded(px(7.))
                                            .bg(pay_bg)
                                            .text_xs()
                                            .font_medium()
                                            .text_color(pay_fg)
                                            .child(pay_text),
                                    )
                                    .child(
                                        div()
                                            .id(("cliente-purchase-deliv", idx))
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded(px(7.))
                                            .bg(deliv_bg)
                                            .border_1()
                                            .border_color(deliv_border)
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                s.bg(success.opacity(if is_dark {
                                                    0.24
                                                } else {
                                                    0.20
                                                }))
                                            })
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(4.))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.toggle_delivered(
                                                    &pid_deliv,
                                                    !is_delivered,
                                                    window,
                                                    cx,
                                                );
                                            }))
                                            .when(is_delivered, |el| {
                                                el.child(
                                                    svg()
                                                        .path("icons/check.svg")
                                                        .size(px(11.))
                                                        .text_color(deliv_fg),
                                                )
                                            })
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_medium()
                                                    .text_color(deliv_fg)
                                                    .child(if is_delivered {
                                                        "Entregado"
                                                    } else {
                                                        "Pendiente entrega"
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .truncate()
                                    .child(meta_line),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(title_fg)
                                            .child(format_colones(&item.line_total)),
                                    )
                                    .child(div().text_xs().text_color(muted_fg).child(qty_line)),
                            )
                            .when(!is_paid, |el| {
                                el.child(
                                    Button::new(("cliente-purchase-mark-paid", idx))
                                        .secondary()
                                        .rounded(px(24.))
                                        .label("Marcar pagado")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.mark_purchase_paid(&pid_full, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new(("cliente-purchase-abonar", idx))
                                        .primary()
                                        .rounded(px(24.))
                                        .label("Abonar")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_purchase_payment_form(
                                                pid_abono.clone(),
                                                desc_abono.clone(),
                                                total_abono.clone(),
                                                rem_abono.clone(),
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                            })
                            .when(is_uninvoiced, |el| {
                                el.child(
                                    div()
                                        .id(("cliente-purchase-del", idx))
                                        .size(px(32.))
                                        .rounded(px(9.))
                                        .bg(muted)
                                        .hover(move |s| s.bg(danger.opacity(0.16)))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.remove_purchase(&purchase_id, window, cx);
                                        }))
                                        .child(
                                            svg()
                                                .path("icons/trash.svg")
                                                .size(px(14.))
                                                .text_color(danger),
                                        ),
                                )
                            }),
                    ),
            );
        }
        list.into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(toolbar)
        .child(body)
        .into_any_element()
}
