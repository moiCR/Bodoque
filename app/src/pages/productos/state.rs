use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::products::{
    Product, SaveProductPayload, create_product, parse_product_price, set_product_active,
    update_product,
};
use crate::components::modal::{MODAL_EXIT_DURATION, next_modal_instance_id};
use crate::state::{NotificationExt as _, NotificationType, ProductManagerExt};

pub(super) struct ProductFormState {
    pub(super) instance_id: u64,
    pub(super) closing: bool,
    pub(super) editing_id: Option<String>,
    pub(super) editing_is_active: bool,
    pub(super) name_input: Entity<InputState>,
    pub(super) price_input: Entity<InputState>,
    pub(super) code_input: Entity<InputState>,
    pub(super) color_input: Entity<InputState>,
    pub(super) size_input: Entity<InputState>,
    pub(super) design_ref_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
}

fn opt_trimmed(input: &Entity<InputState>, cx: &App) -> Option<String> {
    let s = input.read(cx).value().trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn subscribe_fields(
    fields: &[&Entity<InputState>],
    window: &mut Window,
    cx: &mut Context<super::ProductosPage>,
) -> Vec<gpui::Subscription> {
    let mut subs = Vec::with_capacity(fields.len());
    for field in fields {
        let sub = cx.subscribe_in(*field, window, |_, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Focus | InputEvent::Blur) {
                cx.notify();
            }
        });
        subs.push(sub);
    }
    subs
}

impl super::ProductosPage {
    pub(super) fn open_create_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name_input = cx.new(|cx| InputState::new(window, cx));
        let price_input = cx.new(|cx| InputState::new(window, cx));
        let code_input = cx.new(|cx| InputState::new(window, cx));
        let color_input = cx.new(|cx| InputState::new(window, cx));
        let size_input = cx.new(|cx| InputState::new(window, cx));
        let design_ref_input = cx.new(|cx| InputState::new(window, cx));

        let subscriptions = subscribe_fields(
            &[
                &name_input,
                &price_input,
                &code_input,
                &color_input,
                &size_input,
                &design_ref_input,
            ],
            window,
            cx,
        );

        name_input.read(cx).focus_handle(cx).focus(window, cx);

        self.form_open = Some(ProductFormState {
            instance_id: next_modal_instance_id(),
            closing: false,
            editing_id: None,
            editing_is_active: true,
            name_input,
            price_input,
            code_input,
            color_input,
            size_input,
            design_ref_input,
            _subscriptions: subscriptions,
            saving: false,
        });
        cx.notify();
    }

    pub(super) fn open_edit_form(
        &mut self,
        product: &Product,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name_input =
            cx.new(|cx| InputState::new(window, cx).default_value(product.name.clone()));
        let price_input =
            cx.new(|cx| InputState::new(window, cx).default_value(product.default_price.clone()));
        let code_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(product.code.as_deref().unwrap_or("").to_string())
        });
        let color_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(product.color.as_deref().unwrap_or("").to_string())
        });
        let size_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(product.size.as_deref().unwrap_or("").to_string())
        });
        let design_ref_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(product.design_ref.as_deref().unwrap_or("").to_string())
        });

        let subscriptions = subscribe_fields(
            &[
                &name_input,
                &price_input,
                &code_input,
                &color_input,
                &size_input,
                &design_ref_input,
            ],
            window,
            cx,
        );

        name_input.read(cx).focus_handle(cx).focus(window, cx);

        self.form_open = Some(ProductFormState {
            instance_id: next_modal_instance_id(),
            closing: false,
            editing_id: Some(product.id.clone()),
            editing_is_active: product.is_active,
            name_input,
            price_input,
            code_input,
            color_input,
            size_input,
            design_ref_input,
            _subscriptions: subscriptions,
            saving: false,
        });
        cx.notify();
    }

    pub(super) fn dismiss_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.form_open.as_mut() else {
            return;
        };
        if form.closing {
            return;
        }
        form.saving = false;
        form.closing = true;
        let target_id = form.instance_id;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MODAL_EXIT_DURATION).await;
            let _ = this.update(cx, |page, cx| {
                if page
                    .form_open
                    .as_ref()
                    .is_some_and(|f| f.closing && f.instance_id == target_id)
                {
                    page.form_open = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn close_form(&mut self, cx: &mut Context<Self>) {
        if self
            .form_open
            .as_ref()
            .is_some_and(|f| f.saving || f.closing)
        {
            return;
        }
        self.dismiss_form(cx);
    }

    pub(super) fn submit_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.form_open.as_ref() else {
            return;
        };
        if form.saving || form.closing {
            return;
        }

        let name = form.name_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            cx.send_notification(
                NotificationType::Error,
                "Datos inválidos",
                "El nombre del producto es obligatorio",
            );
            return;
        }

        let default_price = match parse_product_price(form.price_input.read(cx).value().as_ref()) {
            Ok(v) => v,
            Err(msg) => {
                cx.send_notification(NotificationType::Error, "Datos inválidos", msg);
                return;
            }
        };

        let editing_id = form.editing_id.clone();
        let is_edit = editing_id.is_some();
        let payload = SaveProductPayload {
            code: opt_trimmed(&form.code_input, cx),
            name,
            color: opt_trimmed(&form.color_input, cx),
            size: opt_trimmed(&form.size_input, cx),
            design_ref: opt_trimmed(&form.design_ref_input, cx),
            default_price,
        };

        if let Some(form) = self.form_open.as_mut() {
            form.saving = true;
        }
        cx.notify();

        let api = cx.api();
        let manager = cx.product_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = match editing_id {
                Some(id) => update_product(&api, &id, &payload).await,
                None => create_product(&api, &payload).await,
            };
            let _ = this.update_in(cx, |page, _window, cx| match result {
                Ok(saved) => {
                    let saved_name = saved.name.clone();
                    manager.upsert(saved);
                    page.dismiss_form(cx);
                    cx.send_notification(
                        NotificationType::Success,
                        if is_edit {
                            "Producto actualizado"
                        } else {
                            "Producto creado"
                        },
                        saved_name,
                    );
                    page.sync_visible_products(cx);
                }
                Err(err) => {
                    if let Some(form) = page.form_open.as_mut() {
                        form.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "Error al guardar producto",
                        err,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn toggle_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.form_open.as_ref() else {
            return;
        };
        let Some(id) = form.editing_id.clone() else {
            return;
        };
        if form.saving || form.closing {
            return;
        }
        let next_active = !form.editing_is_active;

        if let Some(form) = self.form_open.as_mut() {
            form.saving = true;
        }
        cx.notify();

        let api = cx.api();
        let manager = cx.product_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = set_product_active(&api, &id, next_active).await;
            let _ = this.update_in(cx, |page, _window, cx| match result {
                Ok(updated) => {
                    let title = if updated.is_active {
                        "Producto reactivado"
                    } else {
                        "Producto desactivado"
                    };
                    let prod_name = updated.name.clone();
                    manager.upsert(updated);
                    page.dismiss_form(cx);
                    cx.send_notification(NotificationType::Success, title, prod_name);
                    page.sync_visible_products(cx);
                }
                Err(err) => {
                    if let Some(form) = page.form_open.as_mut() {
                        form.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo cambiar el estado",
                        err,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
