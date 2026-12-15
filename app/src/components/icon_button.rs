use std::rc::Rc;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Background, ClickEvent, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
    svg, transparent_black,
};

use super::card::card_surface_hover;
use super::tooltip::action_tooltip;
use crate::ui::UiExt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconButtonVariant {
    Primary,
    #[default]
    Secondary,
    Danger,
    Ghost,
}

pub type IconClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: SharedString,
    tooltip: Option<SharedString>,
    variant: IconButtonVariant,
    size: Pixels,
    icon_size: Pixels,
    radius: Pixels,
    disabled: bool,
    active: bool,
    on_click: Option<IconClickHandler>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            tooltip: None,
            variant: IconButtonVariant::Secondary,
            size: px(36.),
            icon_size: px(16.),
            radius: px(12.),
            disabled: false,
            active: false,
            on_click: None,
        }
    }

    pub fn primary(mut self) -> Self {
        self.variant = IconButtonVariant::Primary;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.variant = IconButtonVariant::Secondary;
        self
    }

    pub fn danger(mut self) -> Self {
        self.variant = IconButtonVariant::Danger;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.variant = IconButtonVariant::Ghost;
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn icon_size(mut self, icon_size: Pixels) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn rounded(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }

    pub fn pill(mut self) -> Self {
        self.radius = px(999.);
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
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

impl RenderOnce for IconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (
            is_dark,
            title_fg,
            muted,
            muted_fg,
            popover,
            border,
            accent,
            primary,
            primary_fg,
            primary_hover,
            primary_border,
            danger,
            surface_hover,
        ) = {
            let theme = cx.theme();
            let ui = cx.ui();
            let mode = theme.mode;
            let is_dark = mode.is_dark();
            (
                is_dark,
                if is_dark {
                    theme.primary_foreground
                } else {
                    theme.foreground
                },
                theme.muted,
                theme.muted_foreground,
                theme.popover,
                theme.border,
                theme.accent,
                theme.primary,
                theme.primary_foreground,
                theme.primary_hover,
                ui.primary_border(mode),
                theme.danger,
                ui.surface_hover(mode).unwrap_or(theme.muted),
            )
        };

        let active_fg = if is_dark { accent } else { primary };
        let card_hover = card_surface_hover(cx);

        let (bg, border_color, hover_bg, icon_color, hover_border): (
            Background,
            Option<Hsla>,
            Background,
            Hsla,
            Option<Hsla>,
        ) = match self.variant {
            IconButtonVariant::Primary => (
                primary.into(),
                primary_border.map(|c| c.opacity(if is_dark { 0.45 } else { 0.20 })),
                primary_hover.into(),
                primary_fg,
                None,
            ),
            IconButtonVariant::Secondary => (
                popover.opacity(if is_dark { 0.44 } else { 0.88 }).into(),
                Some(border.opacity(if is_dark { 0.72 } else { 0.85 })),
                card_hover,
                if self.active { active_fg } else { title_fg },
                None,
            ),
            IconButtonVariant::Danger => (
                muted.into(),
                Some(border.opacity(if is_dark { 0.55 } else { 0.75 })),
                danger.opacity(0.16).into(),
                danger,
                Some(danger.opacity(0.35)),
            ),
            IconButtonVariant::Ghost => (
                transparent_black().into(),
                None,
                surface_hover.into(),
                if self.active { active_fg } else { muted_fg },
                None,
            ),
        };

        let disabled = self.disabled;
        let on_click = self.on_click;
        let tooltip = self.tooltip;

        div()
            .id(self.id)
            .flex_shrink_0()
            .size(self.size)
            .rounded(self.radius)
            .bg(bg)
            .when_some(border_color, |el, c| el.border_1().border_color(c))
            .flex()
            .items_center()
            .justify_center()
            .when(disabled, |el| el.opacity(0.5))
            .when(!disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| {
                        let s = s.bg(hover_bg);
                        if let Some(hc) = hover_border {
                            s.border_color(hc)
                        } else {
                            s
                        }
                    })
                    .when_some(on_click, |el, handler| {
                        el.on_click(move |event, window, cx| {
                            handler(event, window, cx);
                        })
                    })
            })
            .when_some(tooltip, |el, label| {
                el.tooltip(move |_, cx| action_tooltip(label.clone(), cx))
            })
            .child(
                svg()
                    .path(self.icon)
                    .size(self.icon_size)
                    .text_color(icon_color),
            )
    }
}
