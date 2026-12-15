use std::sync::{Arc, RwLock};

use gpui::{App, Global};

use crate::api::billing::CustomerInvoice;
use crate::api::invoices::{GlobalInvoice, GlobalInvoiceBatch, GlobalInvoicesSummary};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InvoiceStatusFilter {
    #[default]
    Todas,
    Pendientes,
    Abonadas,
    Pagadas,
}

#[derive(Default)]
struct InvoiceStore {
    batches: Vec<GlobalInvoiceBatch>,
    invoices: Vec<GlobalInvoice>,
    summary: GlobalInvoicesSummary,
    loaded: bool,
}

#[derive(Clone, Default)]
pub struct InvoiceManager {
    inner: Arc<RwLock<InvoiceStore>>,
}

impl Global for InvoiceManager {}

fn matches_batch_query(batch: &GlobalInvoiceBatch, needle: &str) -> bool {
    if batch.name.to_lowercase().contains(needle) {
        return true;
    }
    [
        batch.start_date.as_deref(),
        batch.end_date.as_deref(),
        batch.default_issue_date.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|part| part.to_lowercase().contains(needle))
}

fn matches_invoice_query(invoice: &GlobalInvoice, needle: &str) -> bool {
    if invoice.customer_name.to_lowercase().contains(needle)
        || format!("#{}", invoice.invoice_number).contains(needle)
        || invoice.invoice_number.to_string().contains(needle)
    {
        return true;
    }
    if let Some(period_name) = invoice.period_name.as_deref()
        && period_name.to_lowercase().contains(needle)
    {
        return true;
    }
    invoice
        .items
        .iter()
        .any(|item| item.description.to_lowercase().contains(needle))
}

fn matches_status_filter(status: &str, filter: InvoiceStatusFilter) -> bool {
    match filter {
        InvoiceStatusFilter::Todas => status != "cancelled",
        InvoiceStatusFilter::Pendientes => status == "pending" || status == "overdue",
        InvoiceStatusFilter::Abonadas => status == "partial",
        InvoiceStatusFilter::Pagadas => status == "paid",
    }
}

impl InvoiceManager {
    pub fn has_loaded(&self) -> bool {
        self.inner.read().ok().is_some_and(|store| store.loaded)
    }

    pub fn set_data(
        &self,
        batches: Vec<GlobalInvoiceBatch>,
        invoices: Vec<GlobalInvoice>,
        summary: GlobalInvoicesSummary,
    ) {
        if let Ok(mut store) = self.inner.write() {
            store.batches = batches;
            store.invoices = invoices;
            store.summary = summary;
            store.loaded = true;
        }
    }

    pub fn summary(&self) -> GlobalInvoicesSummary {
        self.inner
            .read()
            .map(|store| store.summary.clone())
            .unwrap_or_default()
    }

    pub fn batches(&self, query: &str) -> Vec<GlobalInvoiceBatch> {
        let needle = query.trim().to_lowercase();
        let Ok(store) = self.inner.read() else {
            return Vec::new();
        };

        store
            .batches
            .iter()
            .filter(|batch| needle.is_empty() || matches_batch_query(batch, &needle))
            .cloned()
            .collect()
    }

    pub fn find_batch(&self, batch_id: &str) -> Option<GlobalInvoiceBatch> {
        self.inner
            .read()
            .ok()
            .and_then(|store| store.batches.iter().find(|b| b.id == batch_id).cloned())
    }

    pub fn invoices(
        &self,
        query: &str,
        status_filter: InvoiceStatusFilter,
        batch_id: Option<&str>,
    ) -> Vec<GlobalInvoice> {
        let needle = query.trim().to_lowercase();
        let Ok(store) = self.inner.read() else {
            return Vec::new();
        };

        store
            .invoices
            .iter()
            .filter(|inv| batch_id.is_none_or(|bid| inv.period_id.as_deref() == Some(bid)))
            .filter(|inv| matches_status_filter(&inv.status, status_filter))
            .filter(|inv| needle.is_empty() || matches_invoice_query(inv, &needle))
            .cloned()
            .collect()
    }

    pub fn apply_generated_batch(
        &self,
        batch: GlobalInvoiceBatch,
        new_invoices: Vec<GlobalInvoice>,
    ) {
        if let Ok(mut store) = self.inner.write() {
            store.batches.insert(0, batch);
            for inv in new_invoices.into_iter().rev() {
                if let Some(existing) = store.invoices.iter_mut().find(|i| i.id == inv.id) {
                    *existing = inv;
                } else {
                    store.invoices.insert(0, inv);
                }
            }
            store.loaded = false;
        }
    }

    pub fn update_invoice(&self, updated: &CustomerInvoice) {
        if let Ok(mut store) = self.inner.write() {
            if let Some(existing) = store.invoices.iter_mut().find(|i| i.id == updated.id) {
                existing.status = updated.status.clone();
                existing.paid_amount = updated.paid_amount.clone();
                existing.remaining_amount = updated.remaining_amount.clone();
                existing.items = updated.items.clone();
                existing.payments = updated.payments.clone();
                existing.pdf_key = updated.pdf_key.clone();
            }
            store.loaded = false;
        }
    }

    pub fn invalidate(&self) {
        if let Ok(mut store) = self.inner.write() {
            store.loaded = false;
        }
    }

    pub fn clear(&self) {
        if let Ok(mut store) = self.inner.write() {
            store.batches.clear();
            store.invoices.clear();
            store.summary = GlobalInvoicesSummary::default();
            store.loaded = false;
        }
    }
}

pub trait InvoiceManagerExt {
    fn invoice_manager(&self) -> InvoiceManager;
}

impl InvoiceManagerExt for App {
    fn invoice_manager(&self) -> InvoiceManager {
        self.try_global::<InvoiceManager>()
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_batch(id: &str, name: &str) -> GlobalInvoiceBatch {
        GlobalInvoiceBatch {
            id: id.to_string(),
            name: name.to_string(),
            start_date: Some("2026-12-01".to_string()),
            end_date: Some("2026-12-10".to_string()),
            default_issue_date: Some("2026-12-10".to_string()),
            default_due_date: Some("2026-12-17".to_string()),
            pdf_key: Some(format!("invoices/batches/lote-{id}.pdf")),
            is_closed: false,
            invoices_count: 2,
            items_count: 3,
            paid_count: 1,
            partial_count: 0,
            pending_count: 1,
            total_amount: "20000.00".to_string(),
            paid_amount: "10000.00".to_string(),
            remaining_amount: "10000.00".to_string(),
        }
    }

    fn sample_invoice(
        id: &str,
        num: i32,
        customer_name: &str,
        period_id: &str,
        status: &str,
    ) -> GlobalInvoice {
        GlobalInvoice {
            id: id.to_string(),
            invoice_number: num,
            customer_id: format!("cust-{id}"),
            customer_name: customer_name.to_string(),
            customer_phone: None,
            customer_address: None,
            period_id: Some(period_id.to_string()),
            period_name: Some("Corte Diciembre".to_string()),
            period_start: Some("2026-12-01".to_string()),
            issue_date: "2026-12-10".to_string(),
            due_date: "2026-12-17".to_string(),
            status: status.to_string(),
            subtotal: "8500.00".to_string(),
            shipping_cost: "1500.00".to_string(),
            discount: "0.00".to_string(),
            total: "10000.00".to_string(),
            paid_amount: "0.00".to_string(),
            remaining_amount: "10000.00".to_string(),
            items_count: 1,
            pdf_key: None,
            notes: None,
            items: Vec::new(),
            payments: Vec::new(),
        }
    }

    #[test]
    fn filters_batches_and_invoices_in_memory_and_clears() {
        let manager = InvoiceManager::default();
        assert!(!manager.has_loaded());

        manager.set_data(
            vec![sample_batch("b1", "Corte 10 Diciembre")],
            vec![
                sample_invoice("i1", 301, "Lianeth Segura", "b1", "pending"),
                sample_invoice("i2", 302, "Katherine Ramírez", "b1", "paid"),
            ],
            GlobalInvoicesSummary {
                total_batches: 1,
                total_invoices: 2,
                ..Default::default()
            },
        );

        assert!(manager.has_loaded());
        assert_eq!(manager.batches("diciembre").len(), 1);
        assert_eq!(
            manager.invoices("", InvoiceStatusFilter::Todas, None).len(),
            2
        );
        assert_eq!(
            manager
                .invoices("", InvoiceStatusFilter::Pendientes, None)
                .len(),
            1
        );
        assert_eq!(
            manager
                .invoices("katherine", InvoiceStatusFilter::Pagadas, Some("b1"))
                .len(),
            1
        );

        manager.clear();
        assert!(!manager.has_loaded());
        assert!(manager.batches("").is_empty());
        assert!(
            manager
                .invoices("", InvoiceStatusFilter::Todas, None)
                .is_empty()
        );
    }
}
