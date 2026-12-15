use std::time::Duration;

use gpui_kit::component::TitleBar;
use gpui_pages::{ApplicationExt, PageManager, PagesConfig, include_pages};

pub mod api;
pub mod assets;
pub mod auth;
pub mod components;
pub mod ui;

#[rustfmt::skip]
#[path = "pages_modules.rs"]
pub mod pages;

include_pages!();

fn main() {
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

        let initial_path = if cx.is_authenticated() { "/" } else { "/login" };

        match gpui_kit::open_window(TitleBar::window_options(), cx, move |window, cx| {
            PageManager::mount_with_config(PAGE_ROUTES, initial_path, config, window, cx)
                .expect("failed to mount pages")
        }) {
            Ok(_) => cx.activate(true),
            Err(error) => {
                eprintln!("failed to open window: {error}");
                cx.quit();
            }
        }
    });
}
