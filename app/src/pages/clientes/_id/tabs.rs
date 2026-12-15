use std::time::Duration;

use gpui_kit::base::{Spring, Transition, spring, transition};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, ElementId, InteractiveElement, StatefulInteractiveElement as _, black, px, white,
};
use gpui_pages::prelude::*;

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

    fn label(self) -> &'static str {
        match self {
            Self::Inicio => "Inicio",
            Self::Compras => "Compras",
            Self::Facturas => "Facturas",
        }
    }
}

const TAB_WIDTH: f32 = 132.0;
const TAB_GAP: f32 = 4.0;
const TAB_STRIDE: f32 = TAB_WIDTH + TAB_GAP;
const TAB_HEIGHT: f32 = 38.0;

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

    let tabs = [
        (CustomerTab::Inicio, None),
        (
            CustomerTab::Compras,
            (uninvoiced_count > 0).then(|| uninvoiced_count.to_string()),
        ),
        (
            CustomerTab::Facturas,
            (invoices_count > 0).then(|| invoices_count.to_string()),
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
            ElementId::NamedInteger("cliente-tab-fg".into(), tab.index() as u64),
            target_fg,
            Transition::new(Duration::from_millis(180)),
            window,
            &mut *cx,
        );

        row = row.child(
            div()
                .id(("cliente-tab", tab.index()))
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
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_tab(tab, window, cx);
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
