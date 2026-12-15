use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, InteractiveElement, StatefulInteractiveElement as _, black, px, svg, white};
use gpui_pages::prelude::*;

use crate::ui::UiExt;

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
    let (
        is_dark,
        title_fg,
        surface,
        muted_fg,
        border,
        primary,
        primary_fg,
        primary_border,
        primary_hover,
        accent,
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
            theme.primary,
            theme.primary_foreground,
            ui.primary_border(mode),
            theme.primary_hover,
            theme.accent,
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

    let customer = page.customer.clone();

    let customer_for_edit = customer.clone();
    let is_inactive = !customer.is_active;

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

    let tabs_bar = render_tabs(page, window, cx);

    let tab_content = match page.active_tab {
        CustomerTab::Inicio => render_overview(page, &customer, window, cx),
        CustomerTab::Compras => render_purchases(page, cx),
        CustomerTab::Facturas => render_invoices(page, cx),
    };

    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(header)
        .child(tabs_bar)
        .when_some(page.toast.clone(), |el, msg| {
            el.child(
                div()
                    .rounded(px(12.))
                    .px(px(14.))
                    .py(px(10.))
                    .bg(primary.opacity(if is_dark { 0.25 } else { 0.12 }))
                    .border_1()
                    .border_color(accent.opacity(0.35))
                    .text_xs()
                    .text_color(title_fg)
                    .child(msg),
            )
        })
        .child(tab_content)
        .into_any_element()
}
