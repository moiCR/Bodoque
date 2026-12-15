use std::time::Duration;

use gpui_kit::base::{Spring, Transition, spring, transition};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AnyElement, ElementId, InteractiveElement, StatefulInteractiveElement as _, black, px, svg,
    white,
};
use gpui_pages::prelude::*;

use crate::components::tooltip::action_tooltip;
use crate::ui::UiExt;

use super::CustomerDetailPage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CustomerTab {
    Inicio,
    Compras,
    Facturas,
}

impl CustomerTab {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Inicio => 0,
            Self::Compras => 1,
            Self::Facturas => 2,
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Inicio => "icons/house.svg",
            Self::Compras => "icons/package.svg",
            Self::Facturas => "icons/file-text.svg",
        }
    }
}

const TAB_SIZE: f32 = 32.0;
const TAB_GAP: f32 = 4.0;
const TAB_STRIDE: f32 = TAB_SIZE + TAB_GAP;

pub(super) fn render_tabs(
    page: &CustomerDetailPage,
    window: &mut Window,
    cx: &mut Context<CustomerDetailPage>,
) -> AnyElement {
    let active_tab = page.active_tab;
    let active_idx = active_tab.index();
    let uninvoiced_count = page.purchase_summary.uninvoiced_count;
    let invoices_count = page.invoices_summary.total_invoices;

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
        ElementId::Name("cliente-detail-tab-pill".into()),
        target_x,
        Spring::new(Duration::from_millis(280))
            .with_damping(0.82)
            .with_epsilon(0.05),
        window,
        &mut *cx,
    )
    .into();

    let tabs: [(CustomerTab, String, bool); 3] = [
        (CustomerTab::Inicio, "Inicio".to_string(), false),
        (
            CustomerTab::Compras,
            if uninvoiced_count > 0 {
                format!("Compras ({uninvoiced_count} sin facturar)")
            } else {
                "Compras".to_string()
            },
            uninvoiced_count > 0,
        ),
        (
            CustomerTab::Facturas,
            if invoices_count > 0 {
                format!("Facturas ({invoices_count})")
            } else {
                "Facturas".to_string()
            },
            false,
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
                .size(px(TAB_SIZE))
                .rounded_full()
                .bg(primary)
                .when_some(primary_border, |el, color| {
                    el.border_1()
                        .border_color(color.opacity(if is_dark { 0.45 } else { 0.20 }))
                }),
        );

    for (tab, tooltip_text, show_dot) in tabs {
        let is_active = tab == active_tab;
        let target_fg = if is_active { primary_fg } else { muted_fg };
        let icon_fg = transition(
            ElementId::NamedInteger("cliente-tab-fg".into(), tab.index() as u64),
            target_fg,
            Transition::new(Duration::from_millis(180)),
            window,
            &mut *cx,
        );

        row = row.child(
            div()
                .id(("cliente-tab", tab.index()))
                .relative()
                .size(px(TAB_SIZE))
                .rounded_full()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .when(!is_active, |el| el.hover(move |s| s.bg(hover_bg)))
                .tooltip(move |_, cx| action_tooltip(tooltip_text.clone(), cx))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_tab(tab, window, cx);
                }))
                .child(svg().path(tab.icon()).size(px(16.)).text_color(icon_fg))
                .when(show_dot && !is_active, |el| {
                    el.child(
                        div()
                            .absolute()
                            .top(px(5.))
                            .right(px(5.))
                            .size(px(6.))
                            .rounded_full()
                            .bg(accent),
                    )
                }),
        );
    }

    div()
        .p(px(4.))
        .rounded_full()
        .bg(container_bg)
        .border_1()
        .border_color(container_border)
        .child(row)
        .into_any_element()
}
