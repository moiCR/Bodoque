use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, InteractiveElement, StatefulInteractiveElement as _, px};
use gpui_pages::prelude::*;

use crate::api::customers::format_colones;
use crate::api::products::Product;
use crate::components::card::{card_surface, card_surface_hover};

use super::ProductosPage;

const CARD_STAGGER_MS: f32 = 30.0;
const CARD_FADE_MS: f32 = 240.0;
const MAX_STAGGER_CARDS: usize = 12;

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn card_entrance(idx: usize, elapsed_ms: f32) -> (f32, f32, bool) {
    let delay = idx.min(MAX_STAGGER_CARDS) as f32 * CARD_STAGGER_MS;
    let raw = ((elapsed_ms - delay) / CARD_FADE_MS).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    let done = elapsed_ms >= delay + CARD_FADE_MS;
    (eased, 10.0 * (1.0 - eased), done)
}

pub(super) fn render_product_card(
    idx: usize,
    product: Product,
    elapsed_ms: f32,
    reduce_motion: bool,
    cx: &mut Context<ProductosPage>,
) -> (AnyElement, bool) {
    let (is_dark, title_fg, muted, muted_fg, border, ring, accent, primary, danger) = {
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
            theme.danger,
        )
    };

    let hover_bg = card_surface_hover(cx);
    let (card_opacity, card_offset_y, done) = card_entrance(idx, elapsed_ms);
    let still_animating = !done && !reduce_motion;

    let is_inactive = !product.is_active;
    let code = product
        .code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let variant_line = product
        .variant_summary()
        .unwrap_or_else(|| "Sin variantes registradas".to_string());
    let price_text = format_colones(&product.default_price);
    let product_for_edit = product.clone();

    let el = card_surface(cx)
        .id(("producto-card", idx))
        .relative()
        .top(px(card_offset_y))
        .opacity(if is_inactive {
            card_opacity * 0.68
        } else {
            card_opacity
        })
        .w_full()
        .p(px(18.))
        .hover(move |s| s.bg(hover_bg).border_color(ring.opacity(0.65)))
        .cursor_pointer()
        .flex()
        .flex_col()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.open_edit_form(&product_for_edit, window, cx);
        }))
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
                        .child(product.name),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .when_some(code, |el, c| {
                            el.child(
                                div()
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded(px(8.))
                                    .bg(muted)
                                    .border_1()
                                    .border_color(border.opacity(0.6))
                                    .text_xs()
                                    .font_medium()
                                    .text_color(muted_fg)
                                    .child(c),
                            )
                        })
                        .when(is_inactive, |el| {
                            el.child(
                                div()
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded(px(8.))
                                    .bg(danger.opacity(0.14))
                                    .text_xs()
                                    .text_color(danger)
                                    .child("Inactivo"),
                            )
                        }),
                ),
        )
        .child(
            div()
                .mt(px(4.))
                .text_xs()
                .text_color(muted_fg)
                .truncate()
                .child(variant_line),
        )
        .child(div().my(px(14.)).w_full().h(px(1.)).bg(border.opacity(0.45)))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child("Precio predeterminado"),
                )
                .child(
                    div()
                        .text_base()
                        .font_bold()
                        .text_color(if is_dark { accent } else { primary })
                        .child(price_text),
                ),
        )
        .into_any_element();

    (el, still_animating)
}
