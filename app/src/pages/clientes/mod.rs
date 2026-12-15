use std::time::{Duration, Instant};

use gpui_kit::base::{Transition, transition};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, BoxShadow, Entity, Focusable as _, InteractiveElement, MouseButton,
    StatefulInteractiveElement as _, Task, black, point, px, svg, white,
};
use gpui_pages::prelude::*;

use crate::api::ApiExt;
use crate::api::customers::{
    Customer, SaveCustomerPayload, create_customer, customer_initials, format_colones,
    list_customers, parse_optional_coords, parse_shipping_amount, set_customer_active,
    update_customer,
};
use crate::components::field::{FIELD_RADIUS, integrated_field};
use crate::components::page::page_container;
use crate::ui::UiExt;

const CARD_STAGGER_MS: f32 = 35.0;
const CARD_FADE_MS: f32 = 260.0;
const MAX_STAGGER_CARDS: usize = 10;
const MODAL_ENTER_MS: f32 = 220.0;

#[derive(Clone, Copy)]
struct FormInitial<'a> {
    name: &'a str,
    phone: &'a str,
    email: &'a str,
    address: &'a str,
    shipping: &'a str,
    notes: &'a str,
    lat: &'a str,
    lng: &'a str,
}

struct CustomerFormState {
    editing_id: Option<String>,
    editing_is_active: bool,
    opened_at: Instant,
    name_input: Entity<InputState>,
    phone_input: Entity<InputState>,
    email_input: Entity<InputState>,
    address_input: Entity<InputState>,
    shipping_input: Entity<InputState>,
    notes_input: Entity<InputState>,
    lat_input: Entity<InputState>,
    lng_input: Entity<InputState>,
    _subscriptions: Vec<gpui::Subscription>,
    saving: bool,
    error: Option<String>,
}

pub struct ClientesPage {
    customers: Vec<Customer>,
    loading: bool,
    error: Option<String>,
    include_inactive: bool,
    request_seq: u64,
    list_anim_at: Option<Instant>,
    search_input: Option<Entity<InputState>>,
    _search_subscriptions: Vec<gpui::Subscription>,
    debounce_task: Option<Task<()>>,
    form_open: Option<CustomerFormState>,
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn card_entrance(idx: usize, elapsed_ms: f32) -> (f32, f32, bool) {
    let delay = idx.min(MAX_STAGGER_CARDS) as f32 * CARD_STAGGER_MS;
    let raw = ((elapsed_ms - delay) / CARD_FADE_MS).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    let done = elapsed_ms >= delay + CARD_FADE_MS;
    (eased, 10.0 * (1.0 - eased), done)
}

fn customer_meta_line(customer: &Customer) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if let Some(phone) = customer.phone.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(phone);
    }
    if let Some(address) = customer.address.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(address);
    }
    if parts.is_empty()
        && let Some(email) = customer.email.as_deref().map(str::trim).filter(|s| !s.is_empty())
    {
        parts.push(email);
    }
    if parts.is_empty() {
        "Sin datos de contacto".to_string()
    } else {
        parts.join("  ·  ")
    }
}

fn opt_trimmed(input: &Entity<InputState>, cx: &App) -> Option<String> {
    let s = input.read(cx).value().trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

impl ClientesPage {
    fn search_query(&self, cx: &App) -> String {
        self.search_input
            .as_ref()
            .map(|input| input.read(cx).value().trim().to_string())
            .unwrap_or_default()
    }

    fn fetch_customers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.request_seq = self.request_seq.wrapping_add(1);
        let seq = self.request_seq;
        self.loading = true;
        self.error = None;
        cx.notify();

        let query = self.search_query(cx);
        let include_inactive = self.include_inactive;
        let api = cx.api();

        cx.spawn_in(window, async move |this, cx| {
            let result = list_customers(&api, &query, include_inactive).await;
            let _ = this.update_in(cx, |page, _window, cx| {
                if page.request_seq != seq {
                    return;
                }
                page.loading = false;
                match result {
                    Ok(list) => {
                        page.customers = list;
                        page.error = None;
                        page.list_anim_at = Some(cx.background_executor().now());
                    }
                    Err(err) => {
                        page.error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn schedule_debounced_fetch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let timer = cx.background_executor().timer(Duration::from_millis(220));
        let task = cx.spawn_in(window, async move |this, cx| {
            timer.await;
            let _ = this.update_in(cx, |page, window, cx| {
                page.fetch_customers(window, cx);
            });
        });
        self.debounce_task = Some(task);
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.debounce_task = None;
        if let Some(search) = self.search_input.clone() {
            search.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }
        self.fetch_customers(window, cx);
    }

    fn open_form(
        &mut self,
        editing_id: Option<String>,
        editing_is_active: bool,
        initial: FormInitial<'_>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name_input = cx.new(|cx| InputState::new(window, cx).default_value(initial.name.to_string()));
        let phone_input =
            cx.new(|cx| InputState::new(window, cx).default_value(initial.phone.to_string()));
        let email_input =
            cx.new(|cx| InputState::new(window, cx).default_value(initial.email.to_string()));
        let address_input =
            cx.new(|cx| InputState::new(window, cx).default_value(initial.address.to_string()));
        let shipping_input =
            cx.new(|cx| InputState::new(window, cx).default_value(initial.shipping.to_string()));
        let notes_input =
            cx.new(|cx| InputState::new(window, cx).default_value(initial.notes.to_string()));
        let lat_input = cx.new(|cx| InputState::new(window, cx).default_value(initial.lat.to_string()));
        let lng_input = cx.new(|cx| InputState::new(window, cx).default_value(initial.lng.to_string()));

        let mut subscriptions = Vec::with_capacity(8);
        for field in [
            &name_input,
            &phone_input,
            &email_input,
            &address_input,
            &shipping_input,
            &notes_input,
            &lat_input,
            &lng_input,
        ] {
            let sub = cx.subscribe_in(
                field,
                window,
                |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Focus | InputEvent::Blur) {
                        cx.notify();
                    }
                },
            );
            subscriptions.push(sub);
        }

        let focus_handle = name_input.read(cx).focus_handle(cx);
        focus_handle.focus(window, cx);

        self.form_open = Some(CustomerFormState {
            editing_id,
            editing_is_active,
            opened_at: cx.background_executor().now(),
            name_input,
            phone_input,
            email_input,
            address_input,
            shipping_input,
            notes_input,
            lat_input,
            lng_input,
            _subscriptions: subscriptions,
            saving: false,
            error: None,
        });
        cx.notify();
    }

    fn open_create_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_form(
            None,
            true,
            FormInitial {
                name: "",
                phone: "",
                email: "",
                address: "",
                shipping: "1500.00",
                notes: "",
                lat: "",
                lng: "",
            },
            window,
            cx,
        );
    }

    fn open_edit_form(&mut self, customer: &Customer, window: &mut Window, cx: &mut Context<Self>) {
        let lat_str = customer
            .latitude
            .map(|v| format!("{v}"))
            .unwrap_or_default();
        let lng_str = customer
            .longitude
            .map(|v| format!("{v}"))
            .unwrap_or_default();

        self.open_form(
            Some(customer.id.clone()),
            customer.is_active,
            FormInitial {
                name: &customer.name,
                phone: customer.phone.as_deref().unwrap_or(""),
                email: customer.email.as_deref().unwrap_or(""),
                address: customer.address.as_deref().unwrap_or(""),
                shipping: &customer.default_shipping,
                notes: customer.notes.as_deref().unwrap_or(""),
                lat: &lat_str,
                lng: &lng_str,
            },
            window,
            cx,
        );
    }

    fn close_form(&mut self, cx: &mut Context<Self>) {
        if self.form_open.as_ref().is_some_and(|f| f.saving) {
            return;
        }
        self.form_open = None;
        cx.notify();
    }

    fn submit_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.form_open.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }

        let name = form.name_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            if let Some(form) = self.form_open.as_mut() {
                form.error = Some("El nombre del cliente es obligatorio".into());
                cx.notify();
            }
            return;
        }

        let shipping = match parse_shipping_amount(form.shipping_input.read(cx).value().as_ref()) {
            Ok(v) => v,
            Err(msg) => {
                if let Some(form) = self.form_open.as_mut() {
                    form.error = Some(msg.into());
                    cx.notify();
                }
                return;
            }
        };

        let (latitude, longitude) = match parse_optional_coords(
            form.lat_input.read(cx).value().as_ref(),
            form.lng_input.read(cx).value().as_ref(),
        ) {
            Ok(coords) => coords,
            Err(msg) => {
                if let Some(form) = self.form_open.as_mut() {
                    form.error = Some(msg.into());
                    cx.notify();
                }
                return;
            }
        };

        let payload = SaveCustomerPayload {
            name,
            phone: opt_trimmed(&form.phone_input, cx),
            email: opt_trimmed(&form.email_input, cx),
            address: opt_trimmed(&form.address_input, cx),
            latitude,
            longitude,
            default_shipping: shipping,
            notes: opt_trimmed(&form.notes_input, cx),
        };
        let editing_id = form.editing_id.clone();

        if let Some(form) = self.form_open.as_mut() {
            form.saving = true;
            form.error = None;
        }
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = match editing_id {
                Some(id) => update_customer(&api, &id, &payload).await,
                None => create_customer(&api, &payload).await,
            };

            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(_) => {
                    page.form_open = None;
                    page.fetch_customers(window, cx);
                }
                Err(err) => {
                    if let Some(form) = page.form_open.as_mut() {
                        form.saving = false;
                        form.error = Some(err);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn toggle_form_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.form_open.as_ref() else {
            return;
        };
        if form.saving {
            return;
        }
        let Some(id) = form.editing_id.clone() else {
            return;
        };
        let next_active = !form.editing_is_active;

        if let Some(form) = self.form_open.as_mut() {
            form.saving = true;
            form.error = None;
        }
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = set_customer_active(&api, &id, next_active).await;
            let _ = this.update_in(cx, |page, window, cx| match result {
                Ok(_) => {
                    page.form_open = None;
                    page.fetch_customers(window, cx);
                }
                Err(err) => {
                    if let Some(form) = page.form_open.as_mut() {
                        form.saving = false;
                        form.error = Some(err);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Page for ClientesPage {
    fn new(_: &mut Context<Self>) -> Self {
        Self {
            customers: Vec::new(),
            loading: true,
            error: None,
            include_inactive: false,
            request_seq: 0,
            list_anim_at: None,
            search_input: None,
            _search_subscriptions: Vec::new(),
            debounce_task: None,
            form_open: None,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Clientes")
    }

    fn on_mount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_input.is_some() {
            return;
        }

        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Buscar por nombre, teléfono o dirección...")
        });
        let sub = cx.subscribe_in(
            &search_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.schedule_debounced_fetch(window, cx);
                }
                InputEvent::PressEnter { .. } => {
                    this.debounce_task = None;
                    this.fetch_customers(window, cx);
                }
                InputEvent::Focus | InputEvent::Blur => {
                    cx.notify();
                }
            },
        );

        self.search_input = Some(search_input);
        self._search_subscriptions.push(sub);
        self.fetch_customers(window, cx);
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reduce_motion = cx.reduce_motion();
        let now = cx.background_executor().now();

        let (
            is_dark,
            title_fg,
            surface,
            muted,
            muted_fg,
            border,
            ring,
            accent,
            primary,
            primary_fg,
            primary_border,
            primary_hover,
            danger,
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
                theme.popover,
                theme.muted,
                theme.muted_foreground,
                theme.border,
                theme.ring,
                theme.accent,
                theme.primary,
                theme.primary_foreground,
                ui.primary_border(mode),
                theme.primary_hover,
                theme.danger,
            )
        };

        let hover_bg = if is_dark {
            white().opacity(0.05)
        } else {
            black().opacity(0.03)
        };
        let card_bg = surface.opacity(if is_dark { 0.42 } else { 0.85 });
        let card_hover_bg = surface.opacity(if is_dark { 0.72 } else { 1.0 });
        let card_border = border.opacity(if is_dark { 0.72 } else { 0.85 });

        let has_query = self
            .search_input
            .as_ref()
            .is_some_and(|s| !s.read(cx).value().trim().is_empty());

        let count_text = if self.loading && self.customers.is_empty() {
            "Cargando clientes...".to_string()
        } else {
            let n = self.customers.len();
            if n == 1 {
                "1 cliente".to_string()
            } else {
                format!("{n} clientes")
            }
        };

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(30.))
                            .line_height(px(36.))
                            .font_bold()
                            .text_color(title_fg)
                            .child("Clientes"),
                    )
                    .child(div().text_xs().text_color(muted_fg).child(count_text)),
            )
            .child(
                div()
                    .id("clientes-new-btn")
                    .h(px(40.))
                    .px(px(14.))
                    .rounded(px(12.))
                    .bg(primary)
                    .when_some(primary_border, |el, color| {
                        el.border_1()
                            .border_color(color.opacity(if is_dark { 0.45 } else { 0.20 }))
                    })
                    .hover(move |s| s.bg(primary_hover))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(7.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_create_form(window, cx);
                    }))
                    .child(
                        svg()
                            .path("icons/plus.svg")
                            .size(px(15.))
                            .text_color(primary_fg),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_medium()
                            .text_color(primary_fg)
                            .child("Nuevo cliente"),
                    ),
            );

        let search_state = self.search_input.clone();
        let search_bar_el: AnyElement = if let Some(state) = search_state {
            let focus_handle = state.read(cx).focus_handle(cx);
            let is_focused = focus_handle.is_focused(window);
            let policy = Transition::new(Duration::from_millis(180));
            let s_border = transition(
                "clientes-search-border",
                if is_focused { ring } else { card_border },
                policy.clone(),
                window,
                &mut *cx,
            );
            let s_bg = transition(
                "clientes-search-bg",
                if is_focused { card_hover_bg } else { card_bg },
                policy.clone(),
                window,
                &mut *cx,
            );
            let s_icon = transition(
                "clientes-search-icon",
                if is_focused { accent } else { muted_fg },
                policy,
                window,
                &mut *cx,
            );

            div()
                .id("clientes-search-box")
                .flex_1()
                .h(px(46.))
                .rounded(px(FIELD_RADIUS))
                .px(px(14.))
                .bg(s_bg)
                .border_1()
                .border_color(s_border)
                .cursor_text()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    focus_handle.focus(window, cx);
                })
                .child(
                    svg()
                        .path("icons/search.svg")
                        .size(px(16.))
                        .text_color(s_icon),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(Input::new(&state).appearance(false).p_0()),
                )
                .when(has_query, |el| {
                    el.child(
                        div()
                            .id("clientes-search-clear")
                            .size(px(26.))
                            .rounded(px(8.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.clear_search(window, cx);
                            }))
                            .child(
                                svg()
                                    .path("icons/close.svg")
                                    .size(px(13.))
                                    .text_color(muted_fg),
                            ),
                    )
                })
                .into_any_element()
        } else {
            div().flex_1().h(px(46.)).into_any_element()
        };

        let filter_bg = if self.include_inactive {
            primary.opacity(if is_dark { 0.30 } else { 0.14 })
        } else {
            card_bg
        };
        let filter_border = if self.include_inactive {
            primary_border
                .unwrap_or(primary)
                .opacity(if is_dark { 0.55 } else { 0.35 })
        } else {
            card_border
        };
        let filter_fg = if self.include_inactive {
            if is_dark { accent } else { primary }
        } else {
            muted_fg
        };

        let controls = div()
            .mt(px(18.))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.))
            .child(search_bar_el)
            .child(
                div()
                    .id("clientes-toggle-inactive")
                    .h(px(46.))
                    .px(px(14.))
                    .rounded(px(FIELD_RADIUS))
                    .bg(filter_bg)
                    .border_1()
                    .border_color(filter_border)
                    .hover(move |s| s.bg(card_hover_bg))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_medium()
                    .text_color(filter_fg)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.include_inactive = !this.include_inactive;
                        this.fetch_customers(window, cx);
                    }))
                    .child("Inactivos"),
            );

        let mut list_anim_running = false;
        let list_body: AnyElement = if self.loading && self.customers.is_empty() {
            let mut skeletons = div().flex().flex_col().gap(px(10.));
            for i in 0..4 {
                let alpha = 0.45 - i as f32 * 0.06;
                skeletons = skeletons.child(
                    div()
                        .w_full()
                        .h(px(74.))
                        .rounded(px(16.))
                        .bg(surface.opacity(alpha))
                        .border_1()
                        .border_color(border.opacity(0.40)),
                );
            }
            skeletons.into_any_element()
        } else if let Some(err_msg) = self.error.clone() {
            div()
                .w_full()
                .rounded(px(16.))
                .p(px(20.))
                .bg(danger.opacity(0.08))
                .border_1()
                .border_color(danger.opacity(0.28))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(danger)
                                .child("No se pudieron cargar los clientes"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(err_msg),
                        ),
                )
                .child(
                    Button::new("clientes-retry")
                        .secondary()
                        .rounded(px(12.))
                        .label("Reintentar")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.fetch_customers(window, cx);
                        })),
                )
                .into_any_element()
        } else if self.customers.is_empty() {
            let (empty_title, empty_sub, empty_btn_label) = if has_query {
                (
                    "Sin coincidencias",
                    "No hay clientes que coincidan con tu búsqueda.",
                    "Limpiar búsqueda",
                )
            } else {
                (
                    "Aún no hay clientes",
                    "Agrega tu primer cliente para empezar a facturar.",
                    "Nuevo cliente",
                )
            };

            div()
                .w_full()
                .rounded(px(18.))
                .py(px(40.))
                .px(px(24.))
                .bg(card_bg)
                .border_1()
                .border_color(card_border)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(48.))
                        .rounded(px(14.))
                        .bg(primary.opacity(if is_dark { 0.25 } else { 0.12 }))
                        .border_1()
                        .border_color(
                            primary_border
                                .unwrap_or(primary)
                                .opacity(if is_dark { 0.35 } else { 0.20 }),
                        )
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path("icons/user.svg")
                                .size(px(22.))
                                .text_color(if is_dark { accent } else { primary }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(title_fg)
                                .child(empty_title),
                        )
                        .child(div().text_xs().text_color(muted_fg).child(empty_sub)),
                )
                .child(
                    Button::new("clientes-empty-action")
                        .primary()
                        .rounded(px(12.))
                        .label(empty_btn_label)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if has_query {
                                this.clear_search(window, cx);
                            } else {
                                this.open_create_form(window, cx);
                            }
                        })),
                )
                .into_any_element()
        } else {
            let elapsed_ms = if reduce_motion {
                10_000.0
            } else {
                self.list_anim_at
                    .map(|start| now.saturating_duration_since(start).as_secs_f32() * 1000.0)
                    .unwrap_or(10_000.0)
            };

            let mut cards_col = div().flex().flex_col().gap(px(10.));
            let items = self.customers.clone();
            for (idx, customer) in items.into_iter().enumerate() {
                let (card_opacity, card_offset_y, done) = card_entrance(idx, elapsed_ms);
                if !done && !reduce_motion {
                    list_anim_running = true;
                }

                let initials = customer_initials(&customer.name);
                let meta_line = customer_meta_line(&customer);
                let shipping_label = format_colones(&customer.default_shipping);
                let has_coords = customer.latitude.is_some() && customer.longitude.is_some();
                let is_inactive = !customer.is_active;
                let customer_for_click = customer.clone();

                cards_col = cards_col.child(
                    div()
                        .id(("cliente-card", idx))
                        .relative()
                        .top(px(card_offset_y))
                        .opacity(if is_inactive {
                            card_opacity * 0.68
                        } else {
                            card_opacity
                        })
                        .w_full()
                        .rounded(px(16.))
                        .px(px(16.))
                        .py(px(14.))
                        .bg(card_bg)
                        .border_1()
                        .border_color(card_border)
                        .hover(move |s| s.bg(card_hover_bg).border_color(ring.opacity(0.65)))
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(14.))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_edit_form(&customer_for_click, window, cx);
                        }))
                        .child(
                            div()
                                .size(px(44.))
                                .flex_shrink_0()
                                .rounded(px(13.))
                                .bg(primary.opacity(if is_dark { 0.28 } else { 0.12 }))
                                .border_1()
                                .border_color(
                                    primary_border
                                        .unwrap_or(primary)
                                        .opacity(if is_dark { 0.36 } else { 0.20 }),
                                )
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .font_semibold()
                                .text_color(if is_dark { accent } else { primary })
                                .child(initials),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .text_color(title_fg)
                                                .truncate()
                                                .child(customer.name.clone()),
                                        )
                                        .when(is_inactive, |el| {
                                            el.child(
                                                div()
                                                    .px(px(7.))
                                                    .py(px(1.5))
                                                    .rounded(px(6.))
                                                    .bg(danger.opacity(0.14))
                                                    .text_xs()
                                                    .text_color(danger)
                                                    .child("Inactivo"),
                                            )
                                        })
                                        .when(has_coords, |el| {
                                            el.child(
                                                div()
                                                    .px(px(6.))
                                                    .py(px(2.))
                                                    .rounded(px(6.))
                                                    .bg(muted)
                                                    .flex()
                                                    .items_center()
                                                    .child(
                                                        svg()
                                                            .path("icons/pin.svg")
                                                            .size(px(11.))
                                                            .text_color(accent),
                                                    ),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted_fg)
                                        .truncate()
                                        .child(meta_line),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded(px(10.))
                                        .bg(muted)
                                        .border_1()
                                        .border_color(border.opacity(0.55))
                                        .text_xs()
                                        .font_medium()
                                        .text_color(title_fg)
                                        .child(shipping_label),
                                )
                                .child(
                                    svg()
                                        .path("icons/chevron-right.svg")
                                        .size(px(15.))
                                        .text_color(muted_fg),
                                ),
                        ),
                );
            }
            cards_col.into_any_element()
        };

        let mut modal_anim_running = false;
        let modal_overlay: Option<AnyElement> = if let Some(form) = self.form_open.as_ref() {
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

            let is_edit = form.editing_id.is_some();
            let is_active = form.editing_is_active;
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
                "cliente-form-name",
                "Nombre completo",
                &name_state,
                false,
                window,
                &mut *cx,
            );
            let phone_field = integrated_field(
                "cliente-form-phone",
                "Teléfono",
                &phone_state,
                false,
                window,
                &mut *cx,
            );
            let email_field = integrated_field(
                "cliente-form-email",
                "Correo electrónico",
                &email_state,
                false,
                window,
                &mut *cx,
            );
            let address_field = integrated_field(
                "cliente-form-address",
                "Dirección",
                &address_state,
                false,
                window,
                &mut *cx,
            );
            let shipping_field = integrated_field(
                "cliente-form-shipping",
                "Envío por defecto (₡)",
                &shipping_state,
                false,
                window,
                &mut *cx,
            );
            let notes_field = integrated_field(
                "cliente-form-notes",
                "Notas",
                &notes_state,
                false,
                window,
                &mut *cx,
            );
            let lat_field = integrated_field(
                "cliente-form-lat",
                "Latitud",
                &lat_state,
                false,
                window,
                &mut *cx,
            );
            let lng_field = integrated_field(
                "cliente-form-lng",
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

            Some(
                div()
                    .id("clientes-modal-backdrop")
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
                            .id("clientes-modal-card")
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
                                            .child(if is_edit {
                                                "Editar cliente"
                                            } else {
                                                "Nuevo cliente"
                                            }),
                                    )
                                    .child(
                                        div()
                                            .id("clientes-modal-close")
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
                                    .id("clientes-modal-scroll")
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
                                    .child(if is_edit {
                                        Button::new("clientes-modal-toggle-active")
                                            .secondary()
                                            .rounded(px(12.))
                                            .label(if is_active {
                                                "Desactivar"
                                            } else {
                                                "Reactivar"
                                            })
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.toggle_form_active(window, cx);
                                            }))
                                            .into_any_element()
                                    } else {
                                        div().into_any_element()
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(
                                                Button::new("clientes-modal-cancel")
                                                    .secondary()
                                                    .rounded(px(12.))
                                                    .label("Cancelar")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.close_form(cx);
                                                    })),
                                            )
                                            .child(
                                                Button::new("clientes-modal-save")
                                                    .primary()
                                                    .rounded(px(12.))
                                                    .label(if saving {
                                                        "Guardando..."
                                                    } else if is_edit {
                                                        "Guardar cambios"
                                                    } else {
                                                        "Crear cliente"
                                                    })
                                                    .loading(saving)
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.submit_form(window, cx);
                                                    })),
                                            ),
                                    ),
                            ),
                    )
                    .into_any_element(),
            )
        } else {
            None
        };

        if (list_anim_running || modal_anim_running) && !reduce_motion {
            window.request_animation_frame();
        }

        let main_content = div()
            .flex()
            .flex_col()
            .child(header)
            .child(controls)
            .child(div().mt(px(18.)).child(list_body));

        div()
            .size_full()
            .relative()
            .child(page_container("clientes-page-scroll", main_content))
            .children(modal_overlay)
    }
}
