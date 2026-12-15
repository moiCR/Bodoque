use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use gpui::{App, Global};

use crate::api::billing::{CustomerInvoice, InvoicesSummary, PurchaseItem, PurchaseSummary};
use crate::api::customers::Customer;
use crate::api::products::Product;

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
    details: HashMap<String, CachedCustomerDetail>,
    catalog_products: Option<Vec<Product>>,
}

#[derive(Clone, Default)]
pub struct CustomerManager {
    inner: Arc<RwLock<CustomerStore>>,
}

impl Global for CustomerManager {}

impl CustomerManager {
    pub fn get_detail(&self, customer_id: &str) -> Option<CachedCustomerDetail> {
        self.inner
            .read()
            .ok()
            .and_then(|store| store.details.get(customer_id).cloned())
    }

    pub fn put_detail(&self, detail: CachedCustomerDetail) {
        if let Ok(mut store) = self.inner.write() {
            store.details.insert(detail.customer.id.clone(), detail);
        }
    }

    pub fn update_customer(&self, customer: Customer) {
        if let Ok(mut store) = self.inner.write()
            && let Some(entry) = store.details.get_mut(&customer.id)
        {
            entry.customer = customer;
        }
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

    pub fn catalog_products(&self) -> Option<Vec<Product>> {
        self.inner
            .read()
            .ok()
            .and_then(|store| store.catalog_products.clone())
    }

    pub fn set_catalog_products(&self, products: Vec<Product>) {
        if let Ok(mut store) = self.inner.write() {
            store.catalog_products = Some(products);
        }
    }

    pub fn clear(&self) {
        if let Ok(mut store) = self.inner.write() {
            store.details.clear();
            store.catalog_products = None;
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
    fn catalog_products_and_clear_lifecycle() {
        let manager = CustomerManager::default();
        assert!(manager.catalog_products().is_none());

        manager.set_catalog_products(vec![Product {
            id: "prod-1".to_string(),
            code: Some("COD-1".to_string()),
            name: "Gorra".to_string(),
            color: None,
            size: None,
            design_ref: None,
            default_price: "6000.00".to_string(),
            is_active: true,
        }]);
        assert_eq!(manager.catalog_products().map(|p| p.len()), Some(1));

        manager.put_detail(CachedCustomerDetail {
            customer: sample_customer("c1", "Ana", "0.00", "0.00"),
            purchases: Vec::new(),
            purchase_summary: PurchaseSummary::default(),
            invoices: Vec::new(),
            invoices_summary: InvoicesSummary::default(),
        });
        assert!(manager.get_detail("c1").is_some());

        manager.clear();
        assert!(manager.get_detail("c1").is_none());
        assert!(manager.catalog_products().is_none());
    }
}
