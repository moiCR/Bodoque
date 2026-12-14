use std::time::Duration;

use gpui_kit::component::TitleBar;
use gpui_pages::{ApplicationExt, PageManager, PagesConfig, include_pages};

pub mod api;

#[rustfmt::skip]
#[path = "pages_modules.rs"]
pub mod pages;

include_pages!();

fn main() {
    let app = gpui_kit::application().with_assets(gpui_kit::assets::Assets);
    let logged = true;
    let config = PagesConfig::new()
        .default_animation(gpui_pages::PageAnimation::SlideUpFade)
        .loading_delay(Duration::from_millis(80))
        .guard(move |ctx, _cx| {
            if ctx.to.starts_with("/admin") && !logged {
                gpui_pages::GuardDecision::redirect("/login")
            } else {
                gpui_pages::GuardDecision::Allow
            }
        });

    app.use_pages().run_with(move |cx| {
        gpui_kit::init(cx);
        api::init(cx);

        match gpui_kit::open_window(TitleBar::window_options(), cx, move |window, cx| {
            PageManager::mount_with_config(PAGE_ROUTES, "/", config, window, cx)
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
