use std::sync::{Arc, RwLock};

use gpui::{App, Global};

use crate::api::products::Product;

#[derive(Default)]
struct ProductStore {
    items: Vec<Product>,
    all_loaded: bool,
    active_loaded: bool,
}

#[derive(Clone, Default)]
pub struct ProductManager {
    inner: Arc<RwLock<ProductStore>>,
}

impl Global for ProductManager {}

fn sort_products(items: &mut [Product]) {
    items.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
}

fn matches_query(product: &Product, needle: &str) -> bool {
    if product.name.to_lowercase().contains(needle) {
        return true;
    }
    [
        product.code.as_deref(),
        product.color.as_deref(),
        product.size.as_deref(),
        product.design_ref.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|field| field.to_lowercase().contains(needle))
}

impl ProductManager {
    pub fn has_all_loaded(&self) -> bool {
        self.inner.read().ok().is_some_and(|store| store.all_loaded)
    }

    pub fn active_products(&self) -> Option<Vec<Product>> {
        self.inner.read().ok().and_then(|store| {
            if !(store.all_loaded || store.active_loaded) {
                return None;
            }
            Some(
                store
                    .items
                    .iter()
                    .filter(|p| p.is_active)
                    .cloned()
                    .collect(),
            )
        })
    }

    pub fn list(&self, query: &str, include_inactive: bool) -> Vec<Product> {
        let needle = query.trim().to_lowercase();
        let Ok(store) = self.inner.read() else {
            return Vec::new();
        };

        store
            .items
            .iter()
            .filter(|product| include_inactive || product.is_active)
            .filter(|product| needle.is_empty() || matches_query(product, &needle))
            .cloned()
            .collect()
    }

    pub fn set_products(&self, mut products: Vec<Product>, includes_inactive: bool) {
        sort_products(&mut products);
        if let Ok(mut store) = self.inner.write() {
            store.items = products;
            store.all_loaded = includes_inactive;
            store.active_loaded = true;
        }
    }

    pub fn upsert(&self, product: Product) {
        if let Ok(mut store) = self.inner.write() {
            if let Some(existing) = store.items.iter_mut().find(|p| p.id == product.id) {
                *existing = product;
            } else {
                store.items.push(product);
            }
            sort_products(&mut store.items);
            store.active_loaded = true;
        }
    }

    pub fn clear(&self) {
        if let Ok(mut store) = self.inner.write() {
            store.items.clear();
            store.all_loaded = false;
            store.active_loaded = false;
        }
    }
}

pub trait ProductManagerExt {
    fn product_manager(&self) -> ProductManager;
}

impl ProductManagerExt for App {
    fn product_manager(&self) -> ProductManager {
        self.try_global::<ProductManager>()
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_product(id: &str, name: &str, code: Option<&str>, is_active: bool) -> Product {
        Product {
            id: id.to_string(),
            code: code.map(ToString::to_string),
            name: name.to_string(),
            color: Some("Negro".to_string()),
            size: Some("M".to_string()),
            design_ref: None,
            default_price: "5000.00".to_string(),
            is_active,
        }
    }

    #[test]
    fn filters_active_inactive_and_query_in_memory() {
        let manager = ProductManager::default();
        assert!(!manager.has_all_loaded());
        assert!(manager.active_products().is_none());

        manager.set_products(
            vec![
                sample_product("p2", "Suéter", Some("SUE-2"), false),
                sample_product("p1", "Camisa", Some("CAM-1"), true),
            ],
            true,
        );

        assert!(manager.has_all_loaded());
        assert_eq!(manager.list("", false).len(), 1);
        assert_eq!(manager.list("", true).len(), 2);
        assert_eq!(manager.list("", true)[0].name, "Camisa");
        assert_eq!(manager.list("sue-2", true).len(), 1);
        assert_eq!(manager.list("negro", false).len(), 1);
        assert_eq!(manager.active_products().map(|p| p.len()), Some(1));
    }

    #[test]
    fn upsert_updates_and_preserves_sort_and_clear_resets() {
        let manager = ProductManager::default();
        manager.set_products(vec![sample_product("p1", "Gorra", None, true)], true);
        manager.upsert(sample_product("p2", "Abrigo", Some("ABR"), true));
        manager.upsert(sample_product("p1", "Zapatilla", None, false));

        let all = manager.list("", true);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].name, "Abrigo");
        assert_eq!(all[1].name, "Zapatilla");
        assert_eq!(manager.active_products().map(|p| p.len()), Some(1));

        manager.clear();
        assert!(!manager.has_all_loaded());
        assert!(manager.active_products().is_none());
        assert!(manager.list("", true).is_empty());
    }
}
