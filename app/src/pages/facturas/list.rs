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

fn invoice_metric_cell(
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

pub(super) fn render_invoices(
    page: &FacturasPage,
    has_query: bool,
    window: &Window,
    cx: &mut Context<FacturasPage>,
) -> AnyElement {
    let (is_dark, title_fg, muted, muted_fg, ring, accent, primary, success, warning, danger) = {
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

    if page.loading && page.invoices.is_empty() {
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
                    .gap(px(10.))
                    .child(Skeleton::new().w(px(180.)).h(px(16.)).rounded(px(6.)))
                    .child(Skeleton::new().secondary().w_full().h(px(54.)).rounded(px(10.)))
            }))
            .into_any_element();
    }

    if let Some(err_msg) = page.error.clone()
        && page.invoices.is_empty()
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
                            .child("No se pudieron cargar las facturas"),
                    )
                    .child(div().text_xs().text_color(muted_fg).child(err_msg)),
            )
            .child(
                IconButton::new("facturas-list-retry", "icons/rotate-ccw.svg")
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

    if page.invoices.is_empty() {
        return card_surface(cx)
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
                    .child(if has_query {
                        "Sin facturas que coincidan"
                    } else {
                        "Sin facturas en esta vista"
                    }),
            )
            .child(div().text_xs().text_color(muted_fg).child(if has_query {
                "Prueba otro término de búsqueda o limpia los filtros."
            } else {
                "Genera un corte global con el botón + para emitir facturas a todos los clientes pendientes."
            }))
            .into_any_element();
    }

    let mut grid = div()
        .w_full()
        .grid()
        .grid_cols(cols)
        .items_start()
        .gap(px(14.));

    let invoices = page.invoices.clone();
    for (idx, inv) in invoices.into_iter().enumerate() {
        let (status_label, status_fg, status_bg) =
            invoice_status_badge(&inv.status, accent, success, warning, danger, muted_fg);
        let has_remaining = is_positive_amount(&inv.remaining_amount) && inv.status != "cancelled";
        let is_busy_pdf = page.invoice_pdf_busy_id.as_deref() == Some(inv.id.as_str());

        let cust_id_pay = inv.customer_id.clone();
        let cust_name_pay = inv.customer_name.clone();
        let inv_id_pay = inv.id.clone();
        let inv_num = inv.invoice_number;
        let inv_rem = inv.remaining_amount.clone();

        let cust_id_dl = inv.customer_id.clone();
        let inv_id_dl = inv.id.clone();
        let cust_id_print = inv.customer_id.clone();
        let inv_id_print = inv.id.clone();
        let cust_id_nav = inv.customer_id.clone();

        let meta_line = match inv.period_name.as_deref() {
            Some(period_name) => format!(
                "{period_name}  ·  {}  ·  {} productos",
                inv.issue_date, inv.items_count
            ),
            None => format!(
                "Emitida {}  ·  Vence {}  ·  {} productos",
                inv.issue_date, inv.due_date, inv.items_count
            ),
        };

        let mut item_rows = div().flex().flex_col().gap(px(4.));
        for item in inv.items.iter().take(3) {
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
        if inv.items.len() > 3 {
            item_rows = item_rows.child(
                div()
                    .text_xs()
                    .text_color(muted_fg)
                    .child(format!("+ {} producto(s) más...", inv.items.len() - 3)),
            );
        }

        let menu = ActionMenu::new(("facturas-invoice-menu", idx))
            .tooltip("Acciones de factura")
            .when(has_remaining, |menu| {
                menu.item(
                    ActionMenuItem::new("Abonar a factura", "icons/hand-coins.svg").on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.open_payment_form(
                                cust_id_pay.clone(),
                                cust_name_pay.clone(),
                                inv_id_pay.clone(),
                                inv_num,
                                inv_rem.clone(),
                                window,
                                cx,
                            );
                        }),
                    ),
                )
                .separator()
            })
            .item(
                ActionMenuItem::new(
                    if is_busy_pdf {
                        "Generando PDF..."
                    } else {
                        "Descargar PDF individual"
                    },
                    "icons/download.svg",
                )
                .disabled(is_busy_pdf)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.download_or_print_single_invoice(
                        cust_id_dl.clone(),
                        inv_id_dl.clone(),
                        inv_num,
                        false,
                        window,
                        cx,
                    );
                })),
            )
            .item(
                ActionMenuItem::new("Imprimir individual", "icons/printer.svg")
                    .disabled(is_busy_pdf)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.download_or_print_single_invoice(
                            cust_id_print.clone(),
                            inv_id_print.clone(),
                            inv_num,
                            true,
                            window,
                            cx,
                        );
                    })),
            )
            .separator()
            .item(
                ActionMenuItem::new("Ir al cliente", "icons/user.svg").on_click(
                    move |_, window, cx| {
                        if let Some(manager) = router(window, cx) {
                            let target = format!("/clientes/{cust_id_nav}");
                            manager.update(cx, |m, cx| {
                                let _ = m.navigate(target, cx);
                            });
                        }
                    },
                ),
            );

        let paid_color = if is_positive_amount(&inv.paid_amount) {
            success
        } else {
            muted_fg
        };
        let owed_color = if has_remaining { warning } else { muted_fg };

        grid = grid.child(
            card_surface(cx)
                .id(("facturas-invoice-card", idx))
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
                        .flex_row()
                        .items_start()
                        .justify_between()
                        .gap_3()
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
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .text_color(title_fg)
                                        .truncate()
                                        .child(inv.customer_name),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted_fg)
                                        .truncate()
                                        .child(meta_line),
                                ),
                        )
                        .child(menu),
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
                        .child(invoice_metric_cell(
                            "Total",
                            format_colones(&inv.total),
                            title_fg,
                            muted_fg,
                        ))
                        .child(invoice_metric_cell(
                            "Pagado",
                            format_colones(&inv.paid_amount),
                            paid_color,
                            muted_fg,
                        ))
                        .child(invoice_metric_cell(
                            "Debe",
                            format_colones(&inv.remaining_amount),
                            owed_color,
                            muted_fg,
                        )),
                ),
        );
    }

    grid.into_any_element()
}
