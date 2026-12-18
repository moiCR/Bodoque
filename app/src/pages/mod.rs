use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{Styled, px};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::dashboard::{DashboardData, fetch_dashboard};
use crate::auth::AuthExt;
use crate::components::card::card_surface;
use crate::components::icon_button::IconButton;
use crate::components::page::page_container;
use crate::home::render_dashboard_grid;
use crate::state::{DashboardManagerExt, NotificationExt as _, NotificationType};

pub struct HomePage {
    data: DashboardData,
    has_data: bool,
    loading: bool,
    error: Option<String>,
    request_seq: u64,
}

impl HomePage {
    fn refresh_from_backend(&mut self, cx: &mut Context<Self>) {
        self.request_seq = self.request_seq.wrapping_add(1);
        let seq = self.request_seq;
        self.loading = true;
        self.error = None;
        cx.notify();

        let api = cx.api();
        let manager = cx.dashboard_manager();
        cx.spawn(async move |this, cx| {
            let result = fetch_dashboard(&api).await;
            let _ = this.update(cx, |page, cx| {
                if page.request_seq != seq {
                    return;
                }
                page.loading = false;
                match result {
                    Ok(data) => {
                        manager.set_data(data.clone());
                        page.data = data;
                        page.has_data = true;
                        page.error = None;
                    }
                    Err(err) => {
                        if !page.has_data {
                            page.error = Some(err.clone());
                        }
                        cx.send_notification(
                            NotificationType::Error,
                            "No se pudo actualizar Inicio",
                            err,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Page for HomePage {
    fn new(cx: &mut Context<Self>) -> Self {
        let manager = cx.dashboard_manager();
        let has_data = manager.has_loaded();
        let is_fresh = manager.is_fresh();
        let data = if has_data {
            manager.data()
        } else {
            DashboardData::default()
        };

        Self {
            data,
            has_data,
            loading: !is_fresh,
            error: None,
            request_seq: 0,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Inicio")
    }

    fn on_mount(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if !cx.dashboard_manager().is_fresh() {
            self.refresh_from_backend(cx);
        }
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title_fg, muted_fg, danger, accent) = {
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
                theme.accent,
            )
        };

        let greeting = cx
            .auth_user()
            .map(|u| format!("Hola, {}", u.display_name()))
            .unwrap_or_else(|| "Resumen reciente de tu negocio".to_string());

        let header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_2xl()
                            .font_bold()
                            .text_color(title_fg)
                            .child("Inicio"),
                    )
                    .child(div().text_sm().text_color(muted_fg).child(greeting)),
            )
            .child(
                IconButton::new("home-refresh-btn", "icons/rotate-ccw.svg")
                    .pill()
                    .size(px(38.))
                    .icon_size(px(16.))
                    .tooltip("Actualizar")
                    .disabled(self.loading)
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.refresh_from_backend(cx);
                    })),
            );

        let viewport_width = f32::from(window.viewport_size().width);
        let content = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(header)
            .when_some(
                self.error.clone().filter(|_| !self.has_data),
                |el, err_msg| {
                    el.child(
                        card_surface(cx)
                            .w_full()
                            .p(px(18.))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(danger)
                                            .child("No se pudo cargar el inicio"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .child(err_msg),
                                    ),
                            )
                            .child(
                                div()
                                    .id("home-retry-btn")
                                    .flex_shrink_0()
                                    .px(px(14.))
                                    .py(px(8.))
                                    .rounded(px(999.))
                                    .bg(accent.opacity(0.16))
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(accent)
                                    .cursor_pointer()
                                    .hover(|s| s.bg(accent.opacity(0.24)))
                                    .on_click(cx.listener(|page, _, _, cx| {
                                        page.refresh_from_backend(cx);
                                    }))
                                    .child("Reintentar"),
                            ),
                    )
                },
            )
            .child(render_dashboard_grid(
                &self.data,
                self.loading,
                self.has_data,
                viewport_width,
                cx,
            ));

        page_container("home-page", content)
    }
}
