use gpui_kit::{App, Task};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::billing::{
    CustomerInvoice, InvoicesSummary, PurchaseItem, PurchaseSummary, list_customer_invoices,
    list_customer_purchases,
};
use crate::api::customers::{Customer, get_customer};
use crate::api::products::{Product, list_products};
use crate::components::page::page_container;
use crate::state::{CachedCustomerDetail, CustomerManagerExt};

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

use billing_state::{
    GenerateInvoiceForm, NewPurchaseForm, PurchasePaymentForm, RecordPaymentForm,
};
use state::EditCustomerForm;
use tabs::CustomerTab;

pub struct CustomerDetailData {
    pub customer: Customer,
    pub purchases: Vec<PurchaseItem>,
    pub purchase_summary: PurchaseSummary,
    pub invoices: Vec<CustomerInvoice>,
    pub invoices_summary: InvoicesSummary,
    pub catalog_products: Vec<Product>,
}

pub struct CustomerDetailPage {
    customer_id: String,
    customer: Customer,
    active_tab: CustomerTab,
    purchases: Vec<PurchaseItem>,
    purchase_summary: PurchaseSummary,
    invoices: Vec<CustomerInvoice>,
    invoices_summary: InvoicesSummary,
    billing_loading: bool,
    catalog_products: Vec<Product>,
    catalog_loading: bool,
    pdf_busy_id: Option<String>,
    toast: Option<String>,
    form_open: Option<EditCustomerForm>,
    purchase_form: Option<NewPurchaseForm>,
    purchase_payment_form: Option<PurchasePaymentForm>,
    generate_form: Option<GenerateInvoiceForm>,
    payment_form: Option<RecordPaymentForm>,
}

impl AsyncPage for CustomerDetailPage {
    type Data = CustomerDetailData;
    type Error = String;

    fn load(params: RouteParams, cx: &mut App) -> Task<Result<Self::Data, Self::Error>> {
        let id = params
            .get("id")
            .map(ToString::to_string)
            .filter(|s| !s.is_empty());
        let Some(id) = id else {
            return cx.spawn(async move |_| Err("Identificador de cliente inválido".to_string()));
        };

        let api = cx.api();
        let manager = cx.customer_manager();
        if let Some(cached) = manager.get_detail(&id) {
            if let Some(catalog_products) = manager.catalog_products() {
                return cx.spawn(async move |_| {
                    Ok(CustomerDetailData {
                        customer: cached.customer,
                        purchases: cached.purchases,
                        purchase_summary: cached.purchase_summary,
                        invoices: cached.invoices,
                        invoices_summary: cached.invoices_summary,
                        catalog_products,
                    })
                });
            }

            let prod_task = cx.background_spawn({
                let api = api.clone();
                async move { list_products(&api, "").await }
            });
            return cx.spawn(async move |_| {
                let catalog_products = match prod_task.await {
                    Ok(products) => {
                        manager.set_catalog_products(products.clone());
                        products
                    }
                    Err(_) => Vec::new(),
                };
                Ok(CustomerDetailData {
                    customer: cached.customer,
                    purchases: cached.purchases,
                    purchase_summary: cached.purchase_summary,
                    invoices: cached.invoices,
                    invoices_summary: cached.invoices_summary,
                    catalog_products,
                })
            });
        }

        let cached_catalog = manager.catalog_products();
        let cust_task = cx.background_spawn({
            let api = api.clone();
            let id = id.clone();
            async move { get_customer(&api, &id).await }
        });
        let purch_task = cx.background_spawn({
            let api = api.clone();
            let id = id.clone();
            async move { list_customer_purchases(&api, &id).await }
        });
        let inv_task = cx.background_spawn({
            let api = api.clone();
            let id = id.clone();
            async move { list_customer_invoices(&api, &id).await }
        });
        let prod_task = cached_catalog.is_none().then(|| {
            cx.background_spawn({
                let api = api.clone();
                async move { list_products(&api, "").await }
            })
        });

        cx.spawn(async move |_| {
            let customer = cust_task.await?;
            let (purchases, purchase_summary) = match purch_task.await {
                Ok(p) => (p.purchases, p.summary),
                Err(_) => (Vec::new(), PurchaseSummary::default()),
            };
            let (invoices, invoices_summary) = match inv_task.await {
                Ok(i) => (i.invoices, i.summary),
                Err(_) => (Vec::new(), InvoicesSummary::default()),
            };
            let catalog_products = match cached_catalog {
                Some(products) => products,
                None => match prod_task {
                    Some(task) => match task.await {
                        Ok(products) => {
                            manager.set_catalog_products(products.clone());
                            products
                        }
                        Err(_) => Vec::new(),
                    },
                    None => Vec::new(),
                },
            };

            manager.put_detail(CachedCustomerDetail {
                customer: customer.clone(),
                purchases: purchases.clone(),
                purchase_summary: purchase_summary.clone(),
                invoices: invoices.clone(),
                invoices_summary: invoices_summary.clone(),
            });

            Ok(CustomerDetailData {
                customer,
                purchases,
                purchase_summary,
                invoices,
                invoices_summary,
                catalog_products,
            })
        })
    }

    fn new(data: Self::Data, _: &mut Context<Self>) -> Self {
        Self {
            customer_id: data.customer.id.clone(),
            customer: data.customer,
            active_tab: CustomerTab::Inicio,
            purchases: data.purchases,
            purchase_summary: data.purchase_summary,
            invoices: data.invoices,
            invoices_summary: data.invoices_summary,
            billing_loading: false,
            catalog_products: data.catalog_products,
            catalog_loading: false,
            pdf_busy_id: None,
            toast: None,
            form_open: None,
            purchase_form: None,
            purchase_payment_form: None,
            generate_form: None,
            payment_form: None,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Cliente")
    }

    fn title(&self, _cx: &App) -> Option<SharedString> {
        Some(self.customer.name.clone().into())
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = view::render_detail(self, window, cx);
        let edit_modal = modal::render_edit_modal(self, window, cx);
        let purchase_modal = purchase_modal::render_purchase_modal(self, window, cx);
        let purchase_pay_modal = purchase_modal::render_purchase_payment_modal(self, window, cx);
        let gen_modal = invoice_modal::render_generate_invoice_modal(self, window, cx);
        let pay_modal = invoice_modal::render_payment_modal(self, window, cx);

        div()
            .size_full()
            .relative()
            .child(page_container("cliente-detail-scroll", body))
            .children(edit_modal)
            .children(purchase_modal)
            .children(purchase_pay_modal)
            .children(gen_modal)
            .children(pay_modal)
    }
}
