use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{AnyElement, px};
use gpui_pages::prelude::*;

use crate::components::field::{FIELD_RADIUS, integrated_field};
use crate::components::modal::Modal;

use super::CustomerDetailPage;

pub(super) fn render_edit_modal(
    page: &CustomerDetailPage,
    window: &mut Window,
    cx: &mut Context<CustomerDetailPage>,
) -> Option<AnyElement> {
    let form = page.form_open.as_ref()?;
    let is_active = page.customer.is_active;
    let danger = cx.theme().danger;
    let saving = form.saving;
    let form_error = form.error.clone();

    let name_state = form.name_input.clone();
    let phone_state = form.phone_input.clone();
    let email_state = form.email_input.clone();
    let address_state = form.address_input.clone();
    let shipping_state = form.shipping_input.clone();
    let notes_state = form.notes_input.clone();
    let lat_state = form.lat_input.clone();
    let lng_state = form.lng_input.clone();

    let name_field = integrated_field(
        "cliente-edit-name",
        "Nombre completo",
        &name_state,
        false,
        window,
        &mut *cx,
    );
    let phone_field = integrated_field(
        "cliente-edit-phone",
        "Teléfono",
        &phone_state,
        false,
        window,
        &mut *cx,
    );
    let email_field = integrated_field(
        "cliente-edit-email",
        "Correo electrónico",
        &email_state,
        false,
        window,
        &mut *cx,
    );
    let address_field = integrated_field(
        "cliente-edit-address",
        "Dirección",
        &address_state,
        false,
        window,
        &mut *cx,
    );
    let shipping_field = integrated_field(
        "cliente-edit-shipping",
        "Envío por defecto (₡)",
        &shipping_state,
        false,
        window,
        &mut *cx,
    );
    let notes_field = integrated_field(
        "cliente-edit-notes",
        "Notas",
        &notes_state,
        false,
        window,
        &mut *cx,
    );
    let lat_field = integrated_field(
        "cliente-edit-lat",
        "Latitud",
        &lat_state,
        false,
        window,
        &mut *cx,
    );
    let lng_field = integrated_field(
        "cliente-edit-lng",
        "Longitud",
        &lng_state,
        false,
        window,
        &mut *cx,
    );

    let entity = cx.entity().clone();
    let entity_cancel = entity.clone();

    let modal = Modal::new("cliente-edit-modal")
        .open(true)
        .width(px(520.))
        .max_height(px(620.))
        .title("Editar cliente")
        .icon("icons/user.svg")
        .on_close(move |_window, cx| {
            entity.update(cx, |this, cx| this.close_form(cx));
        })
        .footer(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(
                    Button::new("cliente-edit-toggle-active")
                        .secondary()
                        .rounded(px(24.))
                        .label(if is_active {
                            "Desactivar"
                        } else {
                            "Reactivar"
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_active(window, cx);
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Button::new("cliente-edit-cancel")
                                .secondary()
                                .rounded(px(24.))
                                .label("Cancelar")
                                .on_click(move |_, _, cx| {
                                    entity_cancel.update(cx, |this, cx| this.close_form(cx));
                                }),
                        )
                        .child(
                            Button::new("cliente-edit-save")
                                .primary()
                                .rounded(px(24.))
                                .label(if saving {
                                    "Guardando..."
                                } else {
                                    "Guardar cambios"
                                })
                                .loading(saving)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_form(window, cx);
                                })),
                        ),
                ),
        )
        .child(name_field)
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(10.))
                .child(div().flex_1().min_w_0().child(phone_field))
                .child(div().flex_1().min_w_0().child(shipping_field)),
        )
        .child(email_field)
        .child(address_field)
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(10.))
                .child(div().flex_1().min_w_0().child(lat_field))
                .child(div().flex_1().min_w_0().child(lng_field)),
        )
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
