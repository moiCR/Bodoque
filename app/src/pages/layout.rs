use gpui_kit::component::{ActiveTheme as _, StyledExt as _, TitleBar};
use gpui_pages::prelude::*;

use crate::auth::AuthExt;

pub(crate) struct RootLayout(AnyView);

impl PageLayout for RootLayout {
    fn new(child: AnyView, _: &mut Context<Self>) -> Self {
        Self(child)
    }

    fn set_child(&mut self, child: AnyView) {
        self.0 = child;
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = router(window, cx)
            .and_then(|manager| manager.read(cx).current_title(cx))
            .unwrap_or_else(|| "Bodoque".into());

        let authed = cx.is_authenticated();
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

        div()
            .size_full()
            .font_family(font_family)
            .bg(bg)
            .text_color(fg)
            .flex()
            .flex_col()
            .child(title_bar)
            .child(div().flex_1().min_h_0().child(self.0.clone()))
    }
}
