use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, StyledExt as _};
use gpui_kit::{
    AnyElement, InteractiveElement, StatefulInteractiveElement as _, black, px, svg, white,
};
use gpui_pages::prelude::*;

use crate::api::customers::format_colones;
use crate::components::field::{FIELD_RADIUS, integrated_field};
use crate::components::modal::Modal;

use super::CustomerDetailPage;

pub(super) fn render_purchase_modal(
    page: &CustomerDetailPage,
    window: &mut Window,
    cx: &mut Context<CustomerDetailPage>,
) -> Option<AnyElement> {
    let form = page.purchase_form.as_ref()?;

    let (is_dark, title_fg, muted, muted_fg, border, primary, accent, danger) = {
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
            theme.primary,
            theme.accent,
            theme.danger,
        )
    };
    let hover_bg = if is_dark {
        white().opacity(0.05)
    } else {
        black().opacity(0.03)
    };

    let saving = form.saving;
    let form_error = form.error.clone();
    let selected_pid = form.selected_product_id.clone();
    let dropdown_open = form.dropdown_open;
    let catalog = page.catalog_products.clone();
    let has_products = !catalog.is_empty();
    let catalog_loading = page.catalog_loading;

    let selected_product = selected_pid
        .as_deref()
        .and_then(|pid| catalog.iter().find(|p| p.id == pid))
        .cloned();

    let qty_state = form.qty_input.clone();
    let date_state = form.date_input.clone();
    let note_state = form.note_input.clone();

    let qty_val: i32 = qty_state
        .read(cx)
        .value()
        .trim()
        .parse::<i32>()
        .unwrap_or(1)
        .max(1);

    let qty_field = integrated_field(
        "purchase-qty",
        "Cantidad",
        &qty_state,
        false,
        window,
        &mut *cx,
    );
    let date_field = integrated_field(
        "purchase-date",
        "Fecha (YYYY-MM-DD)",
        &date_state,
        false,
        window,
        &mut *cx,
    );
    let note_field = integrated_field(
        "purchase-note",
        "Nota (opcional)",
        &note_state,
        false,
        window,
        &mut *cx,
    );

    let body_content = if !has_products && catalog_loading {
        div()
            .w_full()
            .rounded(px(14.))
            .px(px(16.))
            .py(px(28.))
            .bg(muted)
            .border_1()
            .border_color(border.opacity(0.6))
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .text_color(muted_fg)
            .child("Cargando productos del catálogo...")
            .into_any_element()
    } else if !has_products {
        div()
            .w_full()
            .rounded(px(16.))
            .px(px(20.))
            .py(px(26.))
            .bg(muted)
            .border_1()
            .border_color(border.opacity(0.75))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .size(px(44.))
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
                    .child("No hay productos en la base de datos"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted_fg)
                    .child("Para registrar una compra debes crear al menos un producto primero en la sección de Productos."),
            )
            .into_any_element()
    } else {
        let trigger_border = if dropdown_open {
            accent.opacity(0.75)
        } else {
            border.opacity(0.85)
        };
        let trigger_bg = if is_dark {
            white().opacity(0.03)
        } else {
            black().opacity(0.02)
        };

        let trigger_content = if let Some(ref prod) = selected_product {
            let mut sub_parts = Vec::new();
            if let Some(code) = prod.code.as_deref().filter(|s| !s.trim().is_empty()) {
                sub_parts.push(code.to_string());
            }
            if let Some(var) = prod.variant_summary() {
                sub_parts.push(var);
            }
            let sub_line = sub_parts.join(" · ");

            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(title_fg)
                                .truncate()
                                .child(prod.name.clone()),
                        )
                        .when(!sub_line.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .truncate()
                                    .child(sub_line),
                            )
                        }),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .font_semibold()
                        .text_color(if is_dark { accent } else { primary })
                        .child(format_colones(&prod.default_price)),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .min_w_0()
                .text_sm()
                .text_color(muted_fg)
                .child("Seleccionar producto...")
                .into_any_element()
        };

        let mut options_list = div()
            .id("purchase-product-options")
            .w_full()
            .max_h(px(210.))
            .overflow_y_scrollbar()
            .rounded(px(12.))
            .bg(if is_dark {
                white().opacity(0.03)
            } else {
                black().opacity(0.015)
            })
            .border_1()
            .border_color(border.opacity(0.85))
            .p(px(4.))
            .flex()
            .flex_col()
            .gap(px(2.));

        for (i, prod) in catalog.into_iter().enumerate() {
            let is_sel = selected_pid.as_deref() == Some(prod.id.as_str());
            let pid_click = prod.id.clone();

            let mut sub_parts = Vec::new();
            if let Some(code) = prod.code.as_deref().filter(|s| !s.trim().is_empty()) {
                sub_parts.push(code.to_string());
            }
            if let Some(var) = prod.variant_summary() {
                sub_parts.push(var);
            }
            let sub_line = sub_parts.join(" · ");

            options_list = options_list.child(
                div()
                    .id(("purchase-product-opt", i))
                    .w_full()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(9.))
                    .bg(if is_sel {
                        primary.opacity(if is_dark { 0.28 } else { 0.12 })
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .hover(move |s| s.bg(hover_bg))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_catalog_product(pid_click.clone(), cx);
                    }))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_medium()
                                    .text_color(title_fg)
                                    .truncate()
                                    .child(prod.name),
                            )
                            .when(!sub_line.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(muted_fg)
                                        .truncate()
                                        .child(sub_line),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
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
                                        .text_color(if is_dark { accent } else { primary }),
                                )
                            }),
                    ),
            );
        }

        let select_box = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .id("purchase-product-trigger")
                    .w_full()
                    .rounded(px(FIELD_RADIUS))
                    .px(px(14.))
                    .py(px(10.))
                    .bg(trigger_bg)
                    .border_1()
                    .border_color(trigger_border)
                    .hover(move |s| s.bg(hover_bg))
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_product_dropdown(cx);
                    }))
                    .child(
                        div()
                            .text_xs()
                            .font_medium()
                            .text_color(muted_fg)
                            .child("Producto"),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(10.))
                            .child(trigger_content)
                            .child(
                                svg()
                                    .path("icons/chevron-down.svg")
                                    .size(px(14.))
                                    .text_color(muted_fg),
                            ),
                    ),
            )
            .when(dropdown_open, |el| el.child(options_list));

        let total_preview = selected_product.as_ref().map(|prod| {
            let unit = prod.default_price.trim().parse::<f64>().unwrap_or(0.0);
            let total_str = format!("{:.2}", unit * f64::from(qty_val));
            div()
                .rounded(px(14.))
                .px(px(14.))
                .py(px(10.))
                .bg(muted)
                .border_1()
                .border_color(border.opacity(0.6))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(format!("{qty_val} × {}", format_colones(&prod.default_price))),
                )
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(title_fg)
                        .child(format!("Total: {}", format_colones(&total_str))),
                )
        });

        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(select_box)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(10.))
                    .child(div().flex_1().min_w_0().child(qty_field))
                    .child(div().flex_1().min_w_0().child(date_field)),
            )
            .child(note_field)
            .children(total_preview)
            .when_some(form_error, |el, msg| {
                el.child(
                    div()
                        .rounded(px(FIELD_RADIUS))
                        .px(px(14.))
                        .py(px(10.))
                        .bg(danger.opacity(0.10))
                        .border_1()
                        .border_color(danger.opacity(0.28))
                        .text_xs()
                        .text_color(danger)
                        .child(msg),
                )
            })
            .into_any_element()
    };

    let entity = cx.entity().clone();
    let entity_cancel = entity.clone();

    let footer_content = if !has_products && catalog_loading {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .child(
                Button::new("purchase-modal-cancel")
                    .secondary()
                    .rounded(px(24.))
                    .label("Cancelar")
                    .on_click(move |_, _, cx| {
                        entity_cancel.update(cx, |this, cx| this.close_purchase_form(cx));
                    }),
            )
    } else if !has_products {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .child(
                Button::new("purchase-modal-cancel")
                    .secondary()
                    .rounded(px(24.))
                    .label("Cerrar")
                    .on_click(move |_, _, cx| {
                        entity_cancel.update(cx, |this, cx| this.close_purchase_form(cx));
                    }),
            )
            .child(
                Button::new("purchase-modal-go-products")
                    .primary()
                    .rounded(px(24.))
                    .label("Ir a Productos")
                    .on_click(|_, window, cx| {
                        if let Some(manager) = router(window, cx) {
                            manager.update(cx, |m, cx| {
                                let _ = m.navigate("/productos", cx);
                            });
                        }
                    }),
            )
    } else {
        let can_submit = selected_product.is_some() && !saving;
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .child(
                Button::new("purchase-modal-cancel")
                    .secondary()
                    .rounded(px(24.))
                    .label("Cancelar")
                    .on_click(move |_, _, cx| {
                        entity_cancel.update(cx, |this, cx| this.close_purchase_form(cx));
                    }),
            )
            .child(
                Button::new("purchase-modal-save")
                    .primary()
                    .rounded(px(24.))
                    .disabled(!can_submit)
                    .label(if saving {
                        "Guardando..."
                    } else {
                        "Agregar compra"
                    })
                    .loading(saving)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.submit_purchase(window, cx);
                    })),
            )
    };

    let modal = Modal::new("cliente-purchase-modal")
        .open(true)
        .width(px(500.))
        .max_height(px(620.))
        .title("Registrar compra")
        .icon("icons/package.svg")
        .on_close(move |_window, cx| {
            entity.update(cx, |this, cx| this.close_purchase_form(cx));
        })
        .footer(footer_content)
        .child(body_content)
        .into_any_element();

    Some(modal)
}

pub(super) fn render_purchase_payment_modal(
    page: &CustomerDetailPage,
    window: &mut Window,
    cx: &mut Context<CustomerDetailPage>,
) -> Option<AnyElement> {
    let form = page.purchase_payment_form.as_ref()?;

    let (is_dark, title_fg, muted, muted_fg, border, primary, accent, danger) = {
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
            theme.primary,
            theme.accent,
            theme.danger,
        )
    };

    let saving = form.saving;
    let form_error = form.error.clone();
    let desc = form.description.clone();
    let total_str = format_colones(&form.line_total);
    let remaining_str = format_colones(&form.remaining_amount);
    let selected_method = form.method;

    let amount_state = form.amount_input.clone();
    let reference_state = form.reference_input.clone();
    let notes_state = form.notes_input.clone();

    let amount_field = integrated_field(
        "purchase-pay-amount",
        "Monto a abonar (₡)",
        &amount_state,
        false,
        window,
        &mut *cx,
    );
    let reference_field = integrated_field(
        "purchase-pay-ref",
        "Referencia / comprobante (opcional)",
        &reference_state,
        false,
        window,
        &mut *cx,
    );
    let notes_field = integrated_field(
        "purchase-pay-notes",
        "Notas (opcional)",
        &notes_state,
        false,
        window,
        &mut *cx,
    );

    let methods = [
        ("sinpe", "SINPE"),
        ("transfer", "Transferencia"),
        ("cash", "Efectivo"),
        ("card", "Tarjeta"),
        ("other", "Otro"),
    ];
    let mut method_row = div().flex().flex_row().flex_wrap().gap(px(6.));
    for (idx, (key, label)) in methods.iter().enumerate() {
        let is_sel = selected_method == *key;
        let key_val = *key;
        method_row = method_row.child(
            div()
                .id(("purchase-pay-method", idx))
                .px(px(12.))
                .py(px(6.))
                .rounded(px(24.))
                .bg(if is_sel {
                    primary.opacity(if is_dark { 0.35 } else { 0.14 })
                } else {
                    muted
                })
                .border_1()
                .border_color(if is_sel {
                    accent.opacity(0.6)
                } else {
                    border.opacity(0.6)
                })
                .cursor_pointer()
                .text_xs()
                .font_medium()
                .text_color(if is_sel { title_fg } else { muted_fg })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_purchase_payment_method(key_val, cx);
                }))
                .child(*label),
        );
    }

    let entity = cx.entity().clone();
    let entity_cancel = entity.clone();

    let modal = Modal::new("cliente-purchase-pay-modal")
        .open(true)
        .width(px(460.))
        .max_height(px(580.))
        .title(format!("Abonar — {desc}"))
        .icon("icons/file-text.svg")
        .on_close(move |_window, cx| {
            entity.update(cx, |this, cx| this.close_purchase_payment_form(cx));
        })
        .footer(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .child(
                    Button::new("purchase-pay-modal-cancel")
                        .secondary()
                        .rounded(px(24.))
                        .label("Cancelar")
                        .on_click(move |_, _, cx| {
                            entity_cancel.update(cx, |this, cx| {
                                this.close_purchase_payment_form(cx);
                            });
                        }),
                )
                .child(
                    Button::new("purchase-pay-modal-save")
                        .primary()
                        .rounded(px(24.))
                        .label(if saving {
                            "Guardando..."
                        } else {
                            "Registrar abono"
                        })
                        .loading(saving)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.submit_purchase_payment(window, cx);
                        })),
                ),
        )
        .child(
            div()
                .rounded(px(14.))
                .p(px(12.))
                .bg(muted)
                .text_xs()
                .text_color(title_fg)
                .child(format!(
                    "Total compra: {total_str}  ·  Saldo pendiente: {remaining_str}"
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(muted_fg)
                        .child("Método de pago"),
                )
                .child(method_row),
        )
        .child(amount_field)
        .child(reference_field)
        .child(notes_field)
        .when_some(form_error, |el, msg| {
            el.child(
                div()
                    .rounded(px(FIELD_RADIUS))
                    .px(px(14.))
                    .py(px(10.))
                    .bg(danger.opacity(0.10))
                    .border_1()
                    .border_color(danger.opacity(0.28))
                    .text_xs()
                    .text_color(danger)
                    .child(msg),
            )
        })
        .into_any_element();

    Some(modal)
}
