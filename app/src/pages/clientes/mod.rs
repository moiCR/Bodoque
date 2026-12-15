use std::time::{Duration, Instant};

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{App, Entity, Task, px};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::customers::{Customer, list_customers};
use crate::components::page::page_container;
use crate::state::CustomerManagerExt;

mod card;
mod header;
mod list;
mod modal;
mod state;

use state::CustomerFormState;

pub struct ClientesPage {
    pub(super) customers: Vec<Customer>,
    pub(super) loading: bool,
    pub(super) error: Option<String>,
    pub(super) include_inactive: bool,
    pub(super) request_seq: u64,
    pub(super) list_anim_at: Option<Instant>,
    pub(super) search_input: Option<Entity<InputState>>,
    _search_subscriptions: Vec<gpui::Subscription>,
    debounce_task: Option<Task<()>>,
    form_open: Option<CustomerFormState>,
}

impl ClientesPage {
    fn search_query(&self, cx: &App) -> String {
        self.search_input
            .as_ref()
            .map(|input| input.read(cx).value().trim().to_string())
            .unwrap_or_default()
    }

    pub(super) fn fetch_customers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.request_seq = self.request_seq.wrapping_add(1);
        let seq = self.request_seq;
        self.loading = true;
        self.error = None;
        cx.notify();

        let query = self.search_query(cx);
        let include_inactive = self.include_inactive;
        let api = cx.api();
        let manager = cx.customer_manager();

        cx.spawn_in(window, async move |this, cx| {
            let result = list_customers(&api, &query, include_inactive).await;
            if let Ok(ref list) = result {
                manager.sync_from_list(list);
            }
            let _ = this.update_in(cx, |page, _window, cx| {
                if page.request_seq != seq {
                    return;
                }
                page.loading = false;
                match result {
                    Ok(list) => {
                        page.customers = list;
                        page.error = None;
                        page.list_anim_at = Some(cx.background_executor().now());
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

    fn schedule_debounced_fetch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let timer = cx.background_executor().timer(Duration::from_millis(220));
        let task = cx.spawn_in(window, async move |this, cx| {
            timer.await;
            let _ = this.update_in(cx, |page, window, cx| {
                page.fetch_customers(window, cx);
            });
        });
        self.debounce_task = Some(task);
    }

    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.debounce_task = None;
        if let Some(search) = self.search_input.clone() {
            search.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }
        self.fetch_customers(window, cx);
    }
}

impl AsyncPage for ClientesPage {
    type Data = Vec<Customer>;
    type Error = String;

    fn load(_params: RouteParams, cx: &mut App) -> Task<Result<Self::Data, Self::Error>> {
        let api = cx.api();
        let manager = cx.customer_manager();
        cx.spawn(async move |_| {
            let result = list_customers(&api, "", false).await;
            if let Ok(ref list) = result {
                manager.sync_from_list(list);
            }
            result
        })
    }

    fn new(customers: Self::Data, cx: &mut Context<Self>) -> Self {
        Self {
            customers,
            loading: false,
            error: None,
            include_inactive: false,
            request_seq: 0,
            list_anim_at: Some(cx.background_executor().now()),
            search_input: None,
            _search_subscriptions: Vec::new(),
            debounce_task: None,
            form_open: None,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Clientes")
    }

    fn on_mount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_input.is_some() {
            return;
        }

        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Buscar por nombre, teléfono o dirección...")
        });
        let sub = cx.subscribe_in(
            &search_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.schedule_debounced_fetch(window, cx);
                }
                InputEvent::PressEnter { .. } => {
                    this.debounce_task = None;
                    this.fetch_customers(window, cx);
                }
                InputEvent::Focus | InputEvent::Blur => {
                    cx.notify();
                }
            },
        );

        self.search_input = Some(search_input);
        self._search_subscriptions.push(sub);
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let has_query = !self.search_query(cx).is_empty();

        let header = header::render_header(self, cx);
        let controls = header::render_controls(self, has_query, window, cx);
        let (list_body, list_anim_running) = list::render_list(self, now, has_query, window, cx);
        let modal_overlay = modal::render_modal(self, window, cx);

        if list_anim_running && !cx.reduce_motion() {
            window.request_animation_frame();
        }

        let main_content = div()
            .flex()
            .flex_col()
            .child(header)
            .child(controls)
            .child(div().mt(px(18.)).child(list_body));

        div()
            .size_full()
            .relative()
            .child(page_container("clientes-page-scroll", main_content))
            .children(modal_overlay)
    }
}
