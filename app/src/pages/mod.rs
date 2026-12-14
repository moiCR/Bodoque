use gpui_kit::component::{
    ActiveTheme as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::auth::AuthExt;
use crate::ui::UiExt;

pub struct HomePage {
    test: String,
}

impl Page for HomePage {
    fn new(cx: &mut Context<Self>) -> Self {
        let api = cx.api();
        cx.spawn(async move |this, cx| {
            let text = match api.get("/").await {
                Ok(res) => res.text().unwrap_or_default(),
                Err(err) => format!("Error: {err}"),
            };

            let _ = this.update(cx, |page, cx| {
                page.test = text;
                cx.notify();
            });
        })
        .detach();

        Self {
            test: "Conectando...".into(),
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Bodoque")
    }

    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let user_summary = cx
            .auth_user()
            .map(|u| format!("Sesión: {} ({})", u.display_name(), u.role))
            .unwrap_or_else(|| "Sin sesión".into());
        let muted_fg = cx.theme().muted_foreground;
        let buttons_rounded = cx.ui().buttons_rounded();

        div()
            .size_full()
            .p_6()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().text_lg().font_semibold().child(user_summary))
            .child(
                div()
                    .text_sm()
                    .text_color(muted_fg)
                    .child(format!("Backend: {}", self.test)),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("theme-toggle-btn")
                            .secondary()
                            .rounded(buttons_rounded)
                            .label("Cambiar tema")
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.toggle_theme_mode();
                            })),
                    )
                    .child(
                        Button::new("logout-btn")
                            .secondary()
                            .rounded(buttons_rounded)
                            .label("Cerrar sesión")
                            .on_click(cx.listener(|_, _, window, cx| {
                                cx.logout();
                                if let Some(manager) = router(window, cx) {
                                    manager.update(cx, |m, cx| {
                                        let _ = m.replace("/login", cx);
                                    });
                                }
                            })),
                    ),
            )
    }
}
