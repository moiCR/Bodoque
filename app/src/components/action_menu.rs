use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::Popover;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, Animation, AnimationExt as _, App, ClickEvent, ElementId, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, linear_color_stop, linear_gradient, px,
    svg, white,
};

use super::card::card_colors;
use super::icon_button::IconButton;
use crate::ui::UiExt;

pub type ActionMenuClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

pub struct ActionMenuItem {
    label: SharedString,
    icon: SharedString,
    danger: bool,
    disabled: bool,
    on_click: Option<ActionMenuClickHandler>,
}

impl ActionMenuItem {
    pub fn new(label: impl Into<SharedString>, icon: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: icon.into(),
            danger: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

enum ActionMenuEntry {
    Item(ActionMenuItem),
    Separator,
}

#[derive(IntoElement)]
pub struct ActionMenu {
    id: ElementId,
    tooltip: SharedString,
    entries: Vec<ActionMenuEntry>,
    trigger_size: Pixels,
    trigger_icon_size: Pixels,
}

impl ActionMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tooltip: "Acciones".into(),
            entries: Vec::new(),
            trigger_size: px(32.),
            trigger_icon_size: px(16.),
        }
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn item(mut self, item: ActionMenuItem) -> Self {
        self.entries.push(ActionMenuEntry::Item(item));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(ActionMenuEntry::Separator);
        self
    }

    pub fn trigger_size(mut self, size: Pixels) -> Self {
        self.trigger_size = size;
        self
    }

    pub fn trigger_icon_size(mut self, size: Pixels) -> Self {
        self.trigger_icon_size = size;
        self
    }
}

impl RenderOnce for ActionMenu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (raised, surface, border_color) = card_colors(cx);
        let (is_dark, title_fg, muted_fg, danger, surface_hover) = {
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
                theme.danger,
                cx.ui().surface_hover(mode).unwrap_or(theme.muted),
            )
        };

        let id_str = self.id.to_string();
        let trigger_id = ElementId::Name(format!("{id_str}-trigger").into());
        let panel_id = ElementId::Name(format!("{id_str}-panel").into());
        let anim_id = ElementId::Name(format!("{id_str}-anim").into());

        let tooltip = self.tooltip;
        let trigger_size = self.trigger_size;
        let trigger_icon_size = self.trigger_icon_size;
        let entries = self.entries;

        Popover::new(self.id)
            .anchor(Anchor::TopRight)
            .offset(px(6.))
            .overlay_closable(true)
            .trigger_with(move |is_open, _, _| {
                IconButton::new(trigger_id, "icons/ellipsis.svg")
                    .ghost()
                    .size(trigger_size)
                    .icon_size(trigger_icon_size)
                    .pill()
                    .active(is_open)
                    .tooltip(tooltip)
                    .into_any_element()
            })
            .content(move |_state, _window, cx| {
                let popover_entity = cx.entity().clone();
                let mut panel = div()
                    .id(panel_id)
                    .occlude()
                    .min_w(px(216.))
                    .p(px(6.))
                    .rounded(px(16.))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(raised, 0.0),
                        linear_color_stop(surface, 1.0),
                    ))
                    .border_1()
                    .border_color(if is_dark {
                        white().opacity(0.10)
                    } else {
                        border_color
                    })
                    .shadow_xl()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    });

                for (idx, entry) in entries.into_iter().enumerate() {
                    match entry {
                        ActionMenuEntry::Separator => {
                            panel = panel.child(
                                div()
                                    .my(px(4.))
                                    .mx(px(6.))
                                    .h(px(1.))
                                    .bg(border_color.opacity(0.5)),
                            );
                        }
                        ActionMenuEntry::Item(item) => {
                            let item_id = ElementId::Name(format!("{id_str}-item-{idx}").into());
                            let fg = if item.danger { danger } else { title_fg };
                            let icon_fg = if item.danger { danger } else { muted_fg };
                            let row_hover = if item.danger {
                                danger.opacity(0.14)
                            } else {
                                surface_hover
                            };
                            let popover = popover_entity.clone();
                            let on_click = item.on_click;

                            panel = panel.child(
                                div()
                                    .id(item_id)
                                    .h(px(34.))
                                    .px(px(10.))
                                    .rounded(px(10.))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.))
                                    .when(item.disabled, |el| el.opacity(0.45))
                                    .when(!item.disabled, |el| {
                                        el.cursor_pointer()
                                            .hover(move |s| s.bg(row_hover))
                                            .on_click(move |event, window, cx| {
                                                popover.update(cx, |s, cx| s.dismiss(window, cx));
                                                if let Some(handler) = on_click.as_ref() {
                                                    handler(event, window, cx);
                                                }
                                                cx.stop_propagation();
                                            })
                                    })
                                    .child(svg().path(item.icon).size(px(15.)).text_color(icon_fg))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_medium()
                                            .text_color(fg)
                                            .child(item.label),
                                    ),
                            );
                        }
                    }
                }

                panel.with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(140))
                        .with_easing(|t| 1.0 - (1.0 - t).powi(3)),
                    move |el, delta| el.relative().top(px(-6.0 * (1.0 - delta))).opacity(delta),
                )
            })
    }
}
