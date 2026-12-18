use std::time::Instant;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::users::{
    CreateUserPayload, ManagedUser, UpdateProfilePayload, UpdateUserPayload, create_user,
    list_users, update_my_profile, update_user,
};
use crate::auth::AuthExt;
use crate::pages::layout::RootLayout;
use crate::state::{
    CustomerManagerExt as _, DashboardManagerExt as _, InvoiceManagerExt as _,
    NotificationExt as _, NotificationType, ProductManagerExt as _, UserManagerExt as _,
};

use super::motion::SettingsView;

pub struct ProfileFormState {
    pub name_input: Entity<InputState>,
    pub lastname_input: Entity<InputState>,
    pub username_input: Entity<InputState>,
    pub email_input: Entity<InputState>,
    pub current_password_input: Entity<InputState>,
    pub new_password_input: Entity<InputState>,
    pub saving: bool,
    pub _subscriptions: Vec<gpui::Subscription>,
}

pub struct UserFormState {
    pub editing_id: Option<String>,
    pub name_input: Entity<InputState>,
    pub lastname_input: Entity<InputState>,
    pub username_input: Entity<InputState>,
    pub email_input: Entity<InputState>,
    pub password_input: Entity<InputState>,
    pub role: &'static str,
    pub is_active: bool,
    pub saving: bool,
    pub _subscriptions: Vec<gpui::Subscription>,
}

#[derive(Default)]
pub struct DockSettingsState {
    pub open: bool,
    pub view: SettingsView,
    pub morph_changed_at: Option<Instant>,
    pub view_changed_at: Option<Instant>,
    pub view_direction: f32,
    pub profile_form: Option<ProfileFormState>,
    pub user_form: Option<UserFormState>,
    pub users_loading: bool,
    pub users_error: Option<String>,
    pub users_request_seq: u64,
}

fn opt_trimmed(input: &Entity<InputState>, cx: &App) -> Option<String> {
    let value = input.read(cx).value().trim().to_string();
    if value.is_empty() { None } else { Some(value) }
}

fn subscribe_fields(
    fields: &[&Entity<InputState>],
    window: &mut Window,
    cx: &mut Context<RootLayout>,
) -> Vec<gpui::Subscription> {
    fields
        .iter()
        .map(|field| {
            cx.subscribe_in(field, window, |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Focus | InputEvent::Blur) {
                    cx.notify();
                }
            })
        })
        .collect()
}

pub fn perform_logout(window: &mut Window, cx: &mut App) {
    cx.logout();
    cx.customer_manager().clear();
    cx.dashboard_manager().clear();
    cx.invoice_manager().clear();
    cx.product_manager().clear();
    cx.user_manager().clear();
    cx.send_notification(
        NotificationType::Info,
        "Sesión cerrada",
        "Tus datos en memoria fueron limpiados",
    );
    if let Some(manager) = router(window, cx) {
        manager.update(cx, |m, cx| {
            let _ = m.replace("/login", cx);
        });
    }
}

impl DockSettingsState {
    pub fn reset(&mut self) {
        self.open = false;
        self.view = SettingsView::Menu;
        self.morph_changed_at = None;
        self.view_changed_at = None;
        self.view_direction = 1.0;
        self.profile_form = None;
        self.user_form = None;
        self.users_loading = false;
        self.users_error = None;
    }

    pub fn open_menu(&mut self, now: Instant) {
        self.open = true;
        self.view = SettingsView::Menu;
        self.morph_changed_at = Some(now);
        self.view_changed_at = None;
        self.view_direction = 1.0;
        self.profile_form = None;
        self.user_form = None;
    }

    pub fn close(&mut self, now: Instant) {
        if !self.open {
            return;
        }
        self.open = false;
        self.morph_changed_at = Some(now);
    }

    pub fn go_back(&mut self, now: Instant) {
        match self.view {
            SettingsView::UserForm => {
                self.user_form = None;
                self.view = SettingsView::Users;
                self.view_changed_at = Some(now);
                self.view_direction = -1.0;
            }
            SettingsView::Profile | SettingsView::Users => {
                self.profile_form = None;
                self.user_form = None;
                self.view = SettingsView::Menu;
                self.view_changed_at = Some(now);
                self.view_direction = -1.0;
            }
            SettingsView::Menu => {
                self.close(now);
            }
        }
    }

    pub(crate) fn open_profile(&mut self, window: &mut Window, cx: &mut Context<RootLayout>) {
        let Some(user) = cx.auth_user() else {
            return;
        };
        let name_val = user.name.unwrap_or_default();
        let lastname_val = user.lastname.unwrap_or_default();
        let username_val = user.username;
        let email_val = user.email;

        let name_input = cx.new(|cx| InputState::new(window, cx).default_value(name_val));
        let lastname_input = cx.new(|cx| InputState::new(window, cx).default_value(lastname_val));
        let username_input = cx.new(|cx| InputState::new(window, cx).default_value(username_val));
        let email_input = cx.new(|cx| InputState::new(window, cx).default_value(email_val));
        let current_password_input = cx.new(|cx| InputState::new(window, cx).masked(true));
        let new_password_input = cx.new(|cx| InputState::new(window, cx).masked(true));
        let subs = subscribe_fields(
            &[
                &name_input,
                &lastname_input,
                &username_input,
                &email_input,
                &current_password_input,
                &new_password_input,
            ],
            window,
            cx,
        );
        name_input.read(cx).focus_handle(cx).focus(window, cx);

        self.profile_form = Some(ProfileFormState {
            name_input,
            lastname_input,
            username_input,
            email_input,
            current_password_input,
            new_password_input,
            saving: false,
            _subscriptions: subs,
        });
        self.open = true;
        self.view = SettingsView::Profile;
        self.view_changed_at = Some(cx.background_executor().now());
        self.view_direction = 1.0;
        cx.notify();
    }

    pub(crate) fn save_profile(&mut self, window: &mut Window, cx: &mut Context<RootLayout>) {
        let Some(form) = self.profile_form.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let username = form.username_input.read(cx).value().trim().to_string();
        let email = form.email_input.read(cx).value().trim().to_string();
        let current_password = opt_trimmed(&form.current_password_input, cx);
        let new_password = opt_trimmed(&form.new_password_input, cx);

        if username.len() < 3 {
            cx.send_notification(
                NotificationType::Error,
                "Usuario inválido",
                "El usuario debe tener al menos 3 caracteres",
            );
            return;
        }
        if !email.contains('@') || !email.contains('.') {
            cx.send_notification(
                NotificationType::Error,
                "Correo inválido",
                "Ingresa un correo electrónico válido",
            );
            return;
        }
        if let Some(ref pw) = new_password {
            if pw.len() < 8 {
                cx.send_notification(
                    NotificationType::Error,
                    "Contraseña muy corta",
                    "La nueva contraseña debe tener al menos 8 caracteres",
                );
                return;
            }
            if current_password.is_none() {
                cx.send_notification(
                    NotificationType::Error,
                    "Contraseña actual requerida",
                    "Ingresa tu contraseña actual para cambiarla",
                );
                return;
            }
        }

        let payload = UpdateProfilePayload {
            email,
            username,
            name: opt_trimmed(&form.name_input, cx),
            lastname: opt_trimmed(&form.lastname_input, cx),
            current_password,
            new_password,
        };

        if let Some(f) = self.profile_form.as_mut() {
            f.saving = true;
        }
        cx.notify();

        let api = cx.api();
        let user_manager = cx.user_manager();
        cx.spawn_in(window, async move |this, cx| {
            let result = update_my_profile(&api, &payload).await;
            let _ = this.update_in(cx, |layout, _window, cx| match result {
                Ok(updated) => {
                    let managed = ManagedUser {
                        id: updated.id.clone(),
                        email: updated.email.clone(),
                        username: updated.username.clone(),
                        name: updated.name.clone(),
                        lastname: updated.lastname.clone(),
                        role: updated.role.clone(),
                        is_active: true,
                    };
                    cx.refresh_user(updated);
                    if user_manager.has_loaded() {
                        user_manager.upsert_user(managed);
                    }
                    layout.dock_settings.profile_form = None;
                    layout.dock_settings.view = SettingsView::Menu;
                    layout.dock_settings.view_changed_at = Some(cx.background_executor().now());
                    layout.dock_settings.view_direction = -1.0;
                    cx.send_notification(
                        NotificationType::Success,
                        "Perfil actualizado",
                        "Tus datos fueron guardados correctamente",
                    );
                    cx.notify();
                }
                Err(err) => {
                    if let Some(f) = layout.dock_settings.profile_form.as_mut() {
                        f.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo actualizar el perfil",
                        err,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn open_users(&mut self, cx: &mut Context<RootLayout>) {
        let is_admin = cx.auth_user().is_some_and(|u| u.role == "admin");
        if !is_admin {
            return;
        }
        self.open = true;
        self.view = SettingsView::Users;
        self.view_changed_at = Some(cx.background_executor().now());
        self.view_direction = 1.0;
        if !cx.user_manager().has_loaded() && !self.users_loading {
            self.fetch_users(cx);
        } else {
            cx.notify();
        }
    }

    pub(crate) fn fetch_users(&mut self, cx: &mut Context<RootLayout>) {
        let is_admin = cx.auth_user().is_some_and(|u| u.role == "admin");
        if !is_admin {
            return;
        }
        self.users_request_seq = self.users_request_seq.wrapping_add(1);
        let seq = self.users_request_seq;
        self.users_loading = true;
        self.users_error = None;
        cx.notify();

        let api = cx.api();
        let manager = cx.user_manager();
        cx.spawn(async move |this, cx| {
            let result = list_users(&api).await;
            let _ = this.update(cx, |layout, cx| {
                if layout.dock_settings.users_request_seq != seq {
                    return;
                }
                layout.dock_settings.users_loading = false;
                match result {
                    Ok(users) => {
                        manager.set_users(users);
                        layout.dock_settings.users_error = None;
                    }
                    Err(err) => {
                        layout.dock_settings.users_error = Some(err.clone());
                        cx.send_notification(
                            NotificationType::Error,
                            "No se pudieron cargar los usuarios",
                            err,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn open_user_form(
        &mut self,
        editing: Option<ManagedUser>,
        window: &mut Window,
        cx: &mut Context<RootLayout>,
    ) {
        let is_admin = cx.auth_user().is_some_and(|u| u.role == "admin");
        if !is_admin {
            return;
        }

        let (editing_id, name_val, lastname_val, username_val, email_val, role, is_active) =
            match editing {
                Some(u) => (
                    Some(u.id),
                    u.name.unwrap_or_default(),
                    u.lastname.unwrap_or_default(),
                    u.username,
                    u.email,
                    if u.role == "admin" { "admin" } else { "staff" },
                    u.is_active,
                ),
                None => (
                    None,
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    "staff",
                    true,
                ),
            };

        let name_input = cx.new(|cx| InputState::new(window, cx).default_value(name_val));
        let lastname_input = cx.new(|cx| InputState::new(window, cx).default_value(lastname_val));
        let username_input = cx.new(|cx| InputState::new(window, cx).default_value(username_val));
        let email_input = cx.new(|cx| InputState::new(window, cx).default_value(email_val));
        let password_input = cx.new(|cx| InputState::new(window, cx).masked(true));
        let subs = subscribe_fields(
            &[
                &name_input,
                &lastname_input,
                &username_input,
                &email_input,
                &password_input,
            ],
            window,
            cx,
        );
        name_input.read(cx).focus_handle(cx).focus(window, cx);

        self.user_form = Some(UserFormState {
            editing_id,
            name_input,
            lastname_input,
            username_input,
            email_input,
            password_input,
            role,
            is_active,
            saving: false,
            _subscriptions: subs,
        });
        self.view = SettingsView::UserForm;
        self.view_changed_at = Some(cx.background_executor().now());
        self.view_direction = 1.0;
        cx.notify();
    }

    pub(crate) fn save_user(&mut self, window: &mut Window, cx: &mut Context<RootLayout>) {
        let Some(form) = self.user_form.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let username = form.username_input.read(cx).value().trim().to_string();
        let email = form.email_input.read(cx).value().trim().to_string();
        let password = opt_trimmed(&form.password_input, cx);

        if username.len() < 3 {
            cx.send_notification(
                NotificationType::Error,
                "Usuario inválido",
                "El usuario debe tener al menos 3 caracteres",
            );
            return;
        }
        if !email.contains('@') || !email.contains('.') {
            cx.send_notification(
                NotificationType::Error,
                "Correo inválido",
                "Ingresa un correo electrónico válido",
            );
            return;
        }

        let editing_id = form.editing_id.clone();
        if editing_id.is_none() {
            match password.as_deref() {
                Some(pw) if pw.len() >= 8 => {}
                _ => {
                    cx.send_notification(
                        NotificationType::Error,
                        "Contraseña inválida",
                        "La contraseña debe tener al menos 8 caracteres",
                    );
                    return;
                }
            }
        } else if let Some(pw) = password.as_deref()
            && pw.len() < 8
        {
            cx.send_notification(
                NotificationType::Error,
                "Contraseña muy corta",
                "Si cambias la contraseña debe tener al menos 8 caracteres",
            );
            return;
        }

        let name = opt_trimmed(&form.name_input, cx);
        let lastname = opt_trimmed(&form.lastname_input, cx);
        let role = form.role.to_string();
        let is_active = form.is_active;

        if let Some(f) = self.user_form.as_mut() {
            f.saving = true;
        }
        cx.notify();

        let api = cx.api();
        let user_manager = cx.user_manager();
        let current_user_id = cx.auth_user().map(|u| u.id);

        cx.spawn_in(window, async move |this, cx| {
            let result = match editing_id {
                Some(id) => {
                    let payload = UpdateUserPayload {
                        email,
                        username,
                        name,
                        lastname,
                        role,
                        is_active,
                        password,
                    };
                    update_user(&api, &id, &payload).await.map(|u| (u, true))
                }
                None => {
                    let payload = CreateUserPayload {
                        email,
                        username,
                        password: password.unwrap_or_default(),
                        name,
                        lastname,
                        role,
                    };
                    create_user(&api, &payload).await.map(|u| (u, false))
                }
            };

            let _ = this.update_in(cx, |layout, _window, cx| match result {
                Ok((saved, was_edit)) => {
                    if current_user_id.as_deref() == Some(saved.id.as_str()) {
                        cx.refresh_user(saved.to_auth_user());
                    }
                    let label = saved.display_name();
                    user_manager.upsert_user(saved);
                    layout.dock_settings.user_form = None;
                    layout.dock_settings.view = SettingsView::Users;
                    layout.dock_settings.view_changed_at = Some(cx.background_executor().now());
                    layout.dock_settings.view_direction = -1.0;
                    cx.send_notification(
                        NotificationType::Success,
                        if was_edit {
                            "Usuario actualizado"
                        } else {
                            "Usuario creado"
                        },
                        label,
                    );
                    cx.notify();
                }
                Err(err) => {
                    if let Some(f) = layout.dock_settings.user_form.as_mut() {
                        f.saving = false;
                    }
                    cx.send_notification(
                        NotificationType::Error,
                        "No se pudo guardar el usuario",
                        err,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
