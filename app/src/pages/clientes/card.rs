use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, InteractiveElement, StatefulInteractiveElement as _, px};
use gpui_pages::prelude::*;

use crate::api::customers::{Customer, format_colones, is_positive_amount};

use super::ClientesPage;

const CARD_STAGGER_MS: f32 = 30.0;
const CARD_FADE_MS: f32 = 240.0;
const MAX_STAGGER_CARDS: usize = 12;

pub(super) fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub(super) fn card_entrance(idx: usize, elapsed_ms: f32) -> (f32, f32, bool) {
    let delay = idx.min(MAX_STAGGER_CARDS) as f32 * CARD_STAGGER_MS;
    let raw = ((elapsed_ms - delay) / CARD_FADE_MS).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    let done = elapsed_ms >= delay + CARD_FADE_MS;
    (eased, 10.0 * (1.0 - eased), done)
}

fn metric_cell(
    label: &'static str,
    value: String,
    value_color: gpui_kit::Hsla,
    label_color: gpui_kit::Hsla,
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

pub(super) fn render_customer_card(
    idx: usize,
    customer: Customer,
    elapsed_ms: f32,
    reduce_motion: bool,
    cx: &mut Context<ClientesPage>,
) -> (AnyElement, bool) {
    let (is_dark, title_fg, surface, muted_fg, border, ring, success, warning, danger) = {
        let theme = cx.theme();
        let is_dark = theme.mode.is_dark();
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
            theme.ring,
            theme.success,
            theme.warning,
            theme.danger,
        )
    };

    let card_bg = surface.opacity(if is_dark { 0.44 } else { 0.88 });
    let card_hover_bg = surface.opacity(if is_dark { 0.76 } else { 1.0 });
    let card_border = border.opacity(if is_dark { 0.72 } else { 0.85 });

    let (card_opacity, card_offset_y, done) = card_entrance(idx, elapsed_ms);
    let still_animating = !done && !reduce_motion;

    let customer_id = customer.id;
    let is_inactive = !customer.is_active;
    let address = customer
        .address
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Sin dirección")
        .to_string();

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

    let el = div()
        .id(("cliente-card", idx))
        .relative()
        .top(px(card_offset_y))
        .opacity(if is_inactive {
            card_opacity * 0.68
        } else {
            card_opacity
        })
        .w_full()
        .rounded(px(16.))
        .p(px(18.))
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .hover(move |s| s.bg(card_hover_bg).border_color(ring.opacity(0.65)))
        .cursor_pointer()
        .flex()
        .flex_col()
        .on_click(move |_, window, cx| {
            if let Some(manager) = router(window, cx) {
                let target = format!("/clientes/{customer_id}");
                manager.update(cx, |m, cx| {
                    let _ = m.navigate(target, cx);
                });
            }
        })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_base()
                        .font_semibold()
                        .text_color(title_fg)
                        .truncate()
                        .child(customer.name),
                )
                .when(is_inactive, |el| {
                    el.child(
                        div()
                            .flex_shrink_0()
                            .px(px(7.))
                            .py(px(1.5))
                            .rounded(px(6.))
                            .bg(danger.opacity(0.14))
                            .text_xs()
                            .text_color(danger)
                            .child("Inactivo"),
                    )
                }),
        )
        .child(
            div()
                .mt(px(4.))
                .text_xs()
                .text_color(muted_fg)
                .truncate()
                .child(address),
        )
        .child(div().my(px(14.)).w_full().h(px(1.)).bg(border.opacity(0.45)))
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(3)
                .gap(px(10.))
                .child(metric_cell(
                    "Productos",
                    customer.products_count.to_string(),
                    title_fg,
                    muted_fg,
                ))
                .child(metric_cell(
                    "Pagado",
                    format_colones(&customer.total_paid),
                    paid_color,
                    muted_fg,
                ))
                .child(metric_cell(
                    "Debe",
                    format_colones(&customer.total_owed),
                    owed_color,
                    muted_fg,
                )),
        )
        .into_any_element();

    (el, still_animating)
}
