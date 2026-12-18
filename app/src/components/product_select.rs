use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Spring, Transition, spring, transition};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, BoxShadow, ElementId, Entity, Focusable as _, InteractiveElement, MouseButton,
    StatefulInteractiveElement as _, black, point, px, svg, transparent_black, white,
};
use gpui_pages::prelude::*;

use crate::api::customers::format_colones;
use crate::api::products::Product;
use crate::components::card::card_colors;
use crate::components::field::{FIELD_HEIGHT, FIELD_RADIUS};

const OPTION_ROW_HEIGHT: f32 = 50.0;
const EMPTY_LIST_HEIGHT: f32 = 64.0;
const MAX_LIST_HEIGHT: f32 = 224.0;

pub fn format_product_selection_label(product: &Product) -> String {
    match product
        .code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(code) => format!("{code} · {}", product.name),
        None => product.name.clone(),
    }
}

fn match_rank(product: &Product, needle: &str) -> Option<u8> {
    let code_lower = product
        .code
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default();
    if !code_lower.is_empty() {
        if code_lower == needle {
            return Some(0);
        }
        if code_lower.starts_with(needle) {
            return Some(1);
        }
        if code_lower.contains(needle) {
            return Some(2);
        }
    }

    let name_lower = product.name.trim().to_lowercase();
    if name_lower.starts_with(needle) {
        return Some(3);
    }
    if name_lower.contains(needle) {
        return Some(4);
    }

    let variant_hit = [
        product.color.as_deref(),
        product.size.as_deref(),
        product.design_ref.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|part| part.to_lowercase().contains(needle));

    variant_hit.then_some(5)
}

pub fn filter_products_by_code<'a>(products: &'a [Product], query: &str) -> Vec<&'a Product> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return products.iter().collect();
    }

    let mut ranked: Vec<(u8, &'a Product)> = products
        .iter()
        .filter_map(|product| match_rank(product, &needle).map(|rank| (rank, product)))
        .collect();

    ranked.sort_by(|(ra, a), (rb, b)| {
        ra.cmp(rb)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });

    ranked.into_iter().map(|(_, product)| product).collect()
}

pub fn combo_target_height(open: bool, results_count: usize) -> f32 {
    if !open {
        return FIELD_HEIGHT;
    }
    let list_h = if results_count == 0 {
        EMPTY_LIST_HEIGHT
    } else {
        (results_count as f32 * OPTION_ROW_HEIGHT + 12.0).min(MAX_LIST_HEIGHT)
    };
    FIELD_HEIGHT + 1.0 + list_h
}

pub type ProductSelectAction = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
pub type ProductSelectPick = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

pub struct ProductSelectProps<'a> {
    pub instance_id: u64,
    pub search_input: &'a Entity<InputState>,
    pub selected_product: Option<&'a Product>,
    pub products: &'a [Product],
    pub open: bool,
    pub disabled: bool,
    pub on_toggle: ProductSelectAction,
    pub on_clear: ProductSelectAction,
    pub on_select: ProductSelectPick,
}

pub fn render_product_search_select(
    props: ProductSelectProps<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let focus_handle = props.search_input.read(cx).focus_handle(cx);
    let is_focused = focus_handle.is_focused(window);
    let raw_query = props.search_input.read(cx).value().to_string();

    let selected_label = props.selected_product.map(format_product_selection_label);
    let effective_query = if selected_label.as_deref() == Some(raw_query.trim()) {
        ""
    } else {
        raw_query.as_str()
    };

    let filtered = filter_products_by_code(props.products, effective_query);
    let target_h = combo_target_height(props.open, filtered.len());
    let reduce_motion = cx.reduce_motion();

    let (raised, surface, border_base) = card_colors(cx);
    let (is_dark, title_fg, muted_fg, ring, accent, primary) = {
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
            theme.ring,
            theme.accent,
            theme.primary,
        )
    };

    let active_accent = if is_dark { accent } else { primary };
    let target_border = if props.open || is_focused {
        ring.opacity(0.9)
    } else {
        border_base.opacity(0.85)
    };
    let target_bg = if props.open {
        raised
    } else if is_focused {
        surface
    } else {
        surface.opacity(if is_dark { 0.92 } else { 0.96 })
    };
    let target_label_fg = if props.open || is_focused {
        active_accent
    } else {
        muted_fg
    };

    let (animated_h, animated_border, animated_bg, animated_label_fg, list_alpha, chevron_lift) =
        if reduce_motion {
            let alpha = if props.open { 1.0 } else { 0.0 };
            (
                target_h,
                target_border,
                target_bg,
                target_label_fg,
                alpha,
                if props.open { 1.0 } else { 0.0 },
            )
        } else {
            let h: f32 = spring(
                ElementId::NamedInteger("product-combo-h".into(), props.instance_id),
                px(target_h),
                Spring::new(Duration::from_millis(320))
                    .with_damping(0.84)
                    .with_epsilon(0.25),
                window,
                cx,
            )
            .into();
            let policy = Transition::new(Duration::from_millis(190));
            let animated_border = transition(
                ElementId::NamedInteger("product-combo-border".into(), props.instance_id),
                target_border,
                policy.clone(),
                window,
                cx,
            );
            let animated_bg = transition(
                ElementId::NamedInteger("product-combo-bg".into(), props.instance_id),
                target_bg,
                policy.clone(),
                window,
                cx,
            );
            let animated_label_fg = transition(
                ElementId::NamedInteger("product-combo-label".into(), props.instance_id),
                target_label_fg,
                policy,
                window,
                cx,
            );
            let alpha_px: f32 = transition(
                ElementId::NamedInteger("product-combo-alpha".into(), props.instance_id),
                px(if props.open { 1000.0 } else { 0.0 }),
                Transition::new(Duration::from_millis(if props.open { 210 } else { 110 })),
                window,
                cx,
            )
            .into();
            let alpha = (alpha_px / 1000.0).clamp(0.0, 1.0);
            (
                h.max(FIELD_HEIGHT),
                animated_border,
                animated_bg,
                animated_label_fg,
                alpha,
                alpha,
            )
        };

    let hover_bg = if is_dark {
        white().opacity(0.06)
    } else {
        black().opacity(0.04)
    };
    let show_clear = !raw_query.trim().is_empty() || props.selected_product.is_some();
    let selected_id = props.selected_product.map(|p| p.id.clone());
    let selected_price = props
        .selected_product
        .map(|p| format_colones(&p.default_price));

    let on_clear = props.on_clear;
    let on_toggle = props.on_toggle;
    let on_select = props.on_select;
    let disabled = props.disabled;
    let input_focus = focus_handle.clone();

    let header_row = div()
        .id("product-combo-input-box")
        .w_full()
        .h(px(FIELD_HEIGHT))
        .flex_shrink_0()
        .px(px(14.))
        .py(px(8.))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if !disabled {
                input_focus.focus(window, cx);
            }
        })
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path("icons/search.svg")
                        .size(px(15.))
                        .text_color(animated_label_fg),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(1.))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(animated_label_fg)
                                .child("Producto (código o nombre)"),
                        )
                        .when_some(selected_price, |el, price_label| {
                            el.child(
                                div()
                                    .flex_shrink_0()
                                    .px(px(6.))
                                    .py(px(1.))
                                    .rounded(px(999.))
                                    .bg(active_accent.opacity(0.14))
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(active_accent)
                                    .child(price_label),
                            )
                        }),
                )
                .child(Input::new(props.search_input).appearance(false).p_0()),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(2.))
                .when(show_clear && !disabled, |el| {
                    el.child(
                        div()
                            .id("product-combo-clear")
                            .size(px(26.))
                            .rounded(px(8.))
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(move |_, window, cx| {
                                on_clear(window, cx);
                            })
                            .child(
                                svg()
                                    .path("icons/close.svg")
                                    .size(px(13.))
                                    .text_color(muted_fg),
                            ),
                    )
                })
                .child(
                    div()
                        .id("product-combo-toggle")
                        .size(px(26.))
                        .rounded(px(8.))
                        .when(!disabled, |el| {
                            el.cursor_pointer()
                                .hover(move |s| s.bg(hover_bg))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_click(move |_, window, cx| {
                                    on_toggle(window, cx);
                                })
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path("icons/chevron-down.svg")
                                .size(px(14.))
                                .text_color(if chevron_lift > 0.5 {
                                    active_accent
                                } else {
                                    muted_fg
                                }),
                        ),
                ),
        );

    let show_options = list_alpha > 0.01 || props.open;
    let options_section = show_options.then(|| {
        let mut list = div()
            .id("purchase-product-options")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .p(px(6.))
            .flex()
            .flex_col()
            .gap(px(2.));

        if filtered.is_empty() {
            list = list.child(
                div()
                    .w_full()
                    .py(px(18.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(muted_fg)
                    .child("Sin productos para esa búsqueda"),
            );
        } else {
            for (idx, prod) in filtered.into_iter().enumerate() {
                let is_sel = selected_id.as_deref() == Some(prod.id.as_str());
                let pid = prod.id.clone();
                let select_cb = on_select.clone();
                let code_pill = prod
                    .code
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);
                let variant = prod.variant_summary();

                list = list.child(
                    div()
                        .id(("purchase-product-opt", idx))
                        .w_full()
                        .min_h(px(46.))
                        .px(px(10.))
                        .py(px(7.))
                        .rounded(px(10.))
                        .bg(if is_sel {
                            primary.opacity(if is_dark { 0.24 } else { 0.12 })
                        } else {
                            transparent_black()
                        })
                        .hover(move |s| s.bg(hover_bg))
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .on_click(move |_, window, cx| {
                            select_cb(pid.clone(), window, cx);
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
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.))
                                        .when_some(code_pill, |el, code| {
                                            el.child(
                                                div()
                                                    .flex_shrink_0()
                                                    .px(px(6.))
                                                    .py(px(1.))
                                                    .rounded(px(6.))
                                                    .bg(active_accent.opacity(0.14))
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(active_accent)
                                                    .child(code),
                                            )
                                        })
                                        .child(
                                            div()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_sm()
                                                .font_medium()
                                                .text_color(title_fg)
                                                .child(prod.name.clone()),
                                        ),
                                )
                                .when_some(variant, |el, var_text| {
                                    el.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .truncate()
                                            .child(var_text),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_semibold()
                                        .text_color(title_fg)
                                        .child(format_colones(&prod.default_price)),
                                )
                                .when(is_sel, |el| {
                                    el.child(
                                        svg()
                                            .path("icons/check.svg")
                                            .size(px(13.))
                                            .text_color(active_accent),
                                    )
                                }),
                        ),
                );
            }
        }

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .opacity(list_alpha)
            .child(div().w_full().h(px(1.)).bg(border_base.opacity(0.55)))
            .child(list)
    });

    let shadows = if props.open || animated_h > FIELD_HEIGHT + 2.0 {
        vec![
            BoxShadow {
                color: black().opacity(if is_dark { 0.52 } else { 0.16 }),
                offset: point(px(0.), px(12.)),
                blur_radius: px(28.),
                spread_radius: px(-2.),
                inset: false,
            },
            BoxShadow {
                color: black().opacity(if is_dark { 0.28 } else { 0.06 }),
                offset: point(px(0.), px(2.)),
                blur_radius: px(8.),
                spread_radius: px(0.),
                inset: false,
            },
        ]
    } else {
        Vec::new()
    };

    div()
        .id("product-combo-shell")
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(animated_h))
        .rounded(px(FIELD_RADIUS))
        .bg(animated_bg)
        .border_1()
        .border_color(animated_border)
        .shadow(shadows)
        .overflow_hidden()
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(|_, _, cx| {
            cx.stop_propagation();
        })
        .child(header_row)
        .children(options_section)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{combo_target_height, filter_products_by_code, format_product_selection_label};
    use crate::api::products::Product;
    use crate::components::field::FIELD_HEIGHT;

    fn sample(id: &str, code: Option<&str>, name: &str) -> Product {
        Product {
            id: id.to_string(),
            code: code.map(str::to_string),
            name: name.to_string(),
            color: None,
            size: None,
            design_ref: None,
            default_price: "5000.00".to_string(),
            is_active: true,
        }
    }

    #[test]
    fn ranks_exact_code_then_prefix_then_contains_then_name() {
        let catalog = vec![
            sample("1", Some("XX-999"), "Bolso AB1"),
            sample("2", Some("ZZAB10"), "Cartera"),
            sample("3", Some("AB123"), "Zapato"),
            sample("4", Some("AB1"), "Gorra"),
        ];

        let ranked = filter_products_by_code(&catalog, "ab1");
        let ids: Vec<&str> = ranked.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, vec!["4", "3", "2", "1"]);

        let all = filter_products_by_code(&catalog, "   ");
        assert_eq!(all.len(), 4);
    }

    #[test]
    fn formats_label_and_clamps_combo_height() {
        let with_code = sample("1", Some("B-20"), "Bolso negro");
        let without_code = sample("2", None, "Camisa lisa");
        assert_eq!(
            format_product_selection_label(&with_code),
            "B-20 · Bolso negro"
        );
        assert_eq!(format_product_selection_label(&without_code), "Camisa lisa");

        assert_eq!(combo_target_height(false, 10), FIELD_HEIGHT);
        assert!(combo_target_height(true, 0) > FIELD_HEIGHT);
        assert_eq!(combo_target_height(true, 20), FIELD_HEIGHT + 1.0 + 224.0);
    }
}
