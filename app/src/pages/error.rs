use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{px, svg};
use gpui_pages::prelude::*;

use crate::components::card::card_surface;
use crate::components::icon_button::IconButton;
use crate::components::page::page_container;

pub struct RootErrorPage {
    error: PageError,
}

impl ErrorPage for RootErrorPage {
    fn new(error: PageError, _: &mut Context<Self>) -> Self {
        Self { error }
    }

    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title_fg, muted_fg, danger) = {
            let theme = cx.theme();
            let is_dark = theme.mode.is_dark();
            (
                if is_dark {
                    theme.primary_foreground
                } else {
                    theme.foreground
                },
                theme.muted_foreground,
                theme.danger,
            )
        };

        let msg = self.error.message.clone();

        let content = div().w_full().pt(px(24.)).child(
            card_surface(cx)
                .w_full()
                .max_w(px(560.))
                .p(px(24.))
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(
                    div()
                        .size(px(44.))
                        .rounded(px(14.))
                        .bg(danger.opacity(0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path("icons/info.svg")
                                .size(px(20.))
                                .text_color(danger),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .text_lg()
                                .font_bold()
                                .text_color(title_fg)
                                .child("No se pudo cargar la página"),
                        )
                        .child(div().text_xs().text_color(muted_fg).child(msg)),
                )
                .child(
                    div()
                        .pt(px(4.))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            IconButton::new("root-error-retry", "icons/rotate-ccw.svg")
                                .primary()
                                .size(px(38.))
                                .icon_size(px(16.))
                                .pill()
                                .tooltip("Reintentar")
                                .on_click(|_, window, cx| {
                                    if let Some(manager) = router(window, cx) {
                                        manager.update(cx, |m, cx| {
                                            m.reload(cx);
                                        });
                                    }
                                }),
                        )
                        .child(
                            IconButton::new("root-error-customers", "icons/arrow-left.svg")
                                .secondary()
                                .size(px(38.))
                                .icon_size(px(16.))
                                .pill()
                                .tooltip("Volver a clientes")
                                .on_click(|_, window, cx| {
                                    if let Some(manager) = router(window, cx) {
                                        manager.update(cx, |m, cx| {
                                            let _ = m.navigate("/clientes", cx);
                                        });
                                    }
                                }),
                        ),
                ),
        );

        div()
            .size_full()
            .relative()
            .child(page_container("root-error-scroll", content))
    }
}
