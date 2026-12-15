use std::time::Instant;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, BoxShadow, InteractiveElement, MouseButton, StatefulInteractiveElement as _, black,
    point, px, svg, white,
};
use gpui_pages::prelude::*;

use crate::components::field::{FIELD_RADIUS, integrated_field};

use super::CustomerDetailPage;

const MODAL_ENTER_MS: f32 = 220.0;

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub(super) fn render_edit_modal(
    page: &CustomerDetailPage,
    now: Instant,
    window: &mut Window,
    cx: &mut Context<CustomerDetailPage>,
) -> (Option<AnyElement>, bool) {
    let Some(form) = page.form_open.as_ref() else {
        return (None, false);
    };
    let is_active = page.customer.as_ref().is_none_or(|c| c.is_active);

    let reduce_motion = cx.reduce_motion();
    let mut modal_anim_running = false;
    let progress = if reduce_motion {
        1.0
    } else {
        let raw = (now.saturating_duration_since(form.opened_at).as_secs_f32() * 1000.0
            / MODAL_ENTER_MS)
            .clamp(0.0, 1.0);
        if raw < 1.0 {
            modal_anim_running = true;
        }
        ease_out_cubic(raw)
    };

    let (is_dark, title_fg, surface, muted_fg, border, danger) = {
        let theme = cx.theme();
        let is_dark = theme.mode.is_dark();
        (
            is_dark,
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.popover,
            theme.muted_foreground,
            theme.border,
            theme.danger,
        )
    };
    let hover_bg = if is_dark {
        white().opacity(0.05)
    } else {
        black().opacity(0.03)
    };

    let saving = form.saving;
    let form_error = form.error.clone();

    let name_state = form.name_input.clone();
    let phone_state = form.phone_input.clone();
    let email_state = form.email_input.clone();
    let address_state = form.address_input.clone();
    let shipping_state = form.shipping_input.clone();
    let notes_state = form.notes_input.clone();
    let lat_state = form.lat_input.clone();
    let lng_state = form.lng_input.clone();

    let name_field = integrated_field(
        "cliente-edit-name",
        "Nombre completo",
        &name_state,
        false,
        window,
        &mut *cx,
    );
    let phone_field = integrated_field(
        "cliente-edit-phone",
        "Teléfono",
        &phone_state,
        false,
        window,
        &mut *cx,
    );
    let email_field = integrated_field(
        "cliente-edit-email",
        "Correo electrónico",
        &email_state,
        false,
        window,
        &mut *cx,
    );
    let address_field = integrated_field(
        "cliente-edit-address",
        "Dirección",
        &address_state,
        false,
        window,
        &mut *cx,
    );
    let shipping_field = integrated_field(
        "cliente-edit-shipping",
        "Envío por defecto (₡)",
        &shipping_state,
        false,
        window,
        &mut *cx,
    );
    let notes_field = integrated_field(
        "cliente-edit-notes",
        "Notas",
        &notes_state,
        false,
        window,
        &mut *cx,
    );
    let lat_field = integrated_field(
        "cliente-edit-lat",
        "Latitud",
        &lat_state,
        false,
        window,
        &mut *cx,
    );
    let lng_field = integrated_field(
        "cliente-edit-lng",
        "Longitud",
        &lng_state,
        false,
        window,
        &mut *cx,
    );

    let modal_shadows = vec![
        BoxShadow {
            color: black().opacity(if is_dark { 0.65 } else { 0.18 }),
            offset: point(px(0.), px(20.)),
            blur_radius: px(40.),
            spread_radius: px(-4.),
            inset: false,
        },
        BoxShadow {
            color: white().opacity(if is_dark { 0.08 } else { 0.70 }),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
            inset: true,
        },
    ];

    let overlay = div()
        .id("cliente-edit-modal-backdrop")
        .absolute()
        .inset_0()
        .bg(black().opacity(0.55 * progress))
        .px(px(24.))
        .pt(px(24.))
        .pb(px(92.))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
            this.close_form(cx);
        }))
        .child(
            div()
                .id("cliente-edit-modal-card")
                .block_mouse_except_scroll()
                .relative()
                .top(px(16.0 * (1.0 - progress)))
                .opacity(progress)
                .w(px(500.))
                .max_w_full()
                .max_h_full()
                .rounded(px(20.))
                .bg(surface)
                .border_1()
                .border_color(if is_dark {
                    white().opacity(0.10)
                } else {
                    border.opacity(0.85)
                })
                .shadow(modal_shadows)
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .child(
                    div()
                        .px(px(22.))
                        .pt(px(20.))
                        .pb(px(12.))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_lg()
                                .font_bold()
                                .text_color(title_fg)
                                .child("Editar cliente"),
                        )
                        .child(
                            div()
                                .id("cliente-edit-modal-close")
                                .size(px(30.))
                                .rounded(px(9.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover_bg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_form(cx);
                                }))
                                .child(
                                    svg()
                                        .path("icons/close.svg")
                                        .size(px(14.))
                                        .text_color(muted_fg),
                                ),
                        ),
                )
                .child(
                    div()
                        .id("cliente-edit-modal-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .px(px(22.))
                        .py(px(4.))
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(name_field)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(10.))
                                .child(div().flex_1().min_w_0().child(phone_field))
                                .child(div().flex_1().min_w_0().child(shipping_field)),
                        )
                        .child(email_field)
                        .child(address_field)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(10.))
                                .child(div().flex_1().min_w_0().child(lat_field))
                                .child(div().flex_1().min_w_0().child(lng_field)),
                        )
                        .child(notes_field)
                        .when_some(form_error, |el, msg| {
                            el.child(
                                div()
                                    .rounded(px(FIELD_RADIUS))
                                    .px(px(14.))
                                    .py(px(10.))
                                    .bg(danger.opacity(0.10))
                                    .border_1()
                                    .border_color(danger.opacity(0.28))
                                    .text_xs()
                                    .text_color(danger)
                                    .child(msg),
                            )
                        }),
                )
                .child(
                    div()
                        .px(px(22.))
                        .pt(px(14.))
                        .pb(px(20.))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(
                            Button::new("cliente-edit-toggle-active")
                                .secondary()
                                .rounded(px(12.))
                                .label(if is_active {
                                    "Desactivar"
                                } else {
                                    "Reactivar"
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_active(window, cx);
                                })),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    Button::new("cliente-edit-cancel")
                                        .secondary()
                                        .rounded(px(12.))
                                        .label("Cancelar")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.close_form(cx);
                                        })),
                                )
                                .child(
                                    Button::new("cliente-edit-save")
                                        .primary()
                                        .rounded(px(12.))
                                        .label(if saving {
                                            "Guardando..."
                                        } else {
                                            "Guardar cambios"
                                        })
                                        .loading(saving)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.submit_form(window, cx);
                                        })),
                                ),
                        ),
                ),
        )
        .into_any_element();

    (Some(overlay), modal_anim_running)
}
