use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, px, svg};
use gpui_pages::prelude::*;

use crate::components::card::card_surface;
use crate::components::icon_button::IconButton;

use super::CustomerDetailPage;
use super::invoices::render_invoices;
use super::overview::render_overview;
use super::purchases::render_purchases;
use super::tabs::{CustomerTab, render_tabs};

pub(super) fn render_detail(
    page: &CustomerDetailPage,
    window: &mut Window,
    cx: &mut Context<CustomerDetailPage>,
) -> AnyElement {
    let (title_fg, muted_fg, danger) = {
        let theme = cx.theme();
        (
            if theme.mode.is_dark() {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted_foreground,
            theme.danger,
        )
    };

    let back_btn = IconButton::new("cliente-detail-back", "icons/arrow-left.svg")
        .secondary()
        .size(px(40.))
        .icon_size(px(16.))
        .pill()
        .tooltip("Volver a clientes")
        .on_click(|_, window, cx| {
            if let Some(manager) = router(window, cx) {
                manager.update(cx, |m, cx| {
                    let _ = m.navigate("/clientes", cx);
                });
            }
        });

    let Some(customer) = page.customer.clone() else {
        let body: AnyElement = if page.customer_loading {
            div()
                .flex()
                .flex_col()
                .gap(px(18.))
                .child(Skeleton::new().w(px(260.)).h(px(36.)).rounded(px(10.)))
                .child(Skeleton::new().w(px(320.)).h(px(40.)).rounded(px(12.)))
                .child(
                    card_surface(cx)
                        .w_full()
                        .p(px(20.))
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(Skeleton::new().w(px(180.)).h(px(16.)).rounded(px(6.)))
                        .child(
                            Skeleton::new()
                                .secondary()
                                .w_full()
                                .h(px(52.))
                                .rounded(px(10.)),
                        ),
                )
                .child(
                    card_surface(cx)
                        .w_full()
                        .p(px(20.))
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(Skeleton::new().w(px(220.)).h(px(16.)).rounded(px(6.)))
                        .child(
                            Skeleton::new()
                                .secondary()
                                .w_full()
                                .h(px(110.))
                                .rounded(px(12.)),
                        ),
                )
                .into_any_element()
        } else {
            let err_msg = page
                .customer_error
                .clone()
                .unwrap_or_else(|| "No se pudo cargar el cliente".to_string());
            card_surface(cx)
                .w_full()
                .p(px(22.))
                .border_color(danger.opacity(0.35))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            div()
                                .size(px(40.))
                                .rounded(px(12.))
                                .bg(danger.opacity(0.14))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path("icons/info.svg")
                                        .size(px(18.))
                                        .text_color(danger),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(title_fg)
                                        .child("No se pudo cargar el cliente"),
                                )
                                .child(div().text_xs().text_color(muted_fg).child(err_msg)),
                        ),
                )
                .child(
                    IconButton::new("cliente-detail-retry", "icons/rotate-ccw.svg")
                        .primary()
                        .size(px(38.))
                        .icon_size(px(16.))
                        .pill()
                        .tooltip("Reintentar")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.fetch_billing_data(window, cx);
                        })),
                )
                .into_any_element()
        };

        return div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(div().flex().child(back_btn))
            .child(body)
            .into_any_element();
    };

    let customer_for_edit = customer.clone();
    let is_inactive = !customer.is_active;
    let tabs_bar = render_tabs(page, window, cx);

    let top_bar = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(back_btn)
                .child(tabs_bar),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(
                    IconButton::new("cliente-detail-refresh", "icons/rotate-ccw.svg")
                        .secondary()
                        .size(px(40.))
                        .icon_size(px(16.))
                        .pill()
                        .active(page.billing_loading)
                        .disabled(page.billing_loading)
                        .tooltip(if page.billing_loading {
                            "Actualizando datos..."
                        } else {
                            "Actualizar datos"
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.fetch_billing_data(window, cx);
                        })),
                )
                .child(
                    IconButton::new("cliente-detail-edit-btn", "icons/pencil.svg")
                        .primary()
                        .size(px(40.))
                        .icon_size(px(16.))
                        .pill()
                        .tooltip("Editar cliente")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_edit_form(&customer_for_edit, window, cx);
                        })),
                ),
        );

    let title_row = div()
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
        });

    let tab_content = match page.active_tab {
        CustomerTab::Inicio => render_overview(page, &customer, window, cx),
        CustomerTab::Compras => render_purchases(page, cx),
        CustomerTab::Facturas => render_invoices(page, cx),
    };

    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(top_bar)
        .child(title_row)
        .child(tab_content)
        .into_any_element()
}
