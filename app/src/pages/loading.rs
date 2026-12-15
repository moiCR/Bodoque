use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::{Styled, px};
use gpui_pages::prelude::*;

use crate::components::card::card_surface;
use crate::components::page::page_container;

pub struct RootLoadingPage;

impl Page for RootLoadingPage {
    fn new(_: &mut Context<Self>) -> Self {
        Self
    }

    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(Skeleton::new().w(px(220.)).h(px(34.)).rounded(px(10.)))
            .child(Skeleton::new().w_full().h(px(44.)).rounded(px(14.)))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(14.))
                    .children((0..3).map(|_| {
                        card_surface(cx)
                            .flex_1()
                            .min_w(px(260.))
                            .p(px(20.))
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .child(Skeleton::new().w(px(160.)).h(px(18.)).rounded(px(6.)))
                            .child(Skeleton::new().w(px(210.)).h(px(12.)).rounded(px(6.)))
                            .child(
                                Skeleton::new()
                                    .secondary()
                                    .w_full()
                                    .h(px(36.))
                                    .rounded(px(10.)),
                            )
                    })),
            );

        div()
            .size_full()
            .relative()
            .child(page_container("root-loading-scroll", content))
    }
}
