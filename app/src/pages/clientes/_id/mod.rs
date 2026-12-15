use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::customers::{Customer, get_customer};
use crate::components::page::page_container;

mod modal;
mod state;
mod view;

use state::EditCustomerForm;

pub struct CustomerDetailPage {
    customer_id: Option<String>,
    pub(super) customer: Option<Customer>,
    pub(super) loading: bool,
    pub(super) error: Option<String>,
    form_open: Option<EditCustomerForm>,
}

impl CustomerDetailPage {
    pub(super) fn fetch_customer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.customer_id.clone() else {
            self.loading = false;
            self.error = Some("Identificador de cliente inválido".into());
            cx.notify();
            return;
        };

        self.loading = true;
        self.error = None;
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = get_customer(&api, &id).await;
            let _ = this.update_in(cx, |page, _window, cx| {
                page.loading = false;
                match result {
                    Ok(customer) => {
                        page.customer = Some(customer);
                        page.error = None;
                    }
                    Err(err) => {
                        page.error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Page for CustomerDetailPage {
    fn new(_: &mut Context<Self>) -> Self {
        Self {
            customer_id: None,
            customer: None,
            loading: true,
            error: None,
            form_open: None,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Cliente")
    }

    fn title(&self, _cx: &App) -> Option<SharedString> {
        self.customer.as_ref().map(|c| c.name.clone().into())
    }

    fn on_params(&mut self, params: &RouteParams, _cx: &mut Context<Self>) {
        self.customer_id = params.get("id").map(ToString::to_string);
    }

    fn on_mount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.fetch_customer(window, cx);
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let body = view::render_detail(self, window, cx);
        let (modal_overlay, modal_anim_running) = modal::render_edit_modal(self, now, window, cx);

        if modal_anim_running && !cx.reduce_motion() {
            window.request_animation_frame();
        }

        div()
            .size_full()
            .relative()
            .child(page_container("cliente-detail-scroll", body))
            .children(modal_overlay)
    }
}
