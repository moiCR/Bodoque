use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::billing::{
    CreatePurchasePayload, PayPurchasePayload, RecordPaymentPayload, create_customer_purchase,
    delete_customer_purchase, download_invoice_pdf, list_customer_invoices,
    list_customer_purchases, open_pdf_for_print, parse_positive_money, pay_customer_purchase,
    record_invoice_payment, save_pdf_to_downloads, today_iso_date, toggle_purchase_delivered,
};
use crate::api::customers::get_customer;
use crate::api::products::list_products;
use crate::components::modal::{MODAL_EXIT_DURATION, next_modal_instance_id};
use crate::components::product_select::{
    filter_products_by_code, format_product_selection_label,
};
use crate::state::{
    CachedCustomerDetail, CustomerManagerExt, DashboardManagerExt as _, InvoiceManagerExt as _,
    NotificationExt as _, NotificationType, ProductManagerExt,
};

use super::tabs::CustomerTab;

pub(super) struct NewPurchaseForm {
    pub(super) instance_id: u64,
    pub(super) closing: bool,
    pub(super) selected_product_id: Option<String>,
    pub(super) product_search_input: Entity<InputState>,
    pub(super) suppress_search_change: bool,
    pub(super) dropdown_open: bool,
    pub(super) qty_input: Entity<InputState>,
    pub(super) date_input: Entity<InputState>,
    pub(super) note_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
}

pub(super) struct RecordPaymentForm {
    pub(super) instance_id: u64,
    pub(super) closing: bool,
    pub(super) invoice_id: String,
    pub(super) invoice_number: i32,
    pub(super) method: &'static str,
    pub(super) amount_input: Entity<InputState>,
    pub(super) reference_input: Entity<InputState>,
    pub(super) notes_input: Entity<InputState>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
    pub(super) saving: bool,
}

pub(super) struct PurchasePaymentForm {
    pub(super) instance_id: u64,
    pub(super) closing: bool,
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
        cx.notify();
    }

    pub(super) fn fetch_billing_data(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.customer_id.clone();
        if id.is_empty() {
            return;
        }
        if self.customer.is_none() {
            self.customer_loading = true;
            self.customer_error = None;
        }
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
                page.customer_loading = false;
                if let Ok(p) = p_res {
                    page.purchases = p.purchases;
                    page.purchase_summary = p.summary;
                }
                if let Ok(i) = i_res {
                    page.invoices = i.invoices;
                    page.invoices_summary = i.summary;
                }
                match c_res {
                    Ok(c) => {
                        page.customer = Some(c);
                        page.customer_error = None;
                    }
                    Err(err) => {
                        if page.customer.is_none() {
                            page.customer_error = Some(err);
                        } else {
                            cx.send_notification(
                                NotificationType::Error,
                                "No se pudo actualizar el cliente",
                                err,
                            );
                        }
                    }
                }
                if let Some(ref customer) = page.customer {
                    manager.put_detail(CachedCustomerDetail {
                        customer: customer.clone(),
                        purchases: page.purchases.clone(),
                        purchase_summary: page.purchase_summary.clone(),
                        invoices: page.invoices.clone(),
                        invoices_summary: page.invoices_summary.clone(),
                    });
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn open_purchase_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = today_iso_date();
        let product_search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Buscar por código o nombre..."));
        let qty_input = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let date_input = cx.new(|cx| InputState::new(window, cx).default_value(today));
        let note_input = cx.new(|cx| InputState::new(window, cx));

        let mut subs = Vec::with_capacity(5);
        let search_sub = cx.subscribe_in(
            &product_search_input,
            window,
            |page, input, event: &InputEvent, window, cx| match event {
                InputEvent::Focus => {
                    if let Some(form) = page.purchase_form.as_mut() {
                        form.dropdown_open = true;
                        cx.notify();
                    }
                }
                InputEvent::Change => {
                    let current_text = input.read(cx).value().trim().to_string();
                    let Some(form) = page.purchase_form.as_mut() else {
                        return;
                    };
                    if form.suppress_search_change {
                        form.suppress_search_change = false;
                        return;
                    }
                    form.dropdown_open = true;
                    if let Some(sel_id) = form.selected_product_id.as_deref() {
                        let matches_selected = page
                            .catalog_products
                            .iter()
                            .find(|p| p.id == sel_id)
                            .is_some_and(|p| format_product_selection_label(p) == current_text);
                        if !matches_selected {
                            form.selected_product_id = None;
                        }
                    }
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    let query = input.read(cx).value().to_string();
                    if let Some(first_id) = filter_products_by_code(&page.catalog_products, &query)
                        .first()
                        .map(|p| p.id.clone())
                    {
                        page.select_catalog_product(first_id, window, cx);
                    }
                }
                InputEvent::Blur => {}
            },
        );
        subs.push(search_sub);

        for field in [&qty_input, &date_input, &note_input] {
            let sub = cx.subscribe_in(field, window, |page, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Focus) {
                    if let Some(form) = page.purchase_form.as_mut() {
                        form.dropdown_open = false;
                    }
                    cx.notify();
                } else if matches!(event, InputEvent::Blur) {
                    cx.notify();
                }
            });
            subs.push(sub);
        }

        let qty_change_sub =
            cx.subscribe_in(&qty_input, window, |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
        subs.push(qty_change_sub);
        product_search_input.read(cx).focus_handle(cx).focus(window, cx);

        self.purchase_form = Some(NewPurchaseForm {
            instance_id: next_modal_instance_id(),
            closing: false,
            selected_product_id: None,
            product_search_input,
            suppress_search_change: false,
            dropdown_open: false,
            qty_input,
            date_input,
            note_input,
            _subscriptions: subs,
            saving: false,
        });

        if let Some(cached_catalog) = cx.product_manager().active_products() {
            self.catalog_products = cached_catalog;
        } else {
            self.catalog_loading = true;
            let api = cx.api();
            let product_manager = cx.product_manager();
            cx.spawn_in(window, async move |this, cx| {
                let res = list_products(&api, "").await;
                let _ = this.update_in(cx, |page, _window, cx| {
                    page.catalog_loading = false;
                    if let Ok(products) = res {
                        product_manager.set_products(products.clone(), false);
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
        cx.notify();
    }

    pub(super) fn toggle_product_dropdown(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.purchase_form.as_mut() else {
            return;
        };
        if form.saving {
            return;
        }
        form.dropdown_open = !form.dropdown_open;
        let should_focus = form.dropdown_open;
        let input = form.product_search_input.clone();
        if should_focus {
            input.read(cx).focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }

    pub(super) fn select_catalog_product(
        &mut self,
        product_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let label = self
            .catalog_products
            .iter()
            .find(|p| p.id == product_id)
            .map(format_product_selection_label);
        let Some(form) = self.purchase_form.as_mut() else {
            return;
        };
        form.selected_product_id = Some(product_id);
        form.dropdown_open = false;
        let input = form.product_search_input.clone();
        if let Some(label_text) = label {
            form.suppress_search_change = true;
            input.update(cx, |state, cx| {
                state.set_value(label_text, window, cx);
            });
        }
        cx.notify();
    }

    pub(super) fn clear_product_selection(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.purchase_form.as_mut() else {
            return;
        };
        if form.saving {
            return;
        }
        form.selected_product_id = None;
        form.dropdown_open = true;
        form.suppress_search_change = true;
        let input = form.product_search_input.clone();
        input.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        input.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    pub(super) fn dismiss_purchase_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.purchase_form.as_mut() else {
            return;
        };
        if form.closing {
            return;
        }
        form.saving = false;
        form.closing = true;
        form.dropdown_open = false;
        let target_id = form.instance_id;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MODAL_EXIT_DURATION).await;
            let _ = this.update(cx, |page, cx| {
                if page
                    .purchase_form
                    .as_ref()
                    .is_some_and(|f| f.closing && f.instance_id == target_id)
                {
                    page.purchase_form = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn close_purchase_form(&mut self, cx: &mut Context<Self>) {
        if self
            .purchase_form
            .as_ref()
            .is_some_and(|f| f.saving || f.closing)
        {
            return;
        }
        self.dismiss_purchase_form(cx);
    }

    pub(super) fn submit_purchase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let customer_id = self.customer_id.clone();
        if self.catalog_products.is_empty() {
            cx.send_notification(
                NotificationType::Error,
                "Catálogo vacío",
                "No hay productos disponibles en el catálogo",
            );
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
            cx.send_notification(
                NotificationType::Error,
                "Producto requerido",
                "Selecciona un producto de la lista",
            );
            return;
        };

        let qty: i32 = match form.qty_input.read(cx).value().trim().parse::<i32>() {
            Ok(v) if v >= 1 => v,
            _ => {
                cx.send_notification(
                    NotificationType::Error,
                    "Cantidad inválida",
                    "La cantidad debe ser un entero mayor o igual a 1",
                );
                return;
            }
        };

        let purchased_at = form.date_input.read(cx).value().trim().to_string();
        if purchased_at.len() != 10 {
            cx.send_notification(
                NotificationType::Error,
                "Fecha inválida",
                "La fecha debe tener formato YYYY-MM-DD",
            );
            return;
        }

        let product_name = product.name.clone();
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
        }
        cx.notify();

        let api = cx.api();
        let invoice_manager = cx.invoice_manager();
        let dashboard_manager = cx.dashboard_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = create_customer_purchase(&api, &customer_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(_) => {
                    invoice_manager.invalidate();
                    dashboard_manager.invalidate();
                    page.dismiss_purchase_form(cx);
                    cx.send_notification(
                        NotificationType::Success,
                        "Compra agregada",
                        format!("{qty} × {product_name}"),
                    );
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.purchase_form.as_mut() {
                        f.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo registrar la compra",
                        err,
                    );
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
        let invoice_manager = cx.invoice_manager();
        let dashboard_manager = cx.dashboard_manager();

        cx.spawn_in(window, async move |this, cx| {
            let result = delete_customer_purchase(&api, &customer_id, &pid).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(()) => {
                    invoice_manager.invalidate();
                    dashboard_manager.invalidate();
                    cx.send_notification(
                        NotificationType::Success,
                        "Compra eliminada",
                        "El producto fue removido del cliente",
                    );
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo eliminar la compra",
                        err,
                    );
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

        let api = cx.api();
        let dashboard_manager = cx.dashboard_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = toggle_purchase_delivered(&api, &customer_id, &pid, next_delivered).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(updated) => {
                    dashboard_manager.invalidate();
                    let (title, desc) = if updated.is_delivered {
                        (
                            "Entrega confirmada",
                            format!("{} marcado como entregado", updated.description),
                        )
                    } else {
                        (
                            "Entrega pendiente",
                            format!("{} marcado pendiente de entrega", updated.description),
                        )
                    };
                    cx.send_notification(NotificationType::Success, title, desc);
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo actualizar la entrega",
                        err,
                    );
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

        let api = cx.api();
        let invoice_manager = cx.invoice_manager();
        let dashboard_manager = cx.dashboard_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = pay_customer_purchase(&api, &customer_id, &pid, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(updated) => {
                    invoice_manager.invalidate();
                    dashboard_manager.invalidate();
                    cx.send_notification(
                        NotificationType::Success,
                        "Compra pagada",
                        format!("{} marcado como pagado", updated.description),
                    );
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo registrar el pago",
                        err,
                    );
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
            instance_id: next_modal_instance_id(),
            closing: false,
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

    pub(super) fn dismiss_purchase_payment_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.purchase_payment_form.as_mut() else {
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
                    .purchase_payment_form
                    .as_ref()
                    .is_some_and(|f| f.closing && f.instance_id == target_id)
                {
                    page.purchase_payment_form = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn close_purchase_payment_form(&mut self, cx: &mut Context<Self>) {
        if self
            .purchase_payment_form
            .as_ref()
            .is_some_and(|f| f.saving || f.closing)
        {
            return;
        }
        self.dismiss_purchase_payment_form(cx);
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
        if form.saving || form.closing {
            return;
        }

        let amount = match parse_positive_money(
            form.amount_input.read(cx).value().as_ref(),
            "El monto a abonar",
        ) {
            Ok(v) if v.parse::<f64>().unwrap_or(0.0) > 0.0 => v,
            Ok(_) => {
                cx.send_notification(
                    NotificationType::Error,
                    "Monto inválido",
                    "El abono debe ser mayor a 0",
                );
                return;
            }
            Err(msg) => {
                cx.send_notification(NotificationType::Error, "Monto inválido", msg);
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
        }
        cx.notify();

        let api = cx.api();
        let invoice_manager = cx.invoice_manager();
        let dashboard_manager = cx.dashboard_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = pay_customer_purchase(&api, &customer_id, &purchase_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(updated) => {
                    invoice_manager.invalidate();
                    dashboard_manager.invalidate();
                    page.dismiss_purchase_payment_form(cx);
                    let (title, desc) = if updated.payment_status == "paid" {
                        (
                            "Compra pagada",
                            format!("{} liquidado en su totalidad", updated.description),
                        )
                    } else {
                        (
                            "Abono registrado",
                            format!("Abono registrado en {}", updated.description),
                        )
                    };
                    cx.send_notification(NotificationType::Success, title, desc);
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.purchase_payment_form.as_mut() {
                        f.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo registrar el abono",
                        err,
                    );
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
            instance_id: next_modal_instance_id(),
            closing: false,
            invoice_id,
            invoice_number,
            method: "sinpe",
            amount_input,
            reference_input,
            notes_input,
            _subscriptions: subs,
            saving: false,
        });
        cx.notify();
    }

    pub(super) fn set_payment_method(&mut self, method: &'static str, cx: &mut Context<Self>) {
        if let Some(f) = self.payment_form.as_mut() {
            f.method = method;
            cx.notify();
        }
    }

    pub(super) fn dismiss_payment_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.payment_form.as_mut() else {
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
                    .payment_form
                    .as_ref()
                    .is_some_and(|f| f.closing && f.instance_id == target_id)
                {
                    page.payment_form = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn close_payment_form(&mut self, cx: &mut Context<Self>) {
        if self
            .payment_form
            .as_ref()
            .is_some_and(|f| f.saving || f.closing)
        {
            return;
        }
        self.dismiss_payment_form(cx);
    }

    pub(super) fn submit_payment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let customer_id = self.customer_id.clone();
        let Some(form) = self.payment_form.as_ref() else {
            return;
        };
        if form.saving || form.closing {
            return;
        }

        let amount = match parse_positive_money(
            form.amount_input.read(cx).value().as_ref(),
            "El monto del abono",
        ) {
            Ok(v) if v.parse::<f64>().unwrap_or(0.0) > 0.0 => v,
            Ok(_) => {
                cx.send_notification(
                    NotificationType::Error,
                    "Monto inválido",
                    "El abono debe ser mayor a 0",
                );
                return;
            }
            Err(msg) => {
                cx.send_notification(NotificationType::Error, "Monto inválido", msg);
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
        }
        cx.notify();

        let api = cx.api();
        let invoice_manager = cx.invoice_manager();
        let dashboard_manager = cx.dashboard_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = record_invoice_payment(&api, &customer_id, &invoice_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(inv) => {
                    invoice_manager.update_invoice(&inv);
                    dashboard_manager.invalidate();
                    page.dismiss_payment_form(cx);
                    cx.send_notification(
                        NotificationType::Success,
                        "Abono registrado",
                        format!("Abono aplicado a Factura #{}", inv.invoice_number),
                    );
                    page.fetch_billing_data(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.payment_form.as_mut() {
                        f.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo registrar el abono",
                        err,
                    );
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
                    Ok(msg) => {
                        let title = if print {
                            "Factura lista para imprimir"
                        } else {
                            "PDF descargado"
                        };
                        cx.send_notification(NotificationType::Success, title, msg);
                    }
                    Err(err) => {
                        cx.send_notification(
                            NotificationType::Error,
                            "Error al generar PDF",
                            err,
                        );
                    }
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
