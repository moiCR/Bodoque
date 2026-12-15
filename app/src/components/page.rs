use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::{InteractiveElement, px};
use gpui_pages::prelude::*;

pub const PAGE_MAX_WIDTH: f32 = 760.0;
pub const PAGE_BOTTOM_CLEARANCE: f32 = 116.0;

pub fn page_container(
    id: &'static str,
    content: impl IntoElement + 'static,
) -> impl IntoElement {
    div().id(id).size_full().overflow_y_scrollbar().child(
        div()
            .w_full()
            .min_h_full()
            .px(px(28.))
            .pt(px(20.))
            .pb(px(PAGE_BOTTOM_CLEARANCE))
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(PAGE_MAX_WIDTH))
                    .flex()
                    .flex_col()
                    .child(content),
            ),
    )
}
