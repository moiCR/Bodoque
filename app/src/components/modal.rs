use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, window_corner_radii};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnimationExt as _, AnyElement, App, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, SharedString, SpringAnimation, SpringConfig,
    StatefulInteractiveElement as _, Styled, Window, black, deferred, div, linear_color_stop,
    linear_gradient, px, svg, white,
};

use super::card::card_colors;
use super::tooltip::action_tooltip;
use crate::ui::UiExt;

pub type ModalCloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

pub const MODAL_EXIT_DURATION: Duration = Duration::from_millis(320);

static NEXT_MODAL_INSTANCE_ID: AtomicU64 = AtomicU64::new(1);

pub fn next_modal_instance_id() -> u64 {
    NEXT_MODAL_INSTANCE_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(IntoElement)]
pub struct Modal {
    id: ElementId,
    open: bool,
    width: Option<Pixels>,
    title: Option<SharedString>,
    icon_path: Option<SharedString>,
    on_close: Option<ModalCloseHandler>,
    footer: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Modal {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            width: None,
            title: None,
            icon_path: None,
            on_close: None,
            footer: None,
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn icon(mut self, icon_path: impl Into<SharedString>) -> Self {
        self.icon_path = Some(icon_path.into());
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl ParentElement for Modal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (raised, surface, border) = card_colors(cx);
        let (is_dark, title_fg, muted_fg, accent, surface_hover) = {
            let theme = cx.theme();
            let mode = theme.mode;
            let is_dark = mode.is_dark();
            (
                is_dark,
                if is_dark {
                    theme.primary_foreground
                } else {
                    theme.foreground
                },
                theme.muted_foreground,
                theme.accent,
                cx.ui().surface_hover(mode).unwrap_or(theme.muted),
            )
        };

        let radii = window_corner_radii(window, cx);
        let panel_w = self.width.unwrap_or_else(|| px(480.0));
        let on_close_backdrop = self.on_close.clone();
        let on_close_btn = self.on_close.clone();
        let has_header = self.title.is_some() || self.icon_path.is_some() || on_close_btn.is_some();
        let has_footer = self.footer.is_some();

        let id_str = self.id.to_string();
        let spring_id = ElementId::Name(format!("{id_str}-spring").into());
        let panel_id = ElementId::Name(format!("{id_str}-panel").into());
        let body_scroll_id = ElementId::Name(format!("{id_str}-scroll").into());
        let backdrop_id = ElementId::Name(format!("{id_str}-backdrop").into());
        let positioner_id = ElementId::Name(format!("{id_str}-positioner").into());
        let close_btn_id = ElementId::Name(format!("{id_str}-close").into());

        let is_open = self.open;
        let header_element = has_header.then(|| {
            let title_str = self.title.clone();
            let icon_str = self.icon_path.clone();

            div()
                .flex_shrink_0()
                .px(px(24.))
                .pt(px(22.))
                .pb(px(16.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .w_full()
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap(px(10.))
                        .children(icon_str.map(|path| {
                            svg()
                                .path(path)
                                .size(px(20.))
                                .flex_shrink_0()
                                .text_color(accent)
                        }))
                        .children(title_str.map(|title| {
                            div()
                                .min_w_0()
                                .truncate()
                                .text_xl()
                                .font_bold()
                                .text_color(title_fg)
                                .child(title)
                        })),
                )
                .children(on_close_btn.map(|handler| {
                    div()
                        .id(close_btn_id)
                        .flex_shrink_0()
                        .size(px(32.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(surface_hover))
                        .tooltip(|_, cx| action_tooltip("Cerrar", cx))
                        .when(is_open, |el| {
                            el.on_click(move |_event, window, cx| {
                                handler(window, cx);
                            })
                        })
                        .child(
                            svg()
                                .path("icons/close.svg")
                                .size(px(15.))
                                .text_color(muted_fg),
                        )
                }))
        });

        let header_divider = has_header.then(|| {
            div()
                .flex_shrink_0()
                .w_full()
                .h(px(1.))
                .bg(border.opacity(0.45))
        });

        let body_element = div()
            .id(body_scroll_id)
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .px(px(24.))
            .py(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .children(self.children);

        let footer_divider = has_footer.then(|| {
            div()
                .flex_shrink_0()
                .w_full()
                .h(px(1.))
                .bg(border.opacity(0.45))
        });

        let footer_element = self
            .footer
            .map(|footer| div().flex_shrink_0().px(px(24.)).py(px(16.)).child(footer));

        let spring = SpringAnimation::new(SpringConfig::new(320.0, 30.0, 1.0))
            .to(is_open)
            .from(false);

        let overlay = div()
            .id(self.id)
            .absolute()
            .inset_0()
            .size_full()
            .with_spring(spring_id, spring, move |this, phase| {
                let alpha = phase.interpolate_clamped(0.0, 1.0);
                if alpha <= 0.005 {
                    return this.invisible();
                }

                let backdrop_alpha = phase.interpolate_clamped(0.0, 0.56);
                let slide_x = phase.interpolate_clamped(panel_w + px(32.0), px(0.0));

                let panel = div()
                    .id(panel_id.clone())
                    .relative()
                    .overflow_hidden()
                    .occlude()
                    .left(slide_x)
                    .w(panel_w)
                    .max_w_full()
                    .h_full()
                    .rounded(px(24.0))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(raised, 0.0),
                        linear_color_stop(surface, 1.0),
                    ))
                    .border_1()
                    .border_color(if is_dark {
                        white().opacity(0.10)
                    } else {
                        border
                    })
                    .shadow_xl()
                    .flex()
                    .flex_col()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .children(header_element)
                    .children(header_divider)
                    .child(body_element)
                    .children(footer_divider)
                    .children(footer_element);

                this.visible()
                    .child(
                        div()
                            .id(backdrop_id)
                            .absolute()
                            .inset_0()
                            .size_full()
                            .rounded_tl(radii.top_left)
                            .rounded_tr(radii.top_right)
                            .rounded_bl(radii.bottom_left)
                            .rounded_br(radii.bottom_right)
                            .bg(black())
                            .opacity(backdrop_alpha),
                    )
                    .child(
                        div()
                            .id(positioner_id)
                            .occlude()
                            .overflow_hidden()
                            .absolute()
                            .inset_0()
                            .size_full()
                            .p(px(14.))
                            .flex()
                            .items_stretch()
                            .justify_end()
                            .when(is_open, |el| {
                                el.when_some(on_close_backdrop.clone(), |el, handler| {
                                    el.on_mouse_down(
                                        MouseButton::Left,
                                        move |_event, window, cx| {
                                            handler(window, cx);
                                        },
                                    )
                                })
                            })
                            .child(panel),
                    )
            });

        div()
            .absolute()
            .inset_0()
            .size_full()
            .child(deferred(overlay).with_priority(1))
    }
}
