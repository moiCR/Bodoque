use std::collections::HashSet;

use gpui_kit::component::input::InputState;
use gpui_kit::Entity;
use gpui_pages::prelude::*;

use crate::api::invoices::{
    GlobalInvoice, GlobalInvoiceBatch, GlobalInvoicesSummary, GlobalPreviewCustomer,
};
use crate::components::page::page_container;
use crate::state::{InvoiceManagerExt, InvoiceStatusFilter};

mod batches;
mod header;
mod list;
mod modal;
mod state;
mod tabs;

use tabs::FacturasTab;

pub(super) struct GlobalBatchForm {
    pub(super) instance_id: u64,
    pub(super) closing: bool,
    pub(super) name_input: Entity<InputState>,
    pub(super) issue_date_input: Entity<InputState>,
    pub(super) due_date_input: Entity<InputState>,
    pub(super) notes_input: Entity<InputState>,
    pub(super) preview_loading: bool,
    pub(super) preview_error: Option<String>,
    pub(super) candidates: Vec<GlobalPreviewCustomer>,
    pub(super) selected_customer_ids: HashSet<String>,
    pub(super) saving: bool,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
}

pub(super) struct GlobalPaymentForm {
    pub(super) instance_id: u64,
    pub(super) closing: bool,
    pub(super) customer_id: String,
    pub(super) customer_name: String,
    pub(super) invoice_id: String,
    pub(super) invoice_number: i32,
    pub(super) method: &'static str,
    pub(super) amount_input: Entity<InputState>,
    pub(super) reference_input: Entity<InputState>,
    pub(super) notes_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
}

pub struct FacturasPage {
    active_tab: FacturasTab,
    pub(super) status_filter: InvoiceStatusFilter,
    pub(super) selected_batch_id: Option<String>,
    pub(super) batches: Vec<GlobalInvoiceBatch>,
    pub(super) invoices: Vec<GlobalInvoice>,
    pub(super) summary: GlobalInvoicesSummary,
    pub(super) loading: bool,
    pub(super) error: Option<String>,
    pub(super) request_seq: u64,
    pub(super) batch_pdf_busy_id: Option<String>,
    pub(super) invoice_pdf_busy_id: Option<String>,
    pub(super) search_input: Option<Entity<InputState>>,
    pub(super) _search_subscriptions: Vec<gpui::Subscription>,
    pub(super) generate_form: Option<GlobalBatchForm>,
    pub(super) payment_form: Option<GlobalPaymentForm>,
}

impl FacturasPage {
    pub(super) fn search_query(&self, cx: &App) -> String {
        self.search_input
            .as_ref()
            .map(|input| input.read(cx).value().trim().to_string())
            .unwrap_or_default()
    }

    pub(super) fn sync_visible(&mut self, cx: &mut Context<Self>) {
        let query = self.search_query(cx);
        let manager = cx.invoice_manager();
        self.batches = manager.batches(&query);
        self.invoices =
            manager.invoices(&query, self.status_filter, self.selected_batch_id.as_deref());
        self.summary = manager.summary();
        self.error = None;
        cx.notify();
    }

    fn select_tab(&mut self, tab: FacturasTab, cx: &mut Context<Self>) {
        if self.active_tab == tab {
            return;
        }
        self.active_tab = tab;
        cx.notify();
    }

    pub(super) fn set_status_filter(
        &mut self,
        filter: InvoiceStatusFilter,
        cx: &mut Context<Self>,
    ) {
        if self.status_filter == filter {
            return;
        }
        self.status_filter = filter;
        self.sync_visible(cx);
    }

    pub(super) fn filter_by_batch(&mut self, batch_id: String, cx: &mut Context<Self>) {
        self.selected_batch_id = Some(batch_id);
        self.active_tab = FacturasTab::Facturas;
        self.sync_visible(cx);
    }

    pub(super) fn clear_batch_filter(&mut self, cx: &mut Context<Self>) {
        self.selected_batch_id = None;
        self.sync_visible(cx);
    }

    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(search) = self.search_input.clone() {
            search.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }
        self.sync_visible(cx);
    }
}

impl Page for FacturasPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let manager = cx.invoice_manager();
        let has_loaded = manager.has_loaded();
        let (batches, invoices, summary) = if has_loaded {
            (
                manager.batches(""),
                manager.invoices("", InvoiceStatusFilter::Todas, None),
                manager.summary(),
            )
        } else {
            (Vec::new(), Vec::new(), GlobalInvoicesSummary::default())
        };

        Self {
            active_tab: FacturasTab::Lotes,
            status_filter: InvoiceStatusFilter::Todas,
            selected_batch_id: None,
            batches,
            invoices,
            summary,
            loading: !has_loaded,
            error: None,
            request_seq: 0,
            batch_pdf_busy_id: None,
            invoice_pdf_busy_id: None,
            search_input: None,
            _search_subscriptions: Vec::new(),
            generate_form: None,
            payment_form: None,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Facturas")
    }

    fn on_mount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let should_fetch = self.search_input.is_none() && !cx.invoice_manager().has_loaded();
        if self.search_input.is_none() {
            let search_input = cx.new(|cx| {
                gpui_kit::component::input::InputState::new(window, cx)
                    .placeholder("Buscar por lote, cliente, #factura o producto...")
            });
            let sub = cx.subscribe_in(
                &search_input,
                window,
                |this, _, event: &gpui_kit::component::input::InputEvent, _, cx| match event {
                    gpui_kit::component::input::InputEvent::Change
                    | gpui_kit::component::input::InputEvent::PressEnter { .. } => {
                        this.sync_visible(cx);
                    }
                    gpui_kit::component::input::InputEvent::Focus
                    | gpui_kit::component::input::InputEvent::Blur => {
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
        let has_query = !self.search_query(cx).is_empty();

        let header = header::render_header(self, cx);
        let controls = header::render_controls(self, has_query, window, cx);
        let tabs_bar = tabs::render_tabs(self, window, cx);
        let filter_bar = tabs::render_filter_bar(self, cx);

        let body = match self.active_tab {
            FacturasTab::Lotes => batches::render_batches(self, has_query, cx),
            FacturasTab::Facturas => list::render_invoices(self, has_query, cx),
        };

        let gen_modal = modal::render_generate_batch_modal(self, window, cx);
        let pay_modal = modal::render_payment_modal(self, window, cx);

        let mut main_content = div()
            .flex()
            .flex_col()
            .gap(gpui_kit::px(16.))
            .child(header)
            .child(controls)
            .child(tabs_bar);

        if let Some(filters) = filter_bar {
            main_content = main_content.child(filters);
        }

        main_content = main_content.child(body);

        div()
            .size_full()
            .relative()
            .child(page_container("facturas-page-scroll", main_content))
            .children(gen_modal)
            .children(pay_modal)
    }
}
