use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnimationExt as _, AnyElement, App, ElementId, InteractiveElement, IntoElement as _,
    MouseButton, ParentElement as _, SpringAnimation, SpringConfig,
    StatefulInteractiveElement as _, Styled as _, deferred, div, linear_color_stop,
    linear_gradient, px, svg,
};

use super::card::card_colors;
use super::tooltip::action_tooltip;
use crate::state::{NotificationExt as _, NotificationType, ToastNotification};
use crate::ui::UiExt;

fn notification_visuals(kind: NotificationType, cx: &App) -> (gpui_kit::Hsla, &'static str) {
    let theme = cx.theme();
    match kind {
        NotificationType::Success => (theme.success, "icons/check.svg"),
        NotificationType::Error => (theme.danger, "icons/info.svg"),
        NotificationType::Warning => (theme.warning, "icons/info.svg"),
        NotificationType::Info => (theme.info, "icons/info.svg"),
    }
}

pub fn render_toaster(items: &[ToastNotification], cx: &App) -> Option<AnyElement> {
    if items.is_empty() {
        return None;
    }

    let (raised, surface, _) = card_colors(cx);
    let (title_fg, muted_fg, surface_hover) = {
        let theme = cx.theme();
        let mode = theme.mode;
        let is_dark = mode.is_dark();
        (
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted_foreground,
            cx.ui().surface_hover(mode).unwrap_or(theme.muted),
        )
    };

    let mut stack = div()
        .id("global-toaster")
        .absolute()
        .right(px(22.))
        .bottom(px(22.))
        .w(px(360.))
        .max_w(px(360.))
        .flex()
        .flex_col()
        .gap(px(10.));

    for item in items {
        let toast_id = item.id;
        let (accent_color, icon_path) = notification_visuals(item.kind, cx);
        let spring_id = ElementId::Name(format!("toast-spring-{toast_id}").into());
        let spring = SpringAnimation::new(SpringConfig::new(280.0, 26.0, 1.0))
            .to(!item.closing)
            .from(false);

        let title = item.title.clone();
        let description = item.description.clone();
        let has_description = !description.is_empty();

        let card = div().id(("toast-card", toast_id)).w_full().with_spring(
            spring_id,
            spring,
            move |this, phase| {
                let alpha = phase.interpolate_clamped(0.0, 1.0);
                let offset_x = phase.interpolate_clamped(px(44.0), px(0.0));

                this.relative()
                    .left(offset_x)
                    .opacity(alpha)
                    .occlude()
                    .w_full()
                    .rounded(px(18.))
                    .p(px(14.))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(raised, 0.0),
                        linear_color_stop(surface, 1.0),
                    ))
                    .shadow_xl()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(12.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .flex_shrink_0()
                            .size(px(32.))
                            .rounded(px(10.))
                            .bg(accent_color.opacity(0.14))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(svg().path(icon_path).size(px(16.)).text_color(accent_color)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(title_fg)
                                    .child(title),
                            )
                            .when(has_description, |el| {
                                el.child(div().text_xs().text_color(muted_fg).child(description))
                            }),
                    )
                    .child(
                        div()
                            .id(("toast-close", toast_id))
                            .flex_shrink_0()
                            .size(px(26.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(surface_hover))
                            .tooltip(|_, cx| action_tooltip("Cerrar", cx))
                            .on_click(move |_, _, cx| {
                                cx.dismiss_notification(toast_id);
                                cx.stop_propagation();
                            })
                            .child(
                                svg()
                                    .path("icons/close.svg")
                                    .size(px(12.))
                                    .text_color(muted_fg),
                            ),
                    )
            },
        );

        stack = stack.child(card);
    }

    Some(
        div()
            .absolute()
            .inset_0()
            .size_full()
            .child(deferred(stack).with_priority(2))
            .into_any_element(),
    )
}
