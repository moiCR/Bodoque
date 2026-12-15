use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, InteractiveElement, StatefulInteractiveElement as _, px, svg};
use gpui_pages::prelude::*;

use crate::api::customers::{format_colones, is_positive_amount};
use crate::components::field::integrated_field;
use crate::components::icon_button::IconButton;
use crate::components::modal::Modal;

use super::FacturasPage;

const PAYMENT_METHODS: [(&str, &str); 5] = [
    ("sinpe", "SINPE"),
    ("transfer", "Transferencia"),
    ("cash", "Efectivo"),
    ("card", "Tarjeta"),
    ("other", "Otro"),
];

pub(super) fn render_generate_batch_modal(
    page: &FacturasPage,
    window: &mut Window,
    cx: &mut Context<FacturasPage>,
) -> Option<AnyElement> {
    let form = page.generate_form.as_ref()?;

    let (is_dark, title_fg, muted, muted_fg, border, primary, primary_fg, accent, danger) = {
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
            theme.primary_foreground,
            theme.accent,
            theme.danger,
        )
    };

    let saving = form.saving;
    let preview_loading = form.preview_loading;
    let all_selected =
        !form.candidates.is_empty() && form.selected_customer_ids.len() == form.candidates.len();

    let mut selected_customers = 0usize;
    let mut selected_items = 0i64;
    let mut selected_cents = 0i64;
    for cand in &form.candidates {
        if form.selected_customer_ids.contains(&cand.customer_id) {
            selected_customers += 1;
            selected_items += cand.items_count;
            let normalized = cand.total.replace(',', "");
            if let Ok(val) = normalized.trim().parse::<f64>() {
                selected_cents += (val * 100.0).round() as i64;
            }
        }
    }
    let selected_total_str = format!("{:.2}", selected_cents as f64 / 100.0);

    let name_field = integrated_field(
        "global-batch-name",
        "Nombre del corte (opcional)",
        &form.name_input.clone(),
        false,
        window,
        &mut *cx,
    );
    let issue_field = integrated_field(
        "global-batch-issue",
        "Fecha de emisión (corte)",
        &form.issue_date_input.clone(),
        false,
        window,
        &mut *cx,
    );
    let due_field = integrated_field(
        "global-batch-due",
        "Fecha de vencimiento",
        &form.due_date_input.clone(),
        false,
        window,
        &mut *cx,
    );
    let notes_field = integrated_field(
        "global-batch-notes",
        "Notas generales (opcional)",
        &form.notes_input.clone(),
        false,
        window,
        &mut *cx,
    );

    let preview_body: AnyElement = if preview_loading {
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(Skeleton::new().w_full().h(px(42.)).rounded(px(12.)))
            .child(Skeleton::new().secondary().w_full().h(px(42.)).rounded(px(12.)))
            .into_any_element()
    } else if let Some(err) = form.preview_error.as_ref() {
        div()
            .rounded(px(12.))
            .p(px(12.))
            .bg(danger.opacity(0.14))
            .text_xs()
            .text_color(danger)
            .child(err.clone())
            .into_any_element()
    } else if form.candidates.is_empty() {
        div()
            .rounded(px(12.))
            .p(px(14.))
            .bg(muted)
            .text_xs()
            .text_color(muted_fg)
            .child("No hay clientes con compras pendientes hasta la fecha de emisión.")
            .into_any_element()
    } else {
        let mut list = div().flex().flex_col().gap(px(6.));
        for (idx, cand) in form.candidates.iter().enumerate() {
            let is_checked = form.selected_customer_ids.contains(&cand.customer_id);
            let cid = cand.customer_id.clone();
            let subtitle = format!(
                "{} producto(s) · Desde {} · Envío {}",
                cand.items_count,
                cand.period_start,
                format_colones(&cand.shipping_cost)
            );
            let amount_label = if is_positive_amount(&cand.prepaid_amount) {
                format!(
                    "{} (Abono {})",
                    format_colones(&cand.total),
                    format_colones(&cand.prepaid_amount)
                )
            } else {
                format_colones(&cand.total)
            };

            list = list.child(
                div()
                    .id(("global-preview-customer", idx))
                    .rounded(px(12.))
                    .px(px(12.))
                    .py(px(10.))
                    .bg(if is_checked {
                        primary.opacity(if is_dark { 0.22 } else { 0.10 })
                    } else {
                        muted
                    })
                    .border_1()
                    .border_color(if is_checked {
                        accent.opacity(0.55)
                    } else {
                        border.opacity(0.6)
                    })
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_customer_selected(cid.clone(), cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_row()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .size(px(18.))
                                    .rounded(px(6.))
                                    .bg(if is_checked { primary } else { muted })
                                    .border_1()
                                    .border_color(if is_checked { primary } else { border })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .when(is_checked, |el| {
                                        el.child(
                                            svg()
                                                .path("icons/check.svg")
                                                .size(px(12.))
                                                .text_color(primary_fg),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(title_fg)
                                            .truncate()
                                            .child(cand.customer_name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .truncate()
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .font_semibold()
                            .text_color(title_fg)
                            .child(amount_label),
                    ),
            );
        }
        list.into_any_element()
    };

    let entity = cx.entity().clone();
    let entity_cancel = entity.clone();

    let modal = Modal::new("facturas-generate-batch-modal")
        .open(true)
        .width(px(560.))
        .max_height(px(660.))
        .title("Generar corte global (2×2)")
        .icon("icons/file-text.svg")
        .on_close(move |_window, cx| {
            entity.update(cx, |this, cx| this.close_generate_form(cx));
        })
        .footer(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(
                    div().text_xs().text_color(muted_fg).child(format!(
                        "{selected_customers} clientes · {selected_items} prod. · {}",
                        format_colones(&selected_total_str)
                    )),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Button::new("global-batch-cancel")
                                .secondary()
                                .rounded(px(24.))
                                .label("Cancelar")
                                .on_click(move |_, _, cx| {
                                    entity_cancel
                                        .update(cx, |this, cx| this.close_generate_form(cx));
                                }),
                        )
                        .child(
                            Button::new("global-batch-submit")
                                .primary()
                                .rounded(px(24.))
                                .label(if saving {
                                    "Generando..."
                                } else {
                                    "Generar corte y PDF"
                                })
                                .disabled(saving || preview_loading || selected_customers == 0)
                                .loading(saving)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_generate_batch(window, cx);
                                })),
                        ),
                ),
        )
        .child(name_field)
        .child(
            div()
                .flex()
                .flex_row()
                .items_end()
                .gap(px(10.))
                .child(div().flex_1().min_w_0().child(issue_field))
                .child(div().flex_1().min_w_0().child(due_field))
                .child(
                    IconButton::new("global-batch-reload-preview", "icons/rotate-ccw.svg")
                        .secondary()
                        .size(px(46.))
                        .icon_size(px(16.))
                        .rounded(px(14.))
                        .active(preview_loading)
                        .disabled(preview_loading || saving)
                        .tooltip("Actualizar vista previa por fecha")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.reload_preview(window, cx);
                        })),
                ),
        )
        .child(notes_field)
        .child(
            div()
                .pt(px(4.))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(title_fg)
                        .child("Clientes con compras pendientes"),
                )
                .when(!form.candidates.is_empty(), |el| {
                    el.child(
                        div()
                            .id("global-preview-select-all")
                            .px(px(10.))
                            .py(px(4.))
                            .rounded(px(24.))
                            .bg(muted)
                            .cursor_pointer()
                            .text_xs()
                            .font_medium()
                            .text_color(if is_dark { accent } else { primary })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_select_all_customers(cx);
                            }))
                            .child(if all_selected {
                                "Deseleccionar todos"
                            } else {
                                "Seleccionar todos"
                            }),
                    )
                }),
        )
        .child(preview_body)
        .into_any_element();

    Some(modal)
}

pub(super) fn render_payment_modal(
    page: &FacturasPage,
    window: &mut Window,
    cx: &mut Context<FacturasPage>,
) -> Option<AnyElement> {
    let form = page.payment_form.as_ref()?;

    let (is_dark, title_fg, muted, muted_fg, border, primary, accent) = {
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
        )
    };

    let saving = form.saving;
    let invoice_num = form.invoice_number;
    let customer_name = form.customer_name.clone();
    let selected_method = form.method;

    let amount_field = integrated_field(
        "global-pay-amount",
        "Monto del abono (₡)",
        &form.amount_input.clone(),
        false,
        window,
        &mut *cx,
    );
    let ref_field = integrated_field(
        "global-pay-ref",
        "Referencia / Comprobante (opcional)",
        &form.reference_input.clone(),
        false,
        window,
        &mut *cx,
    );
    let notes_field = integrated_field(
        "global-pay-notes",
        "Notas (opcional)",
        &form.notes_input.clone(),
        false,
        window,
        &mut *cx,
    );

    let mut method_row = div().flex().flex_row().flex_wrap().gap(px(6.));
    for (i, (key, label)) in PAYMENT_METHODS.iter().enumerate() {
        let is_sel = selected_method == *key;
        let key_val = *key;
        method_row = method_row.child(
            div()
                .id(("global-pay-method", i))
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
                    this.set_payment_method(key_val, cx);
                }))
                .child(*label),
        );
    }

    let entity = cx.entity().clone();
    let entity_cancel = entity.clone();

    let modal = Modal::new("facturas-pay-modal")
        .open(true)
        .width(px(460.))
        .max_height(px(580.))
        .title(format!("Abono — Factura #{invoice_num}"))
        .icon("icons/hand-coins.svg")
        .on_close(move |_window, cx| {
            entity.update(cx, |this, cx| this.close_payment_form(cx));
        })
        .footer(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .child(
                    Button::new("global-pay-cancel")
                        .secondary()
                        .rounded(px(24.))
                        .label("Cancelar")
                        .on_click(move |_, _, cx| {
                            entity_cancel.update(cx, |this, cx| this.close_payment_form(cx));
                        }),
                )
                .child(
                    Button::new("global-pay-save")
                        .primary()
                        .rounded(px(24.))
                        .label(if saving {
                            "Guardando..."
                        } else {
                            "Registrar abono"
                        })
                        .loading(saving)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.submit_payment(window, cx);
                        })),
                ),
        )
        .child(
            div()
                .rounded(px(12.))
                .p(px(10.))
                .bg(muted)
                .text_xs()
                .text_color(title_fg)
                .child(format!("Cliente: {customer_name}")),
        )
        .child(amount_field)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(div().text_xs().text_color(muted_fg).child("Método de pago"))
                .child(method_row),
        )
        .child(ref_field)
        .child(notes_field)
        .into_any_element();

    Some(modal)
}
