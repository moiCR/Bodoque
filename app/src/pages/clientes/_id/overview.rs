use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Hsla, px};
use gpui_pages::prelude::*;

use crate::api::customers::{Customer, format_colones, is_positive_amount};
use crate::components::card::card_surface;

use super::CustomerDetailPage;

fn stat_card(
    label: &'static str,
    value: String,
    value_color: Hsla,
    label_color: Hsla,
    cx: &App,
) -> AnyElement {
    card_surface(cx)
        .w_full()
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().text_xs().text_color(label_color).child(label))
        .child(
            div()
                .text_xl()
                .font_bold()
                .text_color(value_color)
                .truncate()
                .child(value),
        )
        .into_any_element()
}

fn info_item(label: &'static str, value: String, title_fg: Hsla, muted_fg: Hsla) -> AnyElement {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(div().text_xs().text_color(muted_fg).child(label))
        .child(
            div()
                .text_sm()
                .font_medium()
                .text_color(title_fg)
                .child(value),
        )
        .into_any_element()
}

fn non_empty_or(opt: Option<&str>, fallback: &str) -> String {
    opt.map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

pub(super) fn render_overview(
    page: &CustomerDetailPage,
    customer: &Customer,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let (is_dark, title_fg, muted_fg, border, accent, primary, success, warning) = {
        let theme = cx.theme();
        let is_dark = theme.mode.is_dark();
        (
            is_dark,
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted_foreground,
            theme.border,
            theme.accent,
            theme.primary,
            theme.success,
            theme.warning,
        )
    };

    let viewport_width = f32::from(window.viewport_size().width);
    let stats_cols: u16 = if viewport_width < 680.0 {
        1
    } else if viewport_width < 1040.0 {
        2
    } else {
        4
    };
    let info_cols: u16 = if viewport_width < 720.0 { 1 } else { 2 };

    let paid_color = if is_positive_amount(&customer.total_paid) {
        success
    } else {
        title_fg
    };
    let owed_color = if is_positive_amount(&customer.total_owed) {
        warning
    } else {
        muted_fg
    };
    let uninvoiced_value = format!(
        "{} ({})",
        page.purchase_summary.uninvoiced_count,
        format_colones(&page.purchase_summary.uninvoiced_total)
    );

    let coords_text = match (customer.latitude, customer.longitude) {
        (Some(lat), Some(lng)) => format!("{lat:.5}, {lng:.5}"),
        _ => "Sin coordenadas".to_string(),
    };

    let stats_row = div()
        .w_full()
        .grid()
        .grid_cols(stats_cols)
        .gap(px(14.))
        .child(stat_card(
            "Productos comprados",
            customer.products_count.to_string(),
            title_fg,
            muted_fg,
            cx,
        ))
        .child(stat_card(
            "Total pagado",
            format_colones(&customer.total_paid),
            paid_color,
            muted_fg,
            cx,
        ))
        .child(stat_card(
            "Debe",
            format_colones(&customer.total_owed),
            owed_color,
            muted_fg,
            cx,
        ))
        .child(stat_card(
            "Sin facturar",
            uninvoiced_value,
            if is_dark { accent } else { primary },
            muted_fg,
            cx,
        ));

    let inv_summary = &page.invoices_summary;
    let status_strip = card_surface(cx)
        .w_full()
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(title_fg)
                .child("Estado de facturas"),
        )
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(if viewport_width < 680.0 { 1 } else { 3 })
                .gap(px(14.))
                .child(info_item(
                    "Facturas pagadas",
                    inv_summary.paid_count.to_string(),
                    success,
                    muted_fg,
                ))
                .child(info_item(
                    "Con abono (parciales)",
                    inv_summary.partial_count.to_string(),
                    accent,
                    muted_fg,
                ))
                .child(info_item(
                    "Pendientes de pago",
                    inv_summary.pending_count.to_string(),
                    if inv_summary.pending_count > 0 {
                        warning
                    } else {
                        muted_fg
                    },
                    muted_fg,
                )),
        );

    let details_card = card_surface(cx)
        .w_full()
        .p(px(20.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(title_fg)
                .child("Información del cliente"),
        )
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(info_cols)
                .gap(px(16.))
                .child(info_item(
                    "Teléfono",
                    non_empty_or(customer.phone.as_deref(), "Sin teléfono"),
                    title_fg,
                    muted_fg,
                ))
                .child(info_item(
                    "Correo electrónico",
                    non_empty_or(customer.email.as_deref(), "Sin correo"),
                    title_fg,
                    muted_fg,
                ))
                .child(info_item(
                    "Dirección",
                    non_empty_or(customer.address.as_deref(), "Sin dirección"),
                    title_fg,
                    muted_fg,
                ))
                .child(info_item(
                    "Envío por defecto",
                    format_colones(&customer.default_shipping),
                    title_fg,
                    muted_fg,
                ))
                .child(info_item("Ubicación GPS", coords_text, title_fg, muted_fg)),
        )
        .when_some(
            customer
                .notes
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string),
            |el, notes| {
                el.child(div().w_full().h(px(1.)).bg(border.opacity(0.45)))
                    .child(info_item("Notas", notes, title_fg, muted_fg))
            },
        );

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(stats_row)
        .child(status_strip)
        .child(details_card)
        .into_any_element()
}
