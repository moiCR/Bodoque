use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::customers::{
    SaveCustomerPayload, create_customer, parse_optional_coords, parse_shipping_amount,
};
use crate::components::modal::{MODAL_EXIT_DURATION, next_modal_instance_id};
use crate::state::{CustomerManagerExt, NotificationExt as _, NotificationType};

pub(super) struct CustomerFormState {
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

impl super::ClientesPage {
    pub(super) fn open_create_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name_input = cx.new(|cx| InputState::new(window, cx));
        let phone_input = cx.new(|cx| InputState::new(window, cx));
        let email_input = cx.new(|cx| InputState::new(window, cx));
        let address_input = cx.new(|cx| InputState::new(window, cx));
        let shipping_input = cx.new(|cx| InputState::new(window, cx).default_value("1500.00"));
        let notes_input = cx.new(|cx| InputState::new(window, cx));
        let lat_input = cx.new(|cx| InputState::new(window, cx));
        let lng_input = cx.new(|cx| InputState::new(window, cx));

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

        self.form_open = Some(CustomerFormState {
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
        cx.spawn_in(window, async move |this, cx| {
            let result = create_customer(&api, &payload).await;
            let _ = this.update_in(cx, |page, _window, cx| match result {
                Ok(created) => {
                    manager.upsert_customer(created);
                    page.dismiss_form(cx);
                    cx.send_notification(
                        NotificationType::Success,
                        "Cliente creado",
                        name.clone(),
                    );
                    page.sync_visible_customers(cx);
                }
                Err(err) => {
                    if let Some(form) = page.form_open.as_mut() {
                        form.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo crear el cliente",
                        err,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
