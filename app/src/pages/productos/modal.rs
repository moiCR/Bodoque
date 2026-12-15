use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::{AnyElement, px};
use gpui_pages::prelude::*;

use crate::components::field::integrated_field;
use crate::components::modal::Modal;

use super::ProductosPage;

pub(super) fn render_modal(
    page: &ProductosPage,
    window: &mut Window,
    cx: &mut Context<ProductosPage>,
) -> Option<AnyElement> {
    let form = page.form_open.as_ref()?;
    let is_editing = form.editing_id.is_some();
    let is_active = form.editing_is_active;
    let saving = form.saving;

    let name_state = form.name_input.clone();
    let price_state = form.price_input.clone();
    let code_state = form.code_input.clone();
    let color_state = form.color_input.clone();
    let size_state = form.size_input.clone();
    let design_ref_state = form.design_ref_input.clone();

    let name_field = integrated_field(
        "producto-modal-name",
        "Nombre del producto",
        &name_state,
        false,
        window,
        &mut *cx,
    );
    let price_field = integrated_field(
        "producto-modal-price",
        "Precio predeterminado (₡)",
        &price_state,
        false,
        window,
        &mut *cx,
    );
    let code_field = integrated_field(
        "producto-modal-code",
        "Código (opcional)",
        &code_state,
        false,
        window,
        &mut *cx,
    );
    let color_field = integrated_field(
        "producto-modal-color",
        "Color (opcional)",
        &color_state,
        false,
        window,
        &mut *cx,
    );
    let size_field = integrated_field(
        "producto-modal-size",
        "Talla (opcional)",
        &size_state,
        false,
        window,
        &mut *cx,
    );
    let design_ref_field = integrated_field(
        "producto-modal-design-ref",
        "Referencia de diseño (opcional)",
        &design_ref_state,
        false,
        window,
        &mut *cx,
    );

    let entity = cx.entity().clone();
    let entity_cancel = entity.clone();

    let right_actions = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .child(
            Button::new("producto-modal-cancel")
                .secondary()
                .rounded(px(24.))
                .label("Cancelar")
                .on_click(move |_, _, cx| {
                    entity_cancel.update(cx, |this, cx| this.close_form(cx));
                }),
        )
        .child(
            Button::new("producto-modal-save")
                .primary()
                .rounded(px(24.))
                .label(if saving {
                    "Guardando..."
                } else if is_editing {
                    "Guardar cambios"
                } else {
                    "Crear producto"
                })
                .loading(saving)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.submit_form(window, cx);
                })),
        );

    let footer = if is_editing {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .child(
                Button::new("producto-modal-toggle-active")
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
            .child(right_actions)
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .child(right_actions)
            .into_any_element()
    };

    let modal = Modal::new("productos-form-modal")
        .open(true)
        .width(px(520.))
        .max_height(px(620.))
        .title(if is_editing {
            "Editar producto"
        } else {
            "Nuevo producto"
        })
        .icon("icons/package.svg")
        .on_close(move |_window, cx| {
            entity.update(cx, |this, cx| this.close_form(cx));
        })
        .footer(footer)
        .child(name_field)
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(10.))
                .child(div().flex_1().min_w_0().child(price_field))
                .child(div().flex_1().min_w_0().child(code_field)),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(10.))
                .child(div().flex_1().min_w_0().child(color_field))
                .child(div().flex_1().min_w_0().child(size_field)),
        )
        .child(design_ref_field)
        .into_any_element();

    Some(modal)
}
