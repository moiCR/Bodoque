use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Hsla, InteractiveElement, StatefulInteractiveElement as _, black, px, svg, white};
use gpui_pages::prelude::*;

use crate::api::customers::{format_colones, is_positive_amount};
use crate::ui::UiExt;

use super::CustomerDetailPage;

fn stat_card(
    label: &'static str,
    value: String,
    value_color: Hsla,
    label_color: Hsla,
    card_bg: Hsla,
    card_border: Hsla,
) -> AnyElement {
    div()
        .w_full()
        .rounded(px(16.))
        .p(px(18.))
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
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

fn info_item(
    label: &'static str,
    value: String,
    title_fg: Hsla,
    muted_fg: Hsla,
) -> AnyElement {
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

pub(super) fn render_detail(
    page: &CustomerDetailPage,
    window: &Window,
    cx: &mut Context<CustomerDetailPage>,
) -> AnyElement {
    let (
        is_dark,
        title_fg,
        surface,
        muted_fg,
        border,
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
            theme.popover,
            theme.muted_foreground,
            theme.border,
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

    let card_bg = surface.opacity(if is_dark { 0.44 } else { 0.88 });
    let card_border = border.opacity(if is_dark { 0.72 } else { 0.85 });
    let hover_bg = if is_dark {
        white().opacity(0.06)
    } else {
        black().opacity(0.04)
    };

    let back_btn = div()
        .id("cliente-detail-back")
        .h(px(34.))
        .px(px(12.))
        .rounded(px(10.))
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .hover(move |s| s.bg(hover_bg))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .on_click(|_, window, cx| {
            if let Some(manager) = router(window, cx) {
                manager.update(cx, |m, cx| {
                    let _ = m.navigate("/clientes", cx);
                });
            }
        })
        .child(
            svg()
                .path("icons/arrow-left.svg")
                .size(px(14.))
                .text_color(muted_fg),
        )
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(title_fg)
                .child("Clientes"),
        );

    if page.loading && page.customer.is_none() {
        return div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(div().flex().child(back_btn))
            .child(
                div()
                    .w_full()
                    .h(px(110.))
                    .rounded(px(18.))
                    .bg(surface.opacity(0.45))
                    .border_1()
                    .border_color(border.opacity(0.40)),
            )
            .child(
                div()
                    .w_full()
                    .h(px(180.))
                    .rounded(px(18.))
                    .bg(surface.opacity(0.35))
                    .border_1()
                    .border_color(border.opacity(0.35)),
            )
            .into_any_element();
    }

    if let Some(err_msg) = page.error.clone() {
        return div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(div().flex().child(back_btn))
            .child(
                div()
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
                                    .child("No se pudo cargar el cliente"),
                            )
                            .child(div().text_xs().text_color(muted_fg).child(err_msg)),
                    )
                    .child(
                        Button::new("cliente-detail-retry")
                            .secondary()
                            .rounded(px(12.))
                            .label("Reintentar")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.fetch_customer(window, cx);
                            })),
                    ),
            )
            .into_any_element();
    }

    let Some(customer) = page.customer.clone() else {
        return div().flex().child(back_btn).into_any_element();
    };

    let customer_for_edit = customer.clone();
    let is_inactive = !customer.is_active;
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

    let coords_text = match (customer.latitude, customer.longitude) {
        (Some(lat), Some(lng)) => format!("{lat:.5}, {lng:.5}"),
        _ => "Sin coordenadas".to_string(),
    };

    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(div().flex().child(back_btn))
                .child(
                    div()
                        .mt(px(6.))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .text_size(px(30.))
                                .line_height(px(36.))
                                .font_bold()
                                .text_color(title_fg)
                                .truncate()
                                .child(customer.name.clone()),
                        )
                        .when(is_inactive, |el| {
                            el.child(
                                div()
                                    .px(px(9.))
                                    .py(px(3.))
                                    .rounded(px(8.))
                                    .bg(danger.opacity(0.14))
                                    .text_xs()
                                    .font_medium()
                                    .text_color(danger)
                                    .child("Inactivo"),
                            )
                        }),
                ),
        )
        .child(
            div()
                .id("cliente-detail-edit-btn")
                .h(px(40.))
                .px(px(16.))
                .rounded(px(12.))
                .bg(primary)
                .when_some(primary_border, |el, color| {
                    el.border_1()
                        .border_color(color.opacity(if is_dark { 0.45 } else { 0.20 }))
                })
                .hover(move |s| s.bg(primary_hover))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .font_medium()
                .text_color(primary_fg)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_edit_form(&customer_for_edit, window, cx);
                }))
                .child("Editar"),
        );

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
            card_bg,
            card_border,
        ))
        .child(stat_card(
            "Total pagado",
            format_colones(&customer.total_paid),
            paid_color,
            muted_fg,
            card_bg,
            card_border,
        ))
        .child(stat_card(
            "Debe",
            format_colones(&customer.total_owed),
            owed_color,
            muted_fg,
            card_bg,
            card_border,
        ))
        .child(stat_card(
            "Envío por defecto",
            format_colones(&customer.default_shipping),
            if is_dark { accent } else { primary },
            muted_fg,
            card_bg,
            card_border,
        ));

    let details_card = div()
        .w_full()
        .rounded(px(18.))
        .p(px(20.))
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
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

    let invoices_section = div()
        .w_full()
        .rounded(px(18.))
        .p(px(20.))
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(title_fg)
                .child("Historial de facturas"),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted_fg)
                .child("Las facturas y pagos de este cliente aparecerán aquí en cuanto habilitemos el módulo de facturación."),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(header)
        .child(stats_row)
        .child(details_card)
        .child(invoices_section)
        .into_any_element()
}

fn non_empty_or(opt: Option<&str>, fallback: &str) -> String {
    opt.map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_string()
}
