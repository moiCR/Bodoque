use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Hsla, Styled, px, svg};
use gpui_pages::prelude::*;

use crate::api::customers::{format_colones, is_positive_amount};
use crate::api::dashboard::{
    DashboardData, DashboardInvoiceItem, DashboardPaymentItem, DashboardPurchaseItem,
};
use crate::components::card::{card_surface, card_surface_hover};

pub fn grid_columns(viewport_width: f32) -> u16 {
    if viewport_width >= 920.0 { 2 } else { 1 }
}

pub fn short_date(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 10 {
        trimmed[..10].to_string()
    } else if trimmed.is_empty() {
        "—".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn payment_method_label(method: &str) -> &'static str {
    match method {
        "sinpe" => "SINPE",
        "transfer" => "Transferencia",
        "cash" => "Efectivo",
        "card" => "Tarjeta",
        _ => "Otro",
    }
}

pub fn invoice_status_label(status: &str) -> &'static str {
    match status {
        "paid" => "Pagada",
        "partial" => "Abonada",
        "overdue" => "Vencida",
        "draft" => "Borrador",
        "cancelled" => "Cancelada",
        _ => "Pendiente",
    }
}

fn purchase_payment_badge(
    status: &str,
    success: Hsla,
    warning: Hsla,
    accent: Hsla,
) -> (&'static str, Hsla) {
    match status {
        "paid" => ("Pagado", success),
        "partial" => ("Abonado", accent),
        _ => ("Debe", warning),
    }
}

fn invoice_status_color(
    status: &str,
    success: Hsla,
    warning: Hsla,
    danger: Hsla,
    accent: Hsla,
) -> Hsla {
    match status {
        "paid" => success,
        "partial" => accent,
        "overdue" | "cancelled" => danger,
        _ => warning,
    }
}

fn status_pill(label: impl Into<SharedString>, color: Hsla) -> AnyElement {
    div()
        .flex_shrink_0()
        .px(px(7.))
        .py(px(2.))
        .rounded(px(999.))
        .bg(color.opacity(0.14))
        .text_xs()
        .font_medium()
        .text_color(color)
        .child(label.into())
        .into_any_element()
}

fn navigate_to_customer(customer_id: String, window: &mut Window, cx: &mut App) {
    if customer_id.trim().is_empty() {
        return;
    }
    if let Some(manager) = router(window, cx) {
        let target = format!("/clientes/{customer_id}");
        manager.update(cx, |m, cx| {
            let _ = m.navigate(target, cx);
        });
    }
}

struct CardPalette {
    title_fg: Hsla,
    muted_fg: Hsla,
    border: Hsla,
    ring: Hsla,
    accent: Hsla,
    success: Hsla,
    warning: Hsla,
    danger: Hsla,
    is_dark: bool,
}

impl CardPalette {
    fn from_app(cx: &App) -> Self {
        let theme = cx.theme();
        let mode = theme.mode;
        let is_dark = mode.is_dark();
        Self {
            title_fg: if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            muted_fg: theme.muted_foreground,
            border: theme.border,
            ring: theme.ring,
            accent: theme.accent,
            success: theme.success,
            warning: theme.warning,
            danger: theme.danger,
            is_dark,
        }
    }
}

struct CardHeader {
    title: &'static str,
    icon_path: &'static str,
    icon_color: Hsla,
    count: usize,
    empty_label: &'static str,
}

fn render_card_shell(
    spec: CardHeader,
    rows: Vec<AnyElement>,
    palette: &CardPalette,
    cx: &App,
) -> AnyElement {
    let badge_bg = if palette.is_dark {
        palette.border.opacity(0.45)
    } else {
        palette.border.opacity(0.35)
    };

    let header = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(34.))
                        .rounded(px(12.))
                        .bg(spec.icon_color.opacity(0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(spec.icon_path)
                                .size(px(16.))
                                .text_color(spec.icon_color),
                        ),
                )
                .child(
                    div()
                        .min_w_0()
                        .text_sm()
                        .font_semibold()
                        .text_color(palette.title_fg)
                        .truncate()
                        .child(spec.title),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .px(px(8.))
                .py(px(2.))
                .rounded(px(999.))
                .bg(badge_bg)
                .text_xs()
                .font_medium()
                .text_color(palette.muted_fg)
                .child(spec.count.to_string()),
        );

    let mut body = div().w_full().flex().flex_col().gap(px(6.));
    if rows.is_empty() {
        body = body.child(
            div()
                .w_full()
                .py(px(28.))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(palette.muted_fg)
                .child(spec.empty_label),
        );
    } else {
        for row in rows {
            body = body.child(row);
        }
    }

    card_surface(cx)
        .w_full()
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(header)
        .child(div().w_full().h(px(1.)).bg(palette.border.opacity(0.45)))
        .child(body)
        .into_any_element()
}

fn render_purchase_row(
    id_prefix: &'static str,
    idx: usize,
    item: &DashboardPurchaseItem,
    completed_mode: bool,
    palette: &CardPalette,
    cx: &App,
) -> AnyElement {
    let hover_bg = card_surface_hover(cx);
    let customer_id = item.customer_id.clone();
    let title = if item.quantity > 1 {
        format!("{} × {}", item.quantity, item.description)
    } else {
        item.description.clone()
    };

    let date_text = if completed_mode {
        item.delivered_at
            .as_deref()
            .map(short_date)
            .unwrap_or_else(|| short_date(&item.purchased_at))
    } else {
        short_date(&item.purchased_at)
    };
    let subtitle = format!("{} · {}", item.customer_name, date_text);
    let (pay_label, pay_color) = purchase_payment_badge(
        &item.payment_status,
        palette.success,
        palette.warning,
        palette.accent,
    );

    div()
        .id((id_prefix, idx))
        .w_full()
        .px(px(10.))
        .py(px(9.))
        .rounded(px(14.))
        .border_1()
        .border_color(gpui::transparent_black())
        .hover(move |s| s.bg(hover_bg).border_color(palette.ring.opacity(0.45)))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .on_click(move |_, window, cx| {
            navigate_to_customer(customer_id.clone(), window, cx);
        })
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .w_full()
                        .text_sm()
                        .font_medium()
                        .text_color(palette.title_fg)
                        .truncate()
                        .child(title),
                )
                .child(
                    div()
                        .w_full()
                        .text_xs()
                        .text_color(palette.muted_fg)
                        .truncate()
                        .child(subtitle),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(4.))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(palette.title_fg)
                        .child(format_colones(&item.line_total)),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.))
                        .when(completed_mode, |el| {
                            el.child(status_pill("Entregado", palette.success))
                        })
                        .when(!completed_mode || item.payment_status != "paid", |el| {
                            el.child(status_pill(pay_label, pay_color))
                        }),
                ),
        )
        .into_any_element()
}

fn render_invoice_row(
    idx: usize,
    inv: &DashboardInvoiceItem,
    palette: &CardPalette,
    cx: &App,
) -> AnyElement {
    let hover_bg = card_surface_hover(cx);
    let customer_id = inv.customer_id.clone();
    let status_color = invoice_status_color(
        &inv.status,
        palette.success,
        palette.warning,
        palette.danger,
        palette.accent,
    );
    let subtitle = format!("{} · {}", inv.customer_name, short_date(&inv.issue_date));
    let has_remaining = is_positive_amount(&inv.remaining_amount);

    div()
        .id(("home-invoice-row", idx))
        .w_full()
        .px(px(10.))
        .py(px(9.))
        .rounded(px(14.))
        .border_1()
        .border_color(gpui::transparent_black())
        .hover(move |s| s.bg(hover_bg).border_color(palette.ring.opacity(0.45)))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .on_click(move |_, window, cx| {
            navigate_to_customer(customer_id.clone(), window, cx);
        })
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(palette.title_fg)
                                .child(format!("Factura #{}", inv.invoice_number)),
                        )
                        .child(status_pill(invoice_status_label(&inv.status), status_color)),
                )
                .child(
                    div()
                        .w_full()
                        .text_xs()
                        .text_color(palette.muted_fg)
                        .truncate()
                        .child(subtitle),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(2.))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(palette.title_fg)
                        .child(format_colones(&inv.total)),
                )
                .when(has_remaining, |el| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(palette.warning)
                            .child(format!("Debe {}", format_colones(&inv.remaining_amount))),
                    )
                }),
        )
        .into_any_element()
}

fn render_payment_row(
    idx: usize,
    payment: &DashboardPaymentItem,
    palette: &CardPalette,
    cx: &App,
) -> AnyElement {
    let hover_bg = card_surface_hover(cx);
    let customer_id = payment.customer_id.clone().unwrap_or_default();
    let can_open = !customer_id.trim().is_empty();
    let context = if let Some(num) = payment.invoice_number {
        format!("Factura #{num}")
    } else if let Some(desc) = payment
        .item_description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        desc.to_string()
    } else if let Some(notes) = payment
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        notes.to_string()
    } else {
        "Abono".to_string()
    };
    let subtitle = format!("{} · {}", context, short_date(&payment.paid_at));

    div()
        .id(("home-payment-row", idx))
        .w_full()
        .px(px(10.))
        .py(px(9.))
        .rounded(px(14.))
        .border_1()
        .border_color(gpui::transparent_black())
        .when(can_open, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(hover_bg).border_color(palette.ring.opacity(0.45)))
                .on_click(move |_, window, cx| {
                    navigate_to_customer(customer_id.clone(), window, cx);
                })
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .font_medium()
                                .text_color(palette.title_fg)
                                .child(payment.customer_name.clone()),
                        )
                        .child(status_pill(
                            payment_method_label(&payment.method),
                            palette.accent,
                        )),
                )
                .child(
                    div()
                        .w_full()
                        .text_xs()
                        .text_color(palette.muted_fg)
                        .truncate()
                        .child(subtitle),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_sm()
                .font_semibold()
                .text_color(palette.success)
                .child(format!("+{}", format_colones(&payment.amount))),
        )
        .into_any_element()
}

fn render_skeleton_card(cx: &App) -> AnyElement {
    let mut rows = div().w_full().flex().flex_col().gap(px(10.));
    for _ in 0..5 {
        rows = rows.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(Skeleton::new().w(px(160.)).h(px(13.)).rounded(px(6.)))
                        .child(Skeleton::new().w(px(110.)).h(px(10.)).rounded(px(5.))),
                )
                .child(Skeleton::new().w(px(68.)).h(px(18.)).rounded(px(8.))),
        );
    }

    card_surface(cx)
        .w_full()
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(Skeleton::new().size(px(34.)).rounded(px(12.)))
                .child(Skeleton::new().w(px(170.)).h(px(15.)).rounded(px(6.))),
        )
        .child(rows)
        .into_any_element()
}

pub fn render_dashboard_grid(
    data: &DashboardData,
    loading: bool,
    has_data: bool,
    viewport_width: f32,
    cx: &App,
) -> AnyElement {
    let cols = grid_columns(viewport_width);
    if loading && !has_data {
        let mut grid = div().w_full().grid().grid_cols(cols).gap(px(16.));
        for _ in 0..4 {
            grid = grid.child(render_skeleton_card(cx));
        }
        return grid.into_any_element();
    }

    let palette = CardPalette::from_app(cx);

    let purchases_rows: Vec<AnyElement> = data
        .recent_purchases
        .iter()
        .enumerate()
        .map(|(idx, item)| render_purchase_row("home-purchase-row", idx, item, false, &palette, cx))
        .collect();

    let completed_rows: Vec<AnyElement> = data
        .completed_orders
        .iter()
        .enumerate()
        .map(|(idx, item)| render_purchase_row("home-completed-row", idx, item, true, &palette, cx))
        .collect();

    let invoice_rows: Vec<AnyElement> = data
        .recent_invoices
        .iter()
        .enumerate()
        .map(|(idx, inv)| render_invoice_row(idx, inv, &palette, cx))
        .collect();

    let payment_rows: Vec<AnyElement> = data
        .recent_payments
        .iter()
        .enumerate()
        .map(|(idx, payment)| render_payment_row(idx, payment, &palette, cx))
        .collect();

    div()
        .w_full()
        .grid()
        .grid_cols(cols)
        .gap(px(16.))
        .child(render_card_shell(
            CardHeader {
                title: "Últimas 5 compras",
                icon_path: "icons/package.svg",
                icon_color: palette.accent,
                count: data.recent_purchases.len(),
                empty_label: "Sin compras recientes",
            },
            purchases_rows,
            &palette,
            cx,
        ))
        .child(render_card_shell(
            CardHeader {
                title: "Últimos 5 pedidos completados",
                icon_path: "icons/check.svg",
                icon_color: palette.success,
                count: data.completed_orders.len(),
                empty_label: "Sin pedidos entregados aún",
            },
            completed_rows,
            &palette,
            cx,
        ))
        .child(render_card_shell(
            CardHeader {
                title: "Últimas 5 facturas generadas",
                icon_path: "icons/file-text.svg",
                icon_color: palette.warning,
                count: data.recent_invoices.len(),
                empty_label: "Sin facturas generadas",
            },
            invoice_rows,
            &palette,
            cx,
        ))
        .child(render_card_shell(
            CardHeader {
                title: "Últimos 5 abonos",
                icon_path: "icons/hand-coins.svg",
                icon_color: palette.success,
                count: data.recent_payments.len(),
                empty_label: "Sin abonos registrados",
            },
            payment_rows,
            &palette,
            cx,
        ))
        .into_any_element()
}
