use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::billing::{
    CreatePurchasePayload, GenerateInvoicePayload, PayPurchasePayload, RecordPaymentPayload,
    add_days_iso, create_customer_purchase, delete_customer_purchase, download_invoice_pdf,
    generate_customer_invoice, list_customer_invoices, list_customer_purchases,
    open_pdf_for_print, parse_positive_money, pay_customer_purchase, record_invoice_payment,
    save_pdf_to_downloads, today_iso_date, toggle_purchase_delivered,
};
use crate::api::customers::get_customer;
use crate::api::products::list_products;
use crate::state::{CachedCustomerDetail, CustomerManagerExt};

use super::tabs::CustomerTab;

pub(super) struct NewPurchaseForm {
    pub(super) selected_product_id: Option<String>,
    pub(super) dropdown_open: bool,
    pub(super) qty_input: Entity<InputState>,
    pub(super) date_input: Entity<InputState>,
    pub(super) note_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
    pub(super) error: Option<String>,
}

pub(super) struct GenerateInvoiceForm {
    pub(super) issue_date_input: Entity<InputState>,
    pub(super) due_date_input: Entity<InputState>,
    pub(super) shipping_input: Entity<InputState>,
    pub(super) discount_input: Entity<InputState>,
    pub(super) notes_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
    pub(super) error: Option<String>,
}

pub(super) struct RecordPaymentForm {
    pub(super) invoice_id: String,
    pub(super) invoice_number: i32,
    pub(super) method: &'static str,
    pub(super) amount_input: Entity<InputState>,
    pub(super) reference_input: Entity<InputState>,
    pub(super) notes_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
    pub(super) error: Option<String>,
}

pub(super) struct PurchasePaymentForm {
    pub(super) purchase_id: String,
    pub(super) description: String,
    pub(super) line_total: String,
    pub(super) remaining_amount: String,
    pub(super) method: &'static str,
    pub(super) amount_input: Entity<InputState>,
    pub(super) reference_input: Entity<InputState>,
    pub(super) notes_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
    pub(super) error: Option<String>,
}

fn opt_trimmed(input: &Entity<InputState>, cx: &App) -> Option<String> {
    let s = input.read(cx).value().trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn subscribe_focus_list(
    fields: &[&Entity<InputState>],
    window: &mut Window,
    cx: &mut Context<super::CustomerDetailPage>,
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

impl super::CustomerDetailPage {
    pub(super) fn select_tab(
        &mut self,
        tab: CustomerTab,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_tab == tab {
            return;
        }
        self.active_tab = tab;
        self.toast = None;
        cx.notify();
    }

    pub(super) fn fetch_billing_data(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.customer_id.clone();
        self.billing_loading = true;
        cx.notify();

        let api = cx.api();
        let manager = cx.customer_manager();
        cx.spawn_in(window, async move |this, cx| {
            let (p_res, i_res, c_res) = futures_join_3(
                list_customer_purchases(&api, &id),
                list_customer_invoices(&api, &id),
                get_customer(&api, &id),
            )
            .await;

            let _ = this.update_in(cx, |page, _window, cx| {
                page.billing_loading = false;
                if let Ok(p) = p_res {
                    page.purchases = p.purchases;
                    page.purchase_summary = p.summary;
                }
                if let Ok(i) = i_res {
                    page.invoices = i.invoices;
                    page.invoices_summary = i.summary;
                }
                if let Ok(c) = c_res {
                    page.customer = c;
                }
                manager.put_detail(CachedCustomerDetail {
                    customer: page.customer.clone(),
                    purchases: page.purchases.clone(),
                    purchase_summary: page.purchase_summary.clone(),
                    invoices: page.invoices.clone(),
                    invoices_summary: page.invoices_summary.clone(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn open_purchase_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = today_iso_date();
        let qty_input = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let date_input = cx.new(|cx| InputState::new(window, cx).default_value(today));
        let note_input = cx.new(|cx| InputState::new(window, cx));

        let mut subs = subscribe_focus_list(&[&qty_input, &date_input, &note_input], window, cx);
        let qty_change_sub =
            cx.subscribe_in(&qty_input, window, |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
        subs.push(qty_change_sub);
        qty_input.read(cx).focus_handle(cx).focus(window, cx);

        self.purchase_form = Some(NewPurchaseForm {
            selected_product_id: None,
            dropdown_open: false,
            qty_input,
            date_input,
            note_input,
            _subscriptions: subs,
            saving: false,
            error: None,
        });

        if self.catalog_products.is_empty() {
            if let Some(cached_catalog) = cx.customer_manager().catalog_products()
                && !cached_catalog.is_empty()
            {
                self.catalog_products = cached_catalog;
            } else {
                self.catalog_loading = true;
                let api = cx.api();
                let manager = cx.customer_manager();
                cx.spawn_in(window, async move |this, cx| {
                    let res = list_products(&api, "").await;
                    let _ = this.update_in(cx, |page, _window, cx| {
                        page.catalog_loading = false;
                        if let Ok(products) = res {
                            manager.set_catalog_products(products.clone());
                            page.catalog_products = products;
                            if let Some(form) = page.purchase_form.as_mut()
                                && let Some(selected_id) = form.selected_product_id.as_deref()
                                && !page.catalog_products.iter().any(|p| p.id == selected_id)
                            {
                                form.selected_product_id = None;
                            }
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }
        cx.notify();
    }

    pub(super) fn toggle_product_dropdown(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = self.purchase_form.as_mut() {
            if form.saving {
                return;
            }
            form.dropdown_open = !form.dropdown_open;
            cx.notify();
        }
    }

    pub(super) fn select_catalog_product(
        &mut self,
        product_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.purchase_form.as_mut() else {
            return;
        };
        form.selected_product_id = Some(product_id);
        form.dropdown_open = false;
        form.error = None;
        cx.notify();
    }

    pub(super) fn close_purchase_form(&mut self, cx: &mut Context<Self>) {
        if self.purchase_form.as_ref().is_some_and(|f| f.saving) {
            return;
        }
        self.purchase_form = None;
        cx.notify();
    }

    pub(super) fn submit_purchase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let customer_id = self.customer_id.clone();
        if self.catalog_products.is_empty() {
            if let Some(f) = self.purchase_form.as_mut() {
                f.error = Some("No hay productos disponibles en el catálogo".into());
                cx.notify();
            }
            return;
        }

        let Some(form) = self.purchase_form.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let Some(product) = form
            .selected_product_id
            .as_deref()
            .and_then(|pid| self.catalog_products.iter().find(|p| p.id == pid))
            .cloned()
        else {
            if let Some(f) = self.purchase_form.as_mut() {
                f.error = Some("Selecciona un producto de la lista".into());
                cx.notify();
            }
            return;
        };

        let qty: i32 = match form.qty_input.read(cx).value().trim().parse::<i32>() {
            Ok(v) if v >= 1 => v,
            _ => {
                if let Some(f) = self.purchase_form.as_mut() {
                    f.error = Some("La cantidad debe ser un entero mayor o igual a 1".into());
                    cx.notify();
                }
                return;
            }
        };

        let purchased_at = form.date_input.read(cx).value().trim().to_string();
        if purchased_at.len() != 10 {
            if let Some(f) = self.purchase_form.as_mut() {
                f.error = Some("La fecha debe tener formato YYYY-MM-DD".into());
                cx.notify();
            }
            return;
        }

        let payload = CreatePurchasePayload {
            product_id: Some(product.id.clone()),
            description: product.name.clone(),
            product_code: product.code.clone(),
            variant_label: product.variant_summary(),
            note: opt_trimmed(&form.note_input, cx),
            quantity: qty,
            unit_price: product.default_price.clone(),
            purchased_at,
        };

        if let Some(f) = self.purchase_form.as_mut() {
            f.saving = true;
            f.error = None;
        }
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = create_customer_purchase(&api, &customer_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(_) => {
                    page.purchase_form = None;
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.purchase_form.as_mut() {
                        f.saving = false;
                        f.error = Some(err);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn remove_purchase(
        &mut self,
        purchase_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let customer_id = self.customer_id.clone();
        let pid = purchase_id.to_string();
        let api = cx.api();

        cx.spawn_in(window, async move |this, cx| {
            let result = delete_customer_purchase(&api, &customer_id, &pid).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(()) => page.fetch_billing_data(window, cx),
                Err(err) => {
                    page.toast = Some(err);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn toggle_delivered(
        &mut self,
        purchase_id: &str,
        next_delivered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let customer_id = self.customer_id.clone();
        let pid = purchase_id.to_string();
        self.toast = None;
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = toggle_purchase_delivered(&api, &customer_id, &pid, next_delivered).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(updated) => {
                    page.toast = Some(if updated.is_delivered {
                        format!("{} marcado como entregado", updated.description)
                    } else {
                        format!("{} marcado pendiente de entrega", updated.description)
                    });
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    page.toast = Some(err);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn mark_purchase_paid(
        &mut self,
        purchase_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let customer_id = self.customer_id.clone();
        let pid = purchase_id.to_string();
        let payload = PayPurchasePayload {
            mark_full: Some(true),
            amount: None,
            method: "sinpe".to_string(),
            reference: None,
            notes: None,
        };
        self.toast = None;
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = pay_customer_purchase(&api, &customer_id, &pid, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(updated) => {
                    page.toast = Some(format!("{} marcado como pagado", updated.description));
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    page.toast = Some(err);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn open_purchase_payment_form(
        &mut self,
        purchase_id: String,
        description: String,
        line_total: String,
        remaining: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let amount_input = cx.new(|cx| InputState::new(window, cx).default_value(remaining.clone()));
        let reference_input = cx.new(|cx| InputState::new(window, cx));
        let notes_input = cx.new(|cx| InputState::new(window, cx));
        let subs = subscribe_focus_list(&[&amount_input, &reference_input, &notes_input], window, cx);
        amount_input.read(cx).focus_handle(cx).focus(window, cx);

        self.purchase_payment_form = Some(PurchasePaymentForm {
            purchase_id,
            description,
            line_total,
            remaining_amount: remaining,
            method: "sinpe",
            amount_input,
            reference_input,
            notes_input,
            _subscriptions: subs,
            saving: false,
            error: None,
        });
        cx.notify();
    }

    pub(super) fn set_purchase_payment_method(
        &mut self,
        method: &'static str,
        cx: &mut Context<Self>,
    ) {
        if let Some(f) = self.purchase_payment_form.as_mut() {
            f.method = method;
            cx.notify();
        }
    }

    pub(super) fn close_purchase_payment_form(&mut self, cx: &mut Context<Self>) {
        if self.purchase_payment_form.as_ref().is_some_and(|f| f.saving) {
            return;
        }
        self.purchase_payment_form = None;
        cx.notify();
    }

    pub(super) fn submit_purchase_payment(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let customer_id = self.customer_id.clone();
        let Some(form) = self.purchase_payment_form.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let amount = match parse_positive_money(
            form.amount_input.read(cx).value().as_ref(),
            "El monto a abonar",
        ) {
            Ok(v) if v.parse::<f64>().unwrap_or(0.0) > 0.0 => v,
            Ok(_) => {
                if let Some(f) = self.purchase_payment_form.as_mut() {
                    f.error = Some("El abono debe ser mayor a 0".into());
                    cx.notify();
                }
                return;
            }
            Err(msg) => {
                if let Some(f) = self.purchase_payment_form.as_mut() {
                    f.error = Some(msg);
                    cx.notify();
                }
                return;
            }
        };

        let purchase_id = form.purchase_id.clone();
        let payload = PayPurchasePayload {
            mark_full: None,
            amount: Some(amount),
            method: form.method.to_string(),
            reference: opt_trimmed(&form.reference_input, cx),
            notes: opt_trimmed(&form.notes_input, cx),
        };

        if let Some(f) = self.purchase_payment_form.as_mut() {
            f.saving = true;
            f.error = None;
        }
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = pay_customer_purchase(&api, &customer_id, &purchase_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(updated) => {
                    page.purchase_payment_form = None;
                    page.toast = Some(if updated.payment_status == "paid" {
                        format!("{} liquidado en su totalidad", updated.description)
                    } else {
                        format!("Abono registrado en {}", updated.description)
                    });
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.purchase_payment_form.as_mut() {
                        f.saving = false;
                        f.error = Some(err);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn open_generate_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = today_iso_date();
        let due = add_days_iso(&today, 7);
        let default_shipping = self.customer.default_shipping.clone();

        let issue_date_input = cx.new(|cx| InputState::new(window, cx).default_value(today));
        let due_date_input = cx.new(|cx| InputState::new(window, cx).default_value(due));
        let shipping_input =
            cx.new(|cx| InputState::new(window, cx).default_value(default_shipping));
        let discount_input = cx.new(|cx| InputState::new(window, cx).default_value("0.00"));
        let notes_input = cx.new(|cx| InputState::new(window, cx));

        let subs = subscribe_focus_list(
            &[
                &issue_date_input,
                &due_date_input,
                &shipping_input,
                &discount_input,
                &notes_input,
            ],
            window,
            cx,
        );

        self.generate_form = Some(GenerateInvoiceForm {
            issue_date_input,
            due_date_input,
            shipping_input,
            discount_input,
            notes_input,
            _subscriptions: subs,
            saving: false,
            error: None,
        });
        cx.notify();
    }

    pub(super) fn close_generate_form(&mut self, cx: &mut Context<Self>) {
        if self.generate_form.as_ref().is_some_and(|f| f.saving) {
            return;
        }
        self.generate_form = None;
        cx.notify();
    }

    pub(super) fn submit_generate_invoice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let customer_id = self.customer_id.clone();
        let Some(form) = self.generate_form.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let issue_date = form.issue_date_input.read(cx).value().trim().to_string();
        let due_date = form.due_date_input.read(cx).value().trim().to_string();
        if issue_date.len() != 10 || due_date.len() != 10 {
            if let Some(f) = self.generate_form.as_mut() {
                f.error = Some("Las fechas deben tener formato YYYY-MM-DD".into());
                cx.notify();
            }
            return;
        }

        let shipping_cost = match parse_positive_money(
            form.shipping_input.read(cx).value().as_ref(),
            "El envío",
        ) {
            Ok(v) => v,
            Err(msg) => {
                if let Some(f) = self.generate_form.as_mut() {
                    f.error = Some(msg);
                    cx.notify();
                }
                return;
            }
        };

        let discount = match parse_positive_money(
            form.discount_input.read(cx).value().as_ref(),
            "El descuento",
        ) {
            Ok(v) => v,
            Err(msg) => {
                if let Some(f) = self.generate_form.as_mut() {
                    f.error = Some(msg);
                    cx.notify();
                }
                return;
            }
        };

        let payload = GenerateInvoicePayload {
            issue_date,
            due_date,
            shipping_cost,
            discount,
            notes: opt_trimmed(&form.notes_input, cx),
        };

        if let Some(f) = self.generate_form.as_mut() {
            f.saving = true;
            f.error = None;
        }
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = generate_customer_invoice(&api, &customer_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(inv) => {
                    page.generate_form = None;
                    page.active_tab = CustomerTab::Facturas;
                    page.toast = Some(format!("Factura #{} generada", inv.invoice_number));
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.generate_form.as_mut() {
                        f.saving = false;
                        f.error = Some(err);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn open_payment_form(
        &mut self,
        invoice_id: String,
        invoice_number: i32,
        remaining: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let amount_input = cx.new(|cx| InputState::new(window, cx).default_value(remaining));
        let reference_input = cx.new(|cx| InputState::new(window, cx));
        let notes_input = cx.new(|cx| InputState::new(window, cx));
        let subs = subscribe_focus_list(&[&amount_input, &reference_input, &notes_input], window, cx);
        amount_input.read(cx).focus_handle(cx).focus(window, cx);

        self.payment_form = Some(RecordPaymentForm {
            invoice_id,
            invoice_number,
            method: "sinpe",
            amount_input,
            reference_input,
            notes_input,
            _subscriptions: subs,
            saving: false,
            error: None,
        });
        cx.notify();
    }

    pub(super) fn set_payment_method(&mut self, method: &'static str, cx: &mut Context<Self>) {
        if let Some(f) = self.payment_form.as_mut() {
            f.method = method;
            cx.notify();
        }
    }

    pub(super) fn close_payment_form(&mut self, cx: &mut Context<Self>) {
        if self.payment_form.as_ref().is_some_and(|f| f.saving) {
            return;
        }
        self.payment_form = None;
        cx.notify();
    }

    pub(super) fn submit_payment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let customer_id = self.customer_id.clone();
        let Some(form) = self.payment_form.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let amount = match parse_positive_money(
            form.amount_input.read(cx).value().as_ref(),
            "El monto del abono",
        ) {
            Ok(v) if v.parse::<f64>().unwrap_or(0.0) > 0.0 => v,
            Ok(_) => {
                if let Some(f) = self.payment_form.as_mut() {
                    f.error = Some("El abono debe ser mayor a 0".into());
                    cx.notify();
                }
                return;
            }
            Err(msg) => {
                if let Some(f) = self.payment_form.as_mut() {
                    f.error = Some(msg);
                    cx.notify();
                }
                return;
            }
        };

        let invoice_id = form.invoice_id.clone();
        let payload = RecordPaymentPayload {
            amount,
            method: form.method.to_string(),
            reference: opt_trimmed(&form.reference_input, cx),
            notes: opt_trimmed(&form.notes_input, cx),
        };

        if let Some(f) = self.payment_form.as_mut() {
            f.saving = true;
            f.error = None;
        }
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = record_invoice_payment(&api, &customer_id, &invoice_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(inv) => {
                    page.payment_form = None;
                    page.toast = Some(format!("Abono registrado en Factura #{}", inv.invoice_number));
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.payment_form.as_mut() {
                        f.saving = false;
                        f.error = Some(err);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn download_or_print_invoice(
        &mut self,
        invoice_id: String,
        invoice_number: i32,
        print: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let customer_id = self.customer_id.clone();
        if self.pdf_busy_id.is_some() {
            return;
        }

        self.pdf_busy_id = Some(invoice_id.clone());
        self.toast = None;
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = download_invoice_pdf(&api, &customer_id, &invoice_id).await;
            let outcome = result.and_then(|bytes| {
                if print {
                    open_pdf_for_print(invoice_number, &bytes).map(|p| {
                        format!("PDF abierto para imprimir ({})", p.display())
                    })
                } else {
                    save_pdf_to_downloads(invoice_number, &bytes).map(|p| {
                        format!("PDF guardado en {}", p.display())
                    })
                }
            });

            let _ = this.update_in(cx, |page, _window, cx| {
                page.pdf_busy_id = None;
                match outcome {
                    Ok(msg) => page.toast = Some(msg),
                    Err(err) => page.toast = Some(err),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

async fn futures_join_3<A, B, C, FA, FB, FC>(fa: FA, fb: FB, fc: FC) -> (A, B, C)
where
    FA: std::future::Future<Output = A>,
    FB: std::future::Future<Output = B>,
    FC: std::future::Future<Output = C>,
{
    let a = fa.await;
    let b = fb.await;
    let c = fc.await;
    (a, b, c)
}
