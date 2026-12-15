use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::{Styled, px};
use gpui_pages::prelude::*;

use crate::components::card::card_surface;
use crate::components::page::page_container;

pub struct CustomerLoadingPage;

impl Page for CustomerLoadingPage {
    fn new(_: &mut Context<Self>) -> Self {
        Self
    }

    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(Skeleton::new().w(px(96.)).h(px(34.)).rounded(px(10.)))
            .child(Skeleton::new().w(px(260.)).h(px(36.)).rounded(px(10.)))
            .child(Skeleton::new().w(px(320.)).h(px(40.)).rounded(px(12.)))
            .child(
                card_surface(cx)
                    .w_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(Skeleton::new().w(px(180.)).h(px(16.)).rounded(px(6.)))
                    .child(
                        Skeleton::new()
                            .secondary()
                            .w_full()
                            .h(px(52.))
                            .rounded(px(10.)),
                    ),
            )
            .child(
                card_surface(cx)
                    .w_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(Skeleton::new().w(px(220.)).h(px(16.)).rounded(px(6.)))
                    .child(
                        Skeleton::new()
                            .secondary()
                            .w_full()
                            .h(px(110.))
                            .rounded(px(12.)),
                    ),
            );

        div()
            .size_full()
            .relative()
            .child(page_container("cliente-detail-loading-scroll", content))
    }
}
