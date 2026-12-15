use std::time::Instant;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{App, Entity, px};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::products::{Product, list_products_with_options};
use crate::components::page::page_container;
use crate::state::ProductManagerExt;

mod card;
mod header;
mod list;
mod modal;
mod state;

use state::ProductFormState;

pub struct ProductosPage {
    pub(super) products: Vec<Product>,
    pub(super) refreshing: bool,
    pub(super) error: Option<String>,
    pub(super) include_inactive: bool,
    pub(super) request_seq: u64,
    pub(super) list_anim_at: Option<Instant>,
    pub(super) search_input: Option<Entity<InputState>>,
    _search_subscriptions: Vec<gpui::Subscription>,
    form_open: Option<ProductFormState>,
}

impl ProductosPage {
    fn search_query(&self, cx: &App) -> String {
        self.search_input
            .as_ref()
            .map(|input| input.read(cx).value().trim().to_string())
            .unwrap_or_default()
    }

    pub(super) fn sync_visible_products(&mut self, cx: &mut Context<Self>) {
        let query = self.search_query(cx);
        let items = cx
            .product_manager()
            .list(&query, self.include_inactive);
        self.products = items;
        self.error = None;
        self.list_anim_at = Some(cx.background_executor().now());
        cx.notify();
    }

    pub(super) fn refresh_from_backend(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request_seq = self.request_seq.wrapping_add(1);
        let seq = self.request_seq;
        self.refreshing = true;
        self.error = None;
        cx.notify();

        let api = cx.api();
        let manager = cx.product_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = list_products_with_options(&api, "", true, 100).await;
            let _ = this.update_in(cx, |page, _window, cx| {
                if page.request_seq != seq {
                    return;
                }
                page.refreshing = false;
                match result {
                    Ok(all) => {
                        manager.set_products(all, true);
                        page.sync_visible_products(cx);
                    }
                    Err(err) => {
                        page.error = Some(err);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(search) = self.search_input.clone() {
            search.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }
        self.sync_visible_products(cx);
    }
}

impl Page for ProductosPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let manager = cx.product_manager();
        let has_loaded = manager.has_all_loaded();
        let products = if has_loaded {
            manager.list("", false)
        } else {
            Vec::new()
        };
        Self {
            products,
            refreshing: !has_loaded,
            error: None,
            include_inactive: false,
            request_seq: 0,
            list_anim_at: Some(cx.background_executor().now()),
            search_input: None,
            _search_subscriptions: Vec::new(),
            form_open: None,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Productos")
    }

    fn on_mount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let should_fetch = self.search_input.is_none() && !cx.product_manager().has_all_loaded();
        if self.search_input.is_none() {
            let search_input = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Buscar por nombre, código, color, talla o diseño...")
            });
            let sub = cx.subscribe_in(
                &search_input,
                window,
                |this, _, event: &InputEvent, _, cx| match event {
                    InputEvent::Change | InputEvent::PressEnter { .. } => {
                        this.sync_visible_products(cx);
                    }
                    InputEvent::Focus | InputEvent::Blur => {
                        cx.notify();
                    }
                },
            );

            self.search_input = Some(search_input);
            self._search_subscriptions.push(sub);
        }

        if should_fetch {
            self.refresh_from_backend(window, cx);
        }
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
            .child(page_container("productos-page-scroll", main_content))
            .children(modal_overlay)
    }
}
