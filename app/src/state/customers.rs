use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use gpui::{App, Global};

use crate::api::billing::{CustomerInvoice, InvoicesSummary, PurchaseItem, PurchaseSummary};
use crate::api::customers::Customer;

#[derive(Debug, Clone)]
pub struct CachedCustomerDetail {
    pub customer: Customer,
    pub purchases: Vec<PurchaseItem>,
    pub purchase_summary: PurchaseSummary,
    pub invoices: Vec<CustomerInvoice>,
    pub invoices_summary: InvoicesSummary,
}

#[derive(Default)]
struct CustomerStore {
    list: Vec<Customer>,
    all_loaded: bool,
    details: HashMap<String, CachedCustomerDetail>,
}

#[derive(Clone, Default)]
pub struct CustomerManager {
    inner: Arc<RwLock<CustomerStore>>,
}

impl Global for CustomerManager {}

fn sort_customers(items: &mut [Customer]) {
    items.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
}

fn matches_customer_query(customer: &Customer, needle: &str) -> bool {
    if customer.name.to_lowercase().contains(needle) {
        return true;
    }
    [
        customer.phone.as_deref(),
        customer.email.as_deref(),
        customer.address.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|field| field.to_lowercase().contains(needle))
}

fn upsert_in_list(list: &mut Vec<Customer>, customer: Customer) {
    if let Some(existing) = list.iter_mut().find(|c| c.id == customer.id) {
        *existing = customer;
    } else {
        list.push(customer);
    }
}

impl CustomerManager {
    pub fn has_all_loaded(&self) -> bool {
        self.inner.read().ok().is_some_and(|store| store.all_loaded)
    }

    pub fn set_customers(&self, mut customers: Vec<Customer>, includes_inactive: bool) {
        sort_customers(&mut customers);
        if let Ok(mut store) = self.inner.write() {
            for customer in &customers {
                if let Some(entry) = store.details.get_mut(&customer.id) {
                    entry.customer = customer.clone();
                }
            }
            if includes_inactive {
                store.list = customers;
                store.all_loaded = true;
            } else {
                for customer in customers {
                    upsert_in_list(&mut store.list, customer);
                }
                sort_customers(&mut store.list);
            }
        }
    }

    pub fn list(&self, query: &str, include_inactive: bool) -> Vec<Customer> {
        let needle = query.trim().to_lowercase();
        let Ok(store) = self.inner.read() else {
            return Vec::new();
        };

        store
            .list
            .iter()
            .filter(|customer| include_inactive || customer.is_active)
            .filter(|customer| needle.is_empty() || matches_customer_query(customer, &needle))
            .cloned()
            .collect()
    }

    pub fn get_summary(&self, customer_id: &str) -> Option<Customer> {
        self.inner.read().ok().and_then(|store| {
            store
                .details
                .get(customer_id)
                .map(|detail| detail.customer.clone())
                .or_else(|| store.list.iter().find(|c| c.id == customer_id).cloned())
        })
    }

    pub fn upsert_customer(&self, customer: Customer) {
        if let Ok(mut store) = self.inner.write() {
            if let Some(entry) = store.details.get_mut(&customer.id) {
                entry.customer = customer.clone();
            }
            upsert_in_list(&mut store.list, customer);
            sort_customers(&mut store.list);
        }
    }

    pub fn get_detail(&self, customer_id: &str) -> Option<CachedCustomerDetail> {
        self.inner
            .read()
            .ok()
            .and_then(|store| store.details.get(customer_id).cloned())
    }

    pub fn put_detail(&self, detail: CachedCustomerDetail) {
        if let Ok(mut store) = self.inner.write() {
            upsert_in_list(&mut store.list, detail.customer.clone());
            sort_customers(&mut store.list);
            store.details.insert(detail.customer.id.clone(), detail);
        }
    }

    pub fn update_customer(&self, customer: Customer) {
        self.upsert_customer(customer);
    }

    pub fn sync_from_list(&self, customers: &[Customer]) {
        if let Ok(mut store) = self.inner.write() {
            for customer in customers {
                if let Some(entry) = store.details.get_mut(&customer.id) {
                    entry.customer = customer.clone();
                }
            }
        }
    }

    pub fn clear(&self) {
        if let Ok(mut store) = self.inner.write() {
            store.list.clear();
            store.all_loaded = false;
            store.details.clear();
        }
    }

    pub fn invalidate_detail(&self, customer_id: &str) {
        if let Ok(mut store) = self.inner.write() {
            store.details.remove(customer_id);
        }
    }

    pub fn invalidate_details(&self, customer_ids: &[String]) {
        if let Ok(mut store) = self.inner.write() {
            for id in customer_ids {
                store.details.remove(id);
            }
        }
    }
}

pub trait CustomerManagerExt {
    fn customer_manager(&self) -> CustomerManager;
}

impl CustomerManagerExt for App {
    fn customer_manager(&self) -> CustomerManager {
        self.try_global::<CustomerManager>()
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_customer(id: &str, name: &str, paid: &str, owed: &str) -> Customer {
        Customer {
            id: id.to_string(),
            name: name.to_string(),
            phone: Some("72799671".to_string()),
            email: None,
            address: Some("Cartago".to_string()),
            latitude: None,
            longitude: None,
            default_shipping: "1500.00".to_string(),
            notes: None,
            is_active: true,
            products_count: 2,
            total_paid: paid.to_string(),
            total_owed: owed.to_string(),
            created_at: "2026-12-14T00:00:00Z".to_string(),
            updated_at: "2026-12-14T00:00:00Z".to_string(),
        }
    }

    fn sample_purchase(id: &str, customer_id: &str) -> PurchaseItem {
        PurchaseItem {
            id: id.to_string(),
            customer_id: customer_id.to_string(),
            invoice_id: None,
            invoice_number: None,
            invoice_status: None,
            product_id: None,
            purchased_at: "2026-12-14".to_string(),
            position: 0,
            quantity: 1,
            description: "Camisa".to_string(),
            product_code: None,
            variant_label: None,
            note: None,
            unit_price: "5000.00".to_string(),
            line_total: "5000.00".to_string(),
            is_delivered: false,
            delivered_at: None,
            paid_amount: "0.00".to_string(),
            remaining_amount: "5000.00".to_string(),
            payment_status: "pending".to_string(),
        }
    }

    #[test]
    fn put_get_and_sync_preserves_cached_billing_data() {
        let manager = CustomerManager::default();
        assert!(manager.get_detail("c1").is_none());

        manager.put_detail(CachedCustomerDetail {
            customer: sample_customer("c1", "Moisés", "1000.00", "4000.00"),
            purchases: vec![sample_purchase("p1", "c1")],
            purchase_summary: PurchaseSummary {
                total_count: 1,
                uninvoiced_count: 1,
                uninvoiced_total: "5000.00".to_string(),
            },
            invoices: Vec::new(),
            invoices_summary: InvoicesSummary::default(),
        });

        manager.sync_from_list(&[sample_customer(
            "c1",
            "Moisés Marenco",
            "2500.00",
            "2500.00",
        )]);

        let cached = manager.get_detail("c1").expect("detail should be cached");
        assert_eq!(cached.customer.name, "Moisés Marenco");
        assert_eq!(cached.customer.total_paid, "2500.00");
        assert_eq!(cached.purchases.len(), 1);
        assert_eq!(cached.purchases[0].id, "p1");
    }

    #[test]
    fn filters_active_inactive_and_query_in_memory_and_syncs_list() {
        let manager = CustomerManager::default();
        assert!(!manager.has_all_loaded());

        let mut inactive = sample_customer("c2", "Ana Inactiva", "0.00", "0.00");
        inactive.is_active = false;
        inactive.address = Some("Heredia".to_string());

        let mut active = sample_customer("c1", "Carlos Mora", "5000.00", "0.00");
        active.phone = Some("88881111".to_string());
        active.address = Some("San José".to_string());

        manager.set_customers(vec![inactive, active], true);
        assert!(manager.has_all_loaded());
        assert_eq!(manager.list("", false).len(), 1);
        assert_eq!(manager.list("", true).len(), 2);
        assert_eq!(manager.list("heredia", true).len(), 1);
        assert_eq!(manager.list("8888", false).len(), 1);
        assert_eq!(
            manager.get_summary("c1").map(|c| c.name),
            Some("Carlos Mora".to_string())
        );

        let added = sample_customer("c3", "Beto Nuevo", "0.00", "1000.00");
        manager.upsert_customer(added);
        let active_names: Vec<String> = manager
            .list("", false)
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(active_names, vec!["Beto Nuevo", "Carlos Mora"]);
    }

    #[test]
    fn clear_removes_cached_list_and_details() {
        let manager = CustomerManager::default();
        manager.set_customers(vec![sample_customer("c1", "Ana", "0.00", "0.00")], true);
        manager.put_detail(CachedCustomerDetail {
            customer: sample_customer("c1", "Ana", "0.00", "0.00"),
            purchases: Vec::new(),
            purchase_summary: PurchaseSummary::default(),
            invoices: Vec::new(),
            invoices_summary: InvoicesSummary::default(),
        });
        assert!(manager.has_all_loaded());
        assert!(manager.get_detail("c1").is_some());

        manager.clear();
        assert!(!manager.has_all_loaded());
        assert!(manager.list("", true).is_empty());
        assert!(manager.get_detail("c1").is_none());
    }
}
