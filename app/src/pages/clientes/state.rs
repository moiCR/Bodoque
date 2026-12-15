use std::time::Instant;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::customers::{
    SaveCustomerPayload, create_customer, parse_optional_coords, parse_shipping_amount,
};

pub(super) struct CustomerFormState {
    pub(super) opened_at: Instant,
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
    pub(super) error: Option<String>,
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
            opened_at: cx.background_executor().now(),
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
            error: None,
        });
        cx.notify();
    }

    pub(super) fn close_form(&mut self, cx: &mut Context<Self>) {
        if self.form_open.as_ref().is_some_and(|f| f.saving) {
            return;
        }
        self.form_open = None;
        cx.notify();
    }

    pub(super) fn submit_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.form_open.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let name = form.name_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            if let Some(form) = self.form_open.as_mut() {
                form.error = Some("El nombre del cliente es obligatorio".into());
                cx.notify();
            }
            return;
        }

        let shipping = match parse_shipping_amount(form.shipping_input.read(cx).value().as_ref()) {
            Ok(v) => v,
            Err(msg) => {
                if let Some(form) = self.form_open.as_mut() {
                    form.error = Some(msg.into());
                    cx.notify();
                }
                return;
            }
        };

        let (latitude, longitude) = match parse_optional_coords(
            form.lat_input.read(cx).value().as_ref(),
            form.lng_input.read(cx).value().as_ref(),
        ) {
            Ok(coords) => coords,
            Err(msg) => {
                if let Some(form) = self.form_open.as_mut() {
                    form.error = Some(msg.into());
                    cx.notify();
                }
                return;
            }
        };

        let payload = SaveCustomerPayload {
            name,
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
            form.error = None;
        }
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = create_customer(&api, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(_) => {
                    page.form_open = None;
                    page.fetch_customers(window, cx);
                }
                Err(err) => {
                    if let Some(form) = page.form_open.as_mut() {
                        form.saving = false;
                        form.error = Some(err);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
