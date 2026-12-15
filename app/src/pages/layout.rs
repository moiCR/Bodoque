use std::time::Instant;

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, TitleBar};
use gpui_kit::px;
use gpui_pages::prelude::*;

use crate::auth::AuthExt;
use crate::components::dock::render_dock;

pub(crate) struct RootLayout {
    child: AnyView,
    was_authed: bool,
    dock_epoch: u64,
    dock_entered_at: Option<Instant>,
}

impl PageLayout for RootLayout {
    fn new(child: AnyView, _: &mut Context<Self>) -> Self {
        Self {
            child,
            was_authed: false,
            dock_epoch: 0,
            dock_entered_at: None,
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
        } else if !authed && self.was_authed {
            self.was_authed = false;
            self.dock_entered_at = None;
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
        let surface = theme.popover;
        let border = theme.border;
        let font_family = theme.font_family.clone();

        let title_el = div()
            .flex()
            .items_center()
            .text_xs()
            .font_medium()
            .text_color(fg)
            .child(title);

        let title_bar = if authed {
            TitleBar::new()
                .bg(surface)
                .border_b_1()
                .border_color(border)
                .child(title_el)
        } else {
            TitleBar::new().bg(bg).border_b_0().child(title_el)
        };

        let body = if authed {
            let dock = render_dock(
                &current_path,
                self.dock_epoch,
                self.dock_entered_at,
                window,
                &mut *cx,
            );
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_row()
                .child(
                    div()
                        .w(px(76.))
                        .h_full()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(dock),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_hidden()
                        .child(self.child.clone()),
                )
        } else {
            div().flex_1().min_h_0().child(self.child.clone())
        };

        div()
            .size_full()
            .font_family(font_family)
            .bg(bg)
            .text_color(fg)
            .flex()
            .flex_col()
            .child(title_bar)
            .child(body)
    }
}
