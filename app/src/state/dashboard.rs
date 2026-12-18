use std::sync::{Arc, RwLock};

use gpui::{App, Global};

use crate::api::dashboard::DashboardData;

#[derive(Default)]
struct DashboardStore {
    data: DashboardData,
    loaded: bool,
    stale: bool,
}

#[derive(Clone, Default)]
pub struct DashboardManager {
    inner: Arc<RwLock<DashboardStore>>,
}

impl Global for DashboardManager {}

impl DashboardManager {
    pub fn has_loaded(&self) -> bool {
        self.inner.read().ok().is_some_and(|store| store.loaded)
    }

    pub fn is_fresh(&self) -> bool {
        self.inner
            .read()
            .ok()
            .is_some_and(|store| store.loaded && !store.stale)
    }

    pub fn data(&self) -> DashboardData {
        self.inner
            .read()
            .map(|store| store.data.clone())
            .unwrap_or_default()
    }

    pub fn set_data(&self, data: DashboardData) {
        if let Ok(mut store) = self.inner.write() {
            store.data = data;
            store.loaded = true;
            store.stale = false;
        }
    }

    pub fn invalidate(&self) {
        if let Ok(mut store) = self.inner.write() {
            store.stale = true;
        }
    }

    pub fn clear(&self) {
        if let Ok(mut store) = self.inner.write() {
            *store = DashboardStore::default();
        }
    }
}

pub trait DashboardManagerExt {
    fn dashboard_manager(&self) -> DashboardManager;
}

impl DashboardManagerExt for App {
    fn dashboard_manager(&self) -> DashboardManager {
        self.try_global::<DashboardManager>()
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::DashboardManager;
    use crate::api::dashboard::DashboardData;

    #[test]
    fn lifecycle_tracks_loaded_fresh_stale_and_clear() {
        let manager = DashboardManager::default();
        assert!(!manager.has_loaded());
        assert!(!manager.is_fresh());

        manager.set_data(DashboardData::default());
        assert!(manager.has_loaded());
        assert!(manager.is_fresh());

        manager.invalidate();
        assert!(manager.has_loaded());
        assert!(!manager.is_fresh());

        manager.clear();
        assert!(!manager.has_loaded());
        assert!(!manager.is_fresh());
    }
}
