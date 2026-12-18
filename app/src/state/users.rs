use std::sync::{Arc, RwLock};

use gpui::{App, Global};

use crate::api::users::ManagedUser;

#[derive(Default)]
struct UserStore {
    users: Vec<ManagedUser>,
    loaded: bool,
}

#[derive(Clone, Default)]
pub struct UserManager {
    inner: Arc<RwLock<UserStore>>,
}

impl Global for UserManager {}

impl UserManager {
    pub fn has_loaded(&self) -> bool {
        self.inner.read().ok().is_some_and(|store| store.loaded)
    }

    pub fn users(&self) -> Vec<ManagedUser> {
        self.inner
            .read()
            .map(|store| store.users.clone())
            .unwrap_or_default()
    }

    pub fn set_users(&self, users: Vec<ManagedUser>) {
        if let Ok(mut store) = self.inner.write() {
            store.users = users;
            store.loaded = true;
        }
    }

    pub fn upsert_user(&self, user: ManagedUser) {
        if let Ok(mut store) = self.inner.write() {
            if let Some(existing) = store.users.iter_mut().find(|u| u.id == user.id) {
                *existing = user;
            } else {
                store.users.insert(0, user);
            }
        }
    }

    pub fn clear(&self) {
        if let Ok(mut store) = self.inner.write() {
            *store = UserStore::default();
        }
    }
}

pub trait UserManagerExt {
    fn user_manager(&self) -> UserManager;
}

impl UserManagerExt for App {
    fn user_manager(&self) -> UserManager {
        self.try_global::<UserManager>()
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::UserManager;
    use crate::api::users::ManagedUser;

    fn sample_user(id: &str, username: &str, role: &str) -> ManagedUser {
        ManagedUser {
            id: id.to_string(),
            email: format!("{username}@bodoque.com"),
            username: username.to_string(),
            name: Some(username.to_string()),
            lastname: None,
            role: role.to_string(),
            is_active: true,
        }
    }

    #[test]
    fn caches_upserts_and_clears_users() {
        let manager = UserManager::default();
        assert!(!manager.has_loaded());
        assert!(manager.users().is_empty());

        manager.set_users(vec![sample_user("u-1", "admin", "admin")]);
        assert!(manager.has_loaded());
        assert_eq!(manager.users().len(), 1);

        manager.upsert_user(sample_user("u-2", "luis", "staff"));
        assert_eq!(manager.users().len(), 2);
        assert_eq!(manager.users()[0].username, "luis");

        let mut updated = sample_user("u-2", "luis", "admin");
        updated.is_active = false;
        manager.upsert_user(updated);
        assert_eq!(manager.users().len(), 2);
        assert_eq!(manager.users()[0].role, "admin");
        assert!(!manager.users()[0].is_active);

        manager.clear();
        assert!(!manager.has_loaded());
        assert!(manager.users().is_empty());
    }
}
