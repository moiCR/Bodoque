use std::time::Instant;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{linear_color_stop, linear_gradient, px};
use gpui_pages::prelude::*;

use crate::auth::AuthExt;
use crate::components::dock::{DockSettingsState, render_dock_overlay};
use crate::components::titlebar::AppTitlebar;
use crate::components::toaster::render_toaster;
use crate::state::NotificationExt as _;

pub(crate) struct RootLayout {
    child: AnyView,
    was_authed: bool,
    dock_epoch: u64,
    dock_entered_at: Option<Instant>,
    pub(crate) dock_settings: DockSettingsState,
    _notifications_subscription: Option<gpui::Subscription>,
}

impl PageLayout for RootLayout {
    fn new(child: AnyView, cx: &mut Context<Self>) -> Self {
        let _notifications_subscription = cx
            .notification_center()
            .map(|center| cx.observe(&center, |_, _, cx| cx.notify()));
        Self {
            child,
            was_authed: false,
            dock_epoch: 0,
            dock_entered_at: None,
            dock_settings: DockSettingsState::default(),
            _notifications_subscription,
        }
    }

    fn set_child(&mut self, child: AnyView) {
        self.child = child;
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let authed = cx.is_authenticated();
        if authed && !self.was_authed {
            self.was_authed = true;
            self.dock_epoch = self.dock_epoch.wrapping_add(1);
            self.dock_entered_at = Some(cx.background_executor().now());
            self.dock_settings.reset();
        } else if !authed && self.was_authed {
            self.was_authed = false;
            self.dock_entered_at = None;
            self.dock_settings.reset();
        }

        let (title, current_path) = router(window, cx)
            .map(|manager| {
                let m = manager.read(cx);
                let title = m.current_title(cx).unwrap_or_else(|| "Bodoque".into());
                let path = m.current_path().to_string();
                (title, path)
            })
            .unwrap_or_else(|| ("Bodoque".into(), "/".to_string()));

        let theme = cx.theme();
        let bg = theme.background;
        let fg = theme.foreground;
        let font_family = theme.font_family.clone();

        let title_bar = AppTitlebar::new(title);

        let body = if authed {
            let (scrim, dock) = render_dock_overlay(
                &current_path,
                self.dock_epoch,
                self.dock_entered_at,
                &self.dock_settings,
                window,
                cx,
            );
            div()
                .flex_1()
                .min_h_0()
                .relative()
                .child(div().size_full().overflow_hidden().child(self.child.clone()))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(108.))
                        .bg(linear_gradient(
                            180.0,
                            linear_color_stop(bg.opacity(0.0), 0.0),
                            linear_color_stop(bg.opacity(0.88), 1.0),
                        )),
                )
                .children(scrim)
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(px(22.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(dock),
                )
        } else {
            div().flex_1().min_h_0().child(self.child.clone())
        };

        let toasts = cx
            .notification_center()
            .map(|center| center.read(cx).items().to_vec())
            .unwrap_or_default();
        let toaster = render_toaster(&toasts, cx);

        div()
            .size_full()
            .relative()
            .font_family(font_family)
            .bg(bg)
            .text_color(fg)
            .flex()
            .flex_col()
            .child(title_bar)
            .child(body)
            .children(toaster)
    }
}
