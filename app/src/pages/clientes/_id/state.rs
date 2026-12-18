use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::customers::{
    Customer, SaveCustomerPayload, parse_optional_coords, parse_shipping_amount,
    set_customer_active, update_customer,
};
use crate::components::modal::{MODAL_EXIT_DURATION, next_modal_instance_id};
use crate::state::{
    CustomerManagerExt, DashboardManagerExt as _, NotificationExt as _, NotificationType,
};

pub(super) struct EditCustomerForm {
    pub(super) instance_id: u64,
    pub(super) closing: bool,
    pub(super) name_input: Entity<InputState>,
    pub(super) phone_input: Entity<InputState>,
    pub(super) email_input: Entity<InputState>,
    pub(super) address_input: Entity<InputState>,
    pub(super) shipping_input: Entity<InputState>,
    pub(super) notes_input: Entity<InputState>,
    pub(super) lat_input: Entity<InputState>,
    pub(super) lng_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
}

fn opt_trimmed(input: &Entity<InputState>, cx: &App) -> Option<String> {
    let s = input.read(cx).value().trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

impl super::CustomerDetailPage {
    pub(super) fn open_edit_form(
        &mut self,
        customer: &Customer,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lat_str = customer.latitude.map(|v| format!("{v}")).unwrap_or_default();
        let lng_str = customer.longitude.map(|v| format!("{v}")).unwrap_or_default();

        let name_input =
            cx.new(|cx| InputState::new(window, cx).default_value(customer.name.clone()));
        let phone_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(customer.phone.as_deref().unwrap_or("").to_string())
        });
        let email_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(customer.email.as_deref().unwrap_or("").to_string())
        });
        let address_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(customer.address.as_deref().unwrap_or("").to_string())
        });
        let shipping_input = cx.new(|cx| {
            InputState::new(window, cx).default_value(customer.default_shipping.clone())
        });
        let notes_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(customer.notes.as_deref().unwrap_or("").to_string())
        });
        let lat_input = cx.new(|cx| InputState::new(window, cx).default_value(lat_str));
        let lng_input = cx.new(|cx| InputState::new(window, cx).default_value(lng_str));

        let mut subscriptions = Vec::with_capacity(8);
        for field in [
            &name_input,
            &phone_input,
            &email_input,
            &address_input,
            &shipping_input,
            &notes_input,
            &lat_input,
            &lng_input,
        ] {
            let sub = cx.subscribe_in(field, window, |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Focus | InputEvent::Blur) {
                    cx.notify();
                }
            });
            subscriptions.push(sub);
        }

        let focus_handle = name_input.read(cx).focus_handle(cx);
        focus_handle.focus(window, cx);

        self.form_open = Some(EditCustomerForm {
            instance_id: next_modal_instance_id(),
            closing: false,
            name_input,
            phone_input,
            email_input,
            address_input,
            shipping_input,
            notes_input,
            lat_input,
            lng_input,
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
        let Some(id) = self.customer.as_ref().map(|c| c.id.clone()) else {
            return;
        };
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
                "El nombre del cliente es obligatorio",
            );
            return;
        }

        let shipping = match parse_shipping_amount(form.shipping_input.read(cx).value().as_ref()) {
            Ok(v) => v,
            Err(msg) => {
                cx.send_notification(NotificationType::Error, "Datos inválidos", msg);
                return;
            }
        };

        let (latitude, longitude) = match parse_optional_coords(
            form.lat_input.read(cx).value().as_ref(),
            form.lng_input.read(cx).value().as_ref(),
        ) {
            Ok(coords) => coords,
            Err(msg) => {
                cx.send_notification(NotificationType::Error, "Datos inválidos", msg);
                return;
            }
        };

        let payload = SaveCustomerPayload {
            name: name.clone(),
            phone: opt_trimmed(&form.phone_input, cx),
            email: opt_trimmed(&form.email_input, cx),
            address: opt_trimmed(&form.address_input, cx),
            latitude,
            longitude,
            default_shipping: shipping,
            notes: opt_trimmed(&form.notes_input, cx),
        };

        if let Some(form) = self.form_open.as_mut() {
            form.saving = true;
        }
        cx.notify();

        let api = cx.api();
        let manager = cx.customer_manager();
        let dashboard_manager = cx.dashboard_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = update_customer(&api, &id, &payload).await;
            let _ = this.update_in(cx, |page, _window, cx| match result {
                Ok(updated) => {
                    manager.update_customer(updated.clone());
                    dashboard_manager.invalidate();
                    page.customer = Some(updated);
                    page.dismiss_form(cx);
                    cx.send_notification(
                        NotificationType::Success,
                        "Cliente actualizado",
                        name.clone(),
                    );
                }
                Err(err) => {
                    if let Some(form) = page.form_open.as_mut() {
                        form.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo actualizar el cliente",
                        err,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn toggle_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((id, next_active)) = self
            .customer
            .as_ref()
            .map(|c| (c.id.clone(), !c.is_active))
        else {
            return;
        };
        if self
            .form_open
            .as_ref()
            .is_some_and(|f| f.saving || f.closing)
        {
            return;
        }
        if let Some(form) = self.form_open.as_mut() {
            form.saving = true;
        }
        cx.notify();

        let api = cx.api();
        let manager = cx.customer_manager();
        let dashboard_manager = cx.dashboard_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = set_customer_active(&api, &id, next_active).await;
            let _ = this.update_in(cx, |page, _window, cx| match result {
                Ok(updated) => {
                    dashboard_manager.invalidate();
                    let title = if updated.is_active {
                        "Cliente reactivado"
                    } else {
                        "Cliente desactivado"
                    };
                    let cust_name = updated.name.clone();
                    manager.update_customer(updated.clone());
                    page.customer = Some(updated);
                    page.dismiss_form(cx);
                    cx.send_notification(NotificationType::Success, title, cust_name);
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
