use std::time::Duration;

use gpui_kit::base::{Spring, Transition, spring, transition};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, ElementId, InteractiveElement, StatefulInteractiveElement as _, black, px, white,
};
use gpui_pages::prelude::*;

use crate::components::icon_button::IconButton;
use crate::state::{InvoiceManagerExt as _, InvoiceStatusFilter};
use crate::ui::UiExt;

use super::FacturasPage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FacturasTab {
    Lotes,
    Facturas,
}

impl FacturasTab {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Lotes => 0,
            Self::Facturas => 1,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Lotes => "Cortes 2×2",
            Self::Facturas => "Todas las facturas",
        }
    }
}

const TAB_WIDTH: f32 = 172.0;
const TAB_GAP: f32 = 4.0;
const TAB_STRIDE: f32 = TAB_WIDTH + TAB_GAP;
const TAB_HEIGHT: f32 = 38.0;

pub(super) fn render_tabs(
    page: &FacturasPage,
    window: &mut Window,
    cx: &mut Context<FacturasPage>,
) -> AnyElement {
    let active_tab = page.active_tab;
    let active_idx = active_tab.index();

    let (is_dark, surface, border, muted_fg, primary, primary_fg, primary_border, accent) = {
        let theme = cx.theme();
        let ui = cx.ui();
        let mode = theme.mode;
        let is_dark = mode.is_dark();
        (
            is_dark,
            theme.popover,
            theme.border,
            theme.muted_foreground,
            theme.primary,
            theme.primary_foreground,
            ui.primary_border(mode),
            theme.accent,
        )
    };

    let container_bg = surface.opacity(if is_dark { 0.48 } else { 0.86 });
    let container_border = border.opacity(if is_dark { 0.72 } else { 0.85 });
    let hover_bg = if is_dark {
        white().opacity(0.06)
    } else {
        black().opacity(0.04)
    };

    let target_x = px(active_idx as f32 * TAB_STRIDE);
    let pill_x: f32 = spring(
        ElementId::Name("facturas-tab-pill".into()),
        target_x,
        Spring::new(Duration::from_millis(280))
            .with_damping(0.82)
            .with_epsilon(0.05),
        window,
        &mut *cx,
    )
    .into();

    let tabs = [
        (FacturasTab::Lotes, Some(page.batches.len().to_string())),
        (
            FacturasTab::Facturas,
            Some(page.invoices.len().to_string()),
        ),
    ];

    let mut row = div()
        .relative()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(TAB_GAP))
        .child(
            div()
                .absolute()
                .left(px(pill_x))
                .top_0()
                .w(px(TAB_WIDTH))
                .h(px(TAB_HEIGHT))
                .rounded(px(11.))
                .bg(primary)
                .when_some(primary_border, |el, color| {
                    el.border_1()
                        .border_color(color.opacity(if is_dark { 0.45 } else { 0.20 }))
                }),
        );

    for (tab, badge) in tabs {
        let is_active = tab == active_tab;
        let target_fg = if is_active { primary_fg } else { muted_fg };
        let label_fg = transition(
            ElementId::NamedInteger("facturas-tab-fg".into(), tab.index() as u64),
            target_fg,
            Transition::new(Duration::from_millis(180)),
            window,
            &mut *cx,
        );

        row = row.child(
            div()
                .id(("facturas-tab", tab.index()))
                .w(px(TAB_WIDTH))
                .h(px(TAB_HEIGHT))
                .rounded(px(11.))
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .when(!is_active, |el| el.hover(move |s| s.bg(hover_bg)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_tab(tab, cx);
                }))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(label_fg)
                        .child(tab.label()),
                )
                .when_some(badge, |el, text| {
                    el.child(
                        div()
                            .px(px(6.))
                            .py(px(1.))
                            .rounded(px(6.))
                            .bg(if is_active {
                                white().opacity(0.20)
                            } else {
                                primary.opacity(if is_dark { 0.28 } else { 0.12 })
                            })
                            .text_xs()
                            .text_color(if is_active {
                                primary_fg
                            } else if is_dark {
                                accent
                            } else {
                                primary
                            })
                            .child(text),
                    )
                }),
        );
    }

    div()
        .flex()
        .child(
            div()
                .p(px(5.))
                .rounded(px(15.))
                .bg(container_bg)
                .border_1()
                .border_color(container_border)
                .child(row),
        )
        .into_any_element()
}

pub(super) fn render_filter_bar(
    page: &FacturasPage,
    cx: &mut Context<FacturasPage>,
) -> Option<AnyElement> {
    if page.active_tab != FacturasTab::Facturas {
        return None;
    }

    let (is_dark, surface, muted_fg, border, primary, primary_border, accent, title_fg) = {
        let theme = cx.theme();
        let ui = cx.ui();
        let mode = theme.mode;
        let is_dark = mode.is_dark();
        (
            is_dark,
            theme.popover,
            theme.muted_foreground,
            theme.border,
            theme.primary,
            ui.primary_border(mode),
            theme.accent,
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
        )
    };

    let card_bg = surface.opacity(if is_dark { 0.42 } else { 0.85 });
    let card_hover_bg = surface.opacity(if is_dark { 0.72 } else { 1.0 });
    let card_border = border.opacity(if is_dark { 0.72 } else { 0.85 });

    let filters = [
        (InvoiceStatusFilter::Todas, "Todas"),
        (InvoiceStatusFilter::Pendientes, "Pendientes"),
        (InvoiceStatusFilter::Abonadas, "Abonadas"),
        (InvoiceStatusFilter::Pagadas, "Pagadas"),
    ];

    let mut row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.));

    for (idx, (filter, label)) in filters.into_iter().enumerate() {
        let is_sel = page.status_filter == filter;
        let bg = if is_sel {
            primary.opacity(if is_dark { 0.30 } else { 0.14 })
        } else {
            card_bg
        };
        let b_color = if is_sel {
            primary_border
                .unwrap_or(primary)
                .opacity(if is_dark { 0.55 } else { 0.35 })
        } else {
            card_border
        };
        let fg = if is_sel {
            if is_dark { accent } else { primary }
        } else {
            muted_fg
        };

        row = row.child(
            div()
                .id(("facturas-status-filter", idx))
                .px(px(12.))
                .py(px(6.))
                .rounded(px(24.))
                .bg(bg)
                .border_1()
                .border_color(b_color)
                .hover(move |s| s.bg(card_hover_bg))
                .cursor_pointer()
                .text_xs()
                .font_medium()
                .text_color(fg)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_status_filter(filter, cx);
                }))
                .child(label),
        );
    }

    if let Some(batch_id) = page.selected_batch_id.as_deref() {
        let batch_name = cx
            .invoice_manager()
            .find_batch(batch_id)
            .map(|b| b.name)
            .unwrap_or_else(|| "Corte seleccionado".to_string());

        row = row.child(
            div()
                .pl(px(12.))
                .pr(px(6.))
                .py(px(4.))
                .rounded(px(24.))
                .bg(accent.opacity(0.14))
                .border_1()
                .border_color(accent.opacity(0.4))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(title_fg)
                        .child(format!("Lote: {batch_name}")),
                )
                .child(
                    IconButton::new("facturas-clear-batch-filter", "icons/close.svg")
                        .ghost()
                        .size(px(22.))
                        .icon_size(px(12.))
                        .pill()
                        .tooltip("Ver todos los lotes")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_batch_filter(cx);
                        })),
                ),
        );
    }

    Some(row.into_any_element())
}
