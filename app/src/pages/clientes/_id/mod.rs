use gpui_pages::prelude::*;

use crate::api::billing::{CustomerInvoice, InvoicesSummary, PurchaseItem, PurchaseSummary};
use crate::api::customers::Customer;
use crate::api::products::Product;
use crate::components::page::page_container;
use crate::state::{CustomerManagerExt, ProductManagerExt};

mod billing_state;
mod invoice_modal;
mod invoices;
mod modal;
mod overview;
mod purchase_modal;
mod purchases;
mod state;
mod tabs;
mod view;

use billing_state::{NewPurchaseForm, PurchasePaymentForm, RecordPaymentForm};
use state::EditCustomerForm;
use tabs::CustomerTab;

pub struct CustomerDetailPage {
    customer_id: String,
    customer: Option<Customer>,
    customer_loading: bool,
    customer_error: Option<String>,
    needs_initial_fetch: bool,
    active_tab: CustomerTab,
    purchases: Vec<PurchaseItem>,
    purchase_summary: PurchaseSummary,
    invoices: Vec<CustomerInvoice>,
    invoices_summary: InvoicesSummary,
    billing_loading: bool,
    catalog_products: Vec<Product>,
    catalog_loading: bool,
    pdf_busy_id: Option<String>,
    form_open: Option<EditCustomerForm>,
    purchase_form: Option<NewPurchaseForm>,
    purchase_payment_form: Option<PurchasePaymentForm>,
    payment_form: Option<RecordPaymentForm>,
}

impl Page for CustomerDetailPage {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            customer_id: String::new(),
            customer: None,
            customer_loading: true,
            customer_error: None,
            needs_initial_fetch: false,
            active_tab: CustomerTab::Inicio,
            purchases: Vec::new(),
            purchase_summary: PurchaseSummary::default(),
            invoices: Vec::new(),
            invoices_summary: InvoicesSummary::default(),
            billing_loading: false,
            catalog_products: cx.product_manager().active_products().unwrap_or_default(),
            catalog_loading: false,
            pdf_busy_id: None,
            form_open: None,
            purchase_form: None,
            purchase_payment_form: None,
            payment_form: None,
        }
    }

    fn on_params(&mut self, params: &RouteParams, cx: &mut Context<Self>) {
        let id = params
            .get("id")
            .map(ToString::to_string)
            .filter(|s| !s.is_empty());
        let Some(id) = id else {
            self.customer_id.clear();
            self.customer = None;
            self.customer_loading = false;
            self.customer_error = Some("Identificador de cliente inválido".to_string());
            self.needs_initial_fetch = false;
            return;
        };

        self.customer_id = id.clone();
        self.catalog_products = cx.product_manager().active_products().unwrap_or_default();

        let manager = cx.customer_manager();
        if let Some(cached) = manager.get_detail(&id) {
            self.customer = Some(cached.customer);
            self.purchases = cached.purchases;
            self.purchase_summary = cached.purchase_summary;
            self.invoices = cached.invoices;
            self.invoices_summary = cached.invoices_summary;
            self.customer_loading = false;
            self.customer_error = None;
            self.billing_loading = false;
            self.needs_initial_fetch = false;
        } else {
            self.customer = manager.get_summary(&id);
            self.purchases.clear();
            self.purchase_summary = PurchaseSummary::default();
            self.invoices.clear();
            self.invoices_summary = InvoicesSummary::default();
            self.customer_loading = self.customer.is_none();
            self.customer_error = None;
            self.billing_loading = true;
            self.needs_initial_fetch = true;
        }
    }

    fn on_mount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.needs_initial_fetch && !self.customer_id.is_empty() {
            self.needs_initial_fetch = false;
            self.fetch_billing_data(window, cx);
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Cliente")
    }

    fn title(&self, _cx: &App) -> Option<SharedString> {
        self.customer
            .as_ref()
            .map(|c| c.name.clone().into())
            .or_else(|| Some("Cliente".into()))
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = view::render_detail(self, window, cx);
        let edit_modal = modal::render_edit_modal(self, window, cx);
        let purchase_modal = purchase_modal::render_purchase_modal(self, window, cx);
        let purchase_pay_modal = purchase_modal::render_purchase_payment_modal(self, window, cx);
        let pay_modal = invoice_modal::render_payment_modal(self, window, cx);

        div()
            .size_full()
            .relative()
            .child(page_container("cliente-detail-scroll", body))
            .children(edit_modal)
            .children(purchase_modal)
            .children(purchase_pay_modal)
            .children(pay_modal)
    }
}
