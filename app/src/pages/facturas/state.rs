use std::collections::HashSet;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::billing::{
    RecordPaymentPayload, add_days_iso, download_invoice_pdf, open_pdf_for_print,
    parse_positive_money, record_invoice_payment, save_pdf_to_downloads, today_iso_date,
};
use crate::api::invoices::{
    GenerateGlobalBatchPayload, download_batch_pdf, fetch_global_invoices, generate_global_batch,
    open_batch_pdf_for_print, preview_global_invoices, save_batch_pdf_to_downloads,
};
use crate::components::modal::{MODAL_EXIT_DURATION, next_modal_instance_id};
use crate::state::{
    CustomerManagerExt as _, DashboardManagerExt as _, InvoiceManagerExt as _,
    NotificationExt as _, NotificationType,
};

use super::tabs::FacturasTab;
use super::{FacturasPage, GlobalBatchForm, GlobalPaymentForm};

fn opt_trimmed(input: &Entity<InputState>, cx: &App) -> Option<String> {
    let s = input.read(cx).value().trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn subscribe_focus_list(
    fields: &[&Entity<InputState>],
    window: &mut Window,
    cx: &mut Context<FacturasPage>,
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

impl FacturasPage {
    pub(super) fn refresh_from_backend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.request_seq = self.request_seq.wrapping_add(1);
        let seq = self.request_seq;
        self.loading = true;
        self.error = None;
        cx.notify();

        let api = cx.api();
        let manager = cx.invoice_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = fetch_global_invoices(&api).await;
            let _ = this.update_in(cx, |page, _window, cx| {
                if page.request_seq != seq {
                    return;
                }
                page.loading = false;
                match result {
                    Ok(resp) => {
                        manager.set_data(resp.batches, resp.invoices, resp.summary);
                        page.sync_visible(cx);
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

    pub(super) fn open_generate_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = today_iso_date();
        let due = add_days_iso(&today, 7);

        let name_input = cx.new(|cx| InputState::new(window, cx));
        let issue_date_input = cx.new(|cx| InputState::new(window, cx).default_value(today.clone()));
        let due_date_input = cx.new(|cx| InputState::new(window, cx).default_value(due));
        let notes_input = cx.new(|cx| InputState::new(window, cx));

        let mut subs = subscribe_focus_list(
            &[&name_input, &issue_date_input, &due_date_input, &notes_input],
            window,
            cx,
        );
        let issue_enter_sub = cx.subscribe_in(
            &issue_date_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.reload_preview(window, cx);
                }
            },
        );
        subs.push(issue_enter_sub);
        name_input.read(cx).focus_handle(cx).focus(window, cx);

        self.generate_form = Some(GlobalBatchForm {
            instance_id: next_modal_instance_id(),
            closing: false,
            name_input,
            issue_date_input,
            due_date_input,
            notes_input,
            preview_loading: true,
            preview_error: None,
            candidates: Vec::new(),
            selected_customer_ids: HashSet::new(),
            saving: false,
            _subscriptions: subs,
        });
        cx.notify();

        self.load_preview_for_date(today, window, cx);
    }

    pub(super) fn reload_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.generate_form.as_mut() else {
            return;
        };
        if form.saving {
            return;
        }
        let issue_date = form.issue_date_input.read(cx).value().trim().to_string();
        if issue_date.len() != 10 {
            cx.send_notification(
                NotificationType::Error,
                "Fecha inválida",
                "La fecha de emisión debe tener formato YYYY-MM-DD",
            );
            return;
        }
        form.preview_loading = true;
        form.preview_error = None;
        cx.notify();

        self.load_preview_for_date(issue_date, window, cx);
    }

    fn load_preview_for_date(
        &mut self,
        issue_date: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let res = preview_global_invoices(&api, &issue_date).await;
            let _ = this.update_in(cx, |page, window, cx| {
                let Some(form) = page.generate_form.as_mut() else {
                    return;
                };
                form.preview_loading = false;
                match res {
                    Ok(preview) => {
                        form.preview_error = None;
                        if form.name_input.read(cx).value().trim().is_empty() {
                            form.name_input.update(cx, |state, cx| {
                                state.set_value(preview.suggested_name.clone(), window, cx);
                            });
                        }
                        form.selected_customer_ids = preview
                            .customers
                            .iter()
                            .map(|c| c.customer_id.clone())
                            .collect();
                        form.candidates = preview.customers;
                    }
                    Err(err) => {
                        form.preview_error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn toggle_customer_selected(
        &mut self,
        customer_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.generate_form.as_mut() else {
            return;
        };
        if form.saving {
            return;
        }
        if !form.selected_customer_ids.remove(&customer_id) {
            form.selected_customer_ids.insert(customer_id);
        }
        cx.notify();
    }

    pub(super) fn toggle_select_all_customers(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.generate_form.as_mut() else {
            return;
        };
        if form.saving {
            return;
        }
        if form.selected_customer_ids.len() == form.candidates.len() {
            form.selected_customer_ids.clear();
        } else {
            form.selected_customer_ids = form
                .candidates
                .iter()
                .map(|c| c.customer_id.clone())
                .collect();
        }
        cx.notify();
    }

    pub(super) fn dismiss_generate_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.generate_form.as_mut() else {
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
                    .generate_form
                    .as_ref()
                    .is_some_and(|f| f.closing && f.instance_id == target_id)
                {
                    page.generate_form = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn close_generate_form(&mut self, cx: &mut Context<Self>) {
        if self
            .generate_form
            .as_ref()
            .is_some_and(|f| f.saving || f.closing)
        {
            return;
        }
        self.dismiss_generate_form(cx);
    }

    pub(super) fn submit_generate_batch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.generate_form.as_ref() else {
            return;
        };
        if form.saving || form.closing || form.preview_loading {
            return;
        }

        let issue_date = form.issue_date_input.read(cx).value().trim().to_string();
        let due_date = form.due_date_input.read(cx).value().trim().to_string();
        if issue_date.len() != 10 || due_date.len() != 10 {
            cx.send_notification(
                NotificationType::Error,
                "Fechas inválidas",
                "Las fechas deben tener formato YYYY-MM-DD",
            );
            return;
        }

        if form.selected_customer_ids.is_empty() {
            cx.send_notification(
                NotificationType::Error,
                "Sin clientes seleccionados",
                "Selecciona al menos un cliente con compras pendientes",
            );
            return;
        }

        let selected_ids: Vec<String> = form
            .candidates
            .iter()
            .filter(|c| form.selected_customer_ids.contains(&c.customer_id))
            .map(|c| c.customer_id.clone())
            .collect();

        let payload = GenerateGlobalBatchPayload {
            name: opt_trimmed(&form.name_input, cx),
            issue_date,
            due_date,
            customer_ids: selected_ids.clone(),
            notes: opt_trimmed(&form.notes_input, cx),
        };

        if let Some(f) = self.generate_form.as_mut() {
            f.saving = true;
        }
        cx.notify();

        let api = cx.api();
        let invoice_manager = cx.invoice_manager();
        let customer_manager = cx.customer_manager();
        let dashboard_manager = cx.dashboard_manager();

        cx.spawn_in(window, async move |this, cx| {
            let result = generate_global_batch(&api, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(resp) => {
                    let count = resp.batch.invoices_count;
                    let batch_name = resp.batch.name.clone();
                    invoice_manager.apply_generated_batch(resp.batch, resp.invoices);
                    customer_manager.invalidate_details(&selected_ids);
                    dashboard_manager.invalidate();
                    page.dismiss_generate_form(cx);
                    page.active_tab = FacturasTab::Lotes;
                    page.selected_batch_id = None;
                    cx.send_notification(
                        NotificationType::Success,
                        "Corte global generado",
                        format!("{batch_name} · {count} facturas en PDF 2×2"),
                    );
                    page.sync_visible(cx);
                    page.refresh_from_backend(window, cx);
                }
                Err(err) => {
                    if let Some(f) = page.generate_form.as_mut() {
                        f.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo generar el corte global",
                        err,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn download_or_print_batch(
        &mut self,
        batch_id: String,
        batch_name: String,
        print: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.batch_pdf_busy_id.is_some() {
            return;
        }
        self.batch_pdf_busy_id = Some(batch_id.clone());
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let res = download_batch_pdf(&api, &batch_id).await;
            let outcome = res.and_then(|bytes| {
                if print {
                    open_batch_pdf_for_print(&batch_name, &bytes)
                        .map(|p| format!("Lote 2×2 abierto ({})", p.display()))
                } else {
                    save_batch_pdf_to_downloads(&batch_name, &bytes)
                        .map(|p| format!("PDF 2×2 guardado en {}", p.display()))
                }
            });

            let _ = this.update_in(cx, |page, _window, cx| {
                page.batch_pdf_busy_id = None;
                match outcome {
                    Ok(msg) => {
                        let title = if print {
                            "Lote listo para imprimir"
                        } else {
                            "PDF 2×2 descargado"
                        };
                        cx.send_notification(NotificationType::Success, title, msg);
                    }
                    Err(err) => {
                        cx.send_notification(
                            NotificationType::Error,
                            "Error al obtener PDF del lote",
                            err,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn download_or_print_single_invoice(
        &mut self,
        customer_id: String,
        invoice_id: String,
        invoice_number: i32,
        print: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.invoice_pdf_busy_id.is_some() {
            return;
        }
        self.invoice_pdf_busy_id = Some(invoice_id.clone());
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let res = download_invoice_pdf(&api, &customer_id, &invoice_id).await;
            let outcome = res.and_then(|bytes| {
                if print {
                    open_pdf_for_print(invoice_number, &bytes)
                        .map(|p| format!("PDF abierto ({})", p.display()))
                } else {
                    save_pdf_to_downloads(invoice_number, &bytes)
                        .map(|p| format!("PDF guardado en {}", p.display()))
                }
            });

            let _ = this.update_in(cx, |page, _window, cx| {
                page.invoice_pdf_busy_id = None;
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
                            "Error al descargar PDF",
                            err,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_payment_form(
        &mut self,
        customer_id: String,
        customer_name: String,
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

        self.payment_form = Some(GlobalPaymentForm {
            instance_id: next_modal_instance_id(),
            closing: false,
            customer_id,
            customer_name,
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

        let customer_id = form.customer_id.clone();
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
        let customer_manager = cx.customer_manager();
        let dashboard_manager = cx.dashboard_manager();

        cx.spawn_in(window, async move |this, cx| {
            let result = record_invoice_payment(&api, &customer_id, &invoice_id, &payload).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(inv) => {
                    invoice_manager.update_invoice(&inv);
                    customer_manager.invalidate_detail(&customer_id);
                    dashboard_manager.invalidate();
                    page.dismiss_payment_form(cx);
                    cx.send_notification(
                        NotificationType::Success,
                        "Abono registrado",
                        format!("Abono aplicado a Factura #{}", inv.invoice_number),
                    );
                    page.refresh_from_backend(window, cx);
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
}
