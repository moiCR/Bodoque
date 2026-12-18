#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use gpui_kit::component::TitleBar;
use gpui_kit::{WindowBounds, px, size};
use gpui_pages::{ApplicationExt, PageManager, PagesConfig, include_pages};
use serde::Deserialize;

pub mod api;
pub mod assets;
pub mod auth;
pub mod components;
pub mod home;
pub mod state;
pub mod ui;

#[rustfmt::skip]
#[path = "pages_modules.rs"]
pub mod pages;

include_pages!();

#[derive(Deserialize)]
struct MeResponse {
    user: auth::AuthUser,
}

fn main() {
    use crate::api::ApiExt;
    use crate::auth::AuthExt;

    let app = gpui_kit::application().with_assets(assets::Assets);
    let config = PagesConfig::new()
        .default_animation(gpui_pages::PageAnimation::SlideUpFade)
        .loading_delay(Duration::from_millis(80))
        .guard(move |ctx, cx| {
            let authed = cx.is_authenticated();
            if ctx.to == "/login" && authed {
                gpui_pages::GuardDecision::redirect("/")
            } else if ctx.to != "/login" && !authed {
                gpui_pages::GuardDecision::redirect("/login")
            } else {
                gpui_pages::GuardDecision::Allow
            }
        });

    app.use_pages().run_with(move |cx| {
        if let Err(err) = cx.text_system().add_fonts(assets::load_fonts()) {
            eprintln!("failed to load UI fonts: {err}");
        }
        gpui_kit::init(cx);
        ui::init(cx);
        api::init(cx);
        auth::init(cx);
        state::init(cx);

        let read_creds = cx.read_credentials(auth::CREDENTIAL_KEY);
        cx.spawn(async move |cx| {
            let stored = match read_creds.await {
                Ok(Some((_, bytes))) => auth::decode_stored_session(&bytes),
                _ => None,
            };
            let had_stored = stored.is_some();

            let opened_manager = cx.update(|cx| {
                if let Some(session) = stored {
                    cx.restore_session(session.token, session.user);
                }

                let initial_path = if cx.is_authenticated() { "/" } else { "/login" };
                let mut window_options = TitleBar::window_options();
                window_options.window_bounds =
                    Some(WindowBounds::centered(None, size(px(1280.), px(720.)), cx));

                match gpui_kit::open_window(window_options, cx, move |window, cx| {
                    PageManager::mount_with_config(PAGE_ROUTES, initial_path, config, window, cx)
                        .expect("failed to mount pages")
                }) {
                    Ok((_, manager)) => {
                        cx.activate(true);
                        Some(manager)
                    }
                    Err(error) => {
                        eprintln!("failed to open window: {error}");
                        cx.quit();
                        None
                    }
                }
            });

            if had_stored && let Some(manager) = opened_manager {
                let api = cx.update(|cx| cx.api());
                if let Ok(res) = api.get("/auth/me").await {
                    if res.status().as_u16() == 401 {
                        cx.update(|cx| {
                            use crate::state::{
                                CustomerManagerExt as _, DashboardManagerExt as _,
                                InvoiceManagerExt as _, NotificationExt as _, NotificationType,
                                ProductManagerExt as _, UserManagerExt as _,
                            };
                            cx.logout();
                            cx.customer_manager().clear();
                            cx.dashboard_manager().clear();
                            cx.invoice_manager().clear();
                            cx.product_manager().clear();
                            cx.user_manager().clear();
                            cx.send_notification(
                                NotificationType::Warning,
                                "Sesión expirada",
                                "Vuelve a iniciar sesión para continuar",
                            );
                            manager.update(cx, |m, cx| {
                                let _ = m.replace("/login", cx);
                            });
                        });
                    } else if res.is_success()
                        && let Ok(me) = res.json::<MeResponse>()
                    {
                        cx.update(|cx| {
                            cx.refresh_user(me.user);
                        });
                    }
                }
            }
        })
        .detach();
    });
}
