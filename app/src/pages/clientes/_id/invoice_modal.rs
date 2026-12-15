use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, InteractiveElement, StatefulInteractiveElement as _, px};
use gpui_pages::prelude::*;

use crate::components::field::integrated_field;
use crate::components::modal::Modal;

use super::CustomerDetailPage;

const PAYMENT_METHODS: [(&str, &str); 5] = [
    ("sinpe", "SINPE"),
    ("transfer", "Transferencia"),
    ("cash", "Efectivo"),
    ("card", "Tarjeta"),
    ("other", "Otro"),
];

pub(super) fn render_payment_modal(
    page: &CustomerDetailPage,
    window: &mut Window,
    cx: &mut Context<CustomerDetailPage>,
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
    let selected_method = form.method;

    let amount_state = form.amount_input.clone();
    let ref_state = form.reference_input.clone();
    let notes_state = form.notes_input.clone();

    let amount_field = integrated_field(
        "pay-amount",
        "Monto del abono (₡)",
        &amount_state,
        false,
        window,
        &mut *cx,
    );
    let ref_field = integrated_field(
        "pay-reference",
        "Referencia / Comprobante (opcional)",
        &ref_state,
        false,
        window,
        &mut *cx,
    );
    let notes_field = integrated_field(
        "pay-notes",
        "Notas (opcional)",
        &notes_state,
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
                .id(("pay-method", i))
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

    let modal = Modal::new("cliente-invoice-pay-modal")
        .open(true)
        .width(px(460.))
        .max_height(px(580.))
        .title(format!("Abono — Factura #{invoice_num}"))
        .icon("icons/file-text.svg")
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
                    Button::new("pay-cancel")
                        .secondary()
                        .rounded(px(24.))
                        .label("Cancelar")
                        .on_click(move |_, _, cx| {
                            entity_cancel.update(cx, |this, cx| this.close_payment_form(cx));
                        }),
                )
                .child(
                    Button::new("pay-save")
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
