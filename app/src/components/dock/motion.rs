use gpui_kit::{SpringConfig, SpringState};

pub const DOCK_HEIGHT: f32 = 56.0;
pub const DOCK_BALL_SIZE: f32 = 56.0;
pub const DOCK_PADDING: f32 = 6.0;
pub const DOCK_BALL_RADIUS: f32 = 28.0;
pub const DOCK_EXPANDED_RADIUS: f32 = 20.0;
pub const ITEM_SIZE: f32 = 44.0;
pub const ITEM_RADIUS: f32 = 14.0;
pub const ITEM_GAP: f32 = 4.0;
pub const ITEM_STRIDE: f32 = ITEM_SIZE + ITEM_GAP;
pub const ICON_SIZE: f32 = 19.0;
pub const DIVIDER_BLOCK_WIDTH: f32 = 15.0;

pub const NAV_COUNT: usize = 4;
pub const UTILITY_COUNT: usize = 1;
pub const ENTRANCE_SLOT_COUNT: usize = NAV_COUNT + 1 + UTILITY_COUNT;
pub const NAV_CONTAINER_WIDTH: f32 =
    NAV_COUNT as f32 * ITEM_SIZE + (NAV_COUNT - 1) as f32 * ITEM_GAP;
pub const UTILITY_CONTAINER_WIDTH: f32 =
    UTILITY_COUNT as f32 * ITEM_SIZE + (UTILITY_COUNT - 1) as f32 * ITEM_GAP;
pub const DOCK_EXPANDED_WIDTH: f32 =
    DOCK_PADDING * 2.0 + NAV_CONTAINER_WIDTH + DIVIDER_BLOCK_WIDTH + UTILITY_CONTAINER_WIDTH;

pub const TOTAL_ENTER_MS: f32 = 820.0;
const BALL_POP_MS: f32 = 180.0;
const BALL_RISE_MS: f32 = 220.0;
const EXPAND_START_MS: f32 = 140.0;
const STAGGER_START_MS: f32 = 220.0;
const STAGGER_STEP_MS: f32 = 52.0;
const ITEM_FADE_MS: f32 = 240.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockItemAnim {
    pub opacity: f32,
    pub offset_y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DockEntranceFrame {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub dock_offset_y: f32,
    pub dock_opacity: f32,
    pub dot_opacity: f32,
    pub indicator_opacity: f32,
    pub items: Vec<DockItemAnim>,
    pub finished: bool,
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.25;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

pub fn sample_entrance(elapsed_ms: f32, item_count: usize) -> DockEntranceFrame {
    let elapsed_ms = elapsed_ms.max(0.0);
    let finished = elapsed_ms >= TOTAL_ENTER_MS;

    let pop_t = (elapsed_ms / BALL_POP_MS).clamp(0.0, 1.0);
    let pop_eased = ease_out_back(pop_t);
    let height = if finished {
        DOCK_HEIGHT
    } else {
        (24.0 + (DOCK_BALL_SIZE - 24.0) * pop_eased).max(20.0)
    };

    let rise_eased = ease_out_cubic((elapsed_ms / BALL_RISE_MS).clamp(0.0, 1.0));
    let dock_offset_y = if finished {
        0.0
    } else {
        14.0 * (1.0 - rise_eased)
    };

    let dock_opacity = ease_out_cubic((elapsed_ms / 140.0).clamp(0.0, 1.0));

    let dot_opacity = if elapsed_ms < 120.0 {
        ease_out_cubic((elapsed_ms / 120.0).clamp(0.0, 1.0))
    } else if elapsed_ms < 140.0 {
        1.0
    } else if elapsed_ms < 250.0 {
        1.0 - ease_out_cubic(((elapsed_ms - 140.0) / 110.0).clamp(0.0, 1.0))
    } else {
        0.0
    };

    let (width, radius) = if finished {
        (DOCK_EXPANDED_WIDTH, DOCK_EXPANDED_RADIUS)
    } else if elapsed_ms < EXPAND_START_MS {
        (height, height * 0.5)
    } else {
        let spring_dt = (elapsed_ms - EXPAND_START_MS) / 1000.0;
        let expand_progress = SpringConfig::new(280.0, 26.0, 1.0)
            .step(
                SpringState {
                    position: 0.0,
                    velocity: 0.0,
                },
                1.0,
                spring_dt,
            )
            .position;
        let width =
            (DOCK_BALL_SIZE + (DOCK_EXPANDED_WIDTH - DOCK_BALL_SIZE) * expand_progress).max(height);
        let morph = expand_progress.clamp(0.0, 1.0);
        let start_radius = height * 0.5;
        let radius = start_radius + (DOCK_EXPANDED_RADIUS - start_radius) * morph;
        (width, radius)
    };

    let mut items = Vec::with_capacity(item_count);
    for i in 0..item_count {
        let start = STAGGER_START_MS + i as f32 * STAGGER_STEP_MS;
        let t = if finished {
            1.0
        } else {
            ((elapsed_ms - start) / ITEM_FADE_MS).clamp(0.0, 1.0)
        };
        let eased = ease_out_cubic(t);
        items.push(DockItemAnim {
            opacity: eased,
            offset_y: 5.0 * (1.0 - eased),
        });
    }

    let indicator_opacity = if finished {
        1.0
    } else {
        ease_out_cubic(((elapsed_ms - STAGGER_START_MS) / 260.0).clamp(0.0, 1.0))
    };

    DockEntranceFrame {
        width,
        height,
        radius,
        dock_offset_y,
        dock_opacity,
        dot_opacity,
        indicator_opacity,
        items,
        finished,
    }
}

pub fn indicator_rect(current_x: f32, target_x: f32) -> (f32, f32, f32, f32) {
    let delta = (target_x - current_x).abs();
    let stretch = (delta * 0.12).min(6.0);
    let squeeze = (stretch * 0.25).min(1.5);
    let left = current_x - stretch * 0.5;
    let top = squeeze * 0.5;
    let width = ITEM_SIZE + stretch;
    let height = ITEM_SIZE - squeeze;
    (left, top, width, height)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsView {
    #[default]
    Menu,
    Profile,
    Users,
    UserForm,
}

pub const ISLAND_RADIUS: f32 = 28.0;
pub const MORPH_OPEN_MS: f32 = 380.0;
pub const MORPH_CLOSE_MS: f32 = 340.0;
pub const VIEW_TRANSITION_MS: f32 = 240.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IslandMorphFrame {
    pub scrim_alpha: f32,
    pub dock_alpha: f32,
    pub dock_offset_y: f32,
    pub panel_alpha: f32,
    pub panel_offset_y: f32,
    pub finished: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewTransitionFrame {
    pub opacity: f32,
    pub offset_x: f32,
    pub finished: bool,
}

pub fn sample_island_morph(open: bool, elapsed_ms: f32) -> IslandMorphFrame {
    let elapsed = elapsed_ms.max(0.0);
    if open {
        let finished = elapsed >= MORPH_OPEN_MS;
        let scrim_alpha = if finished {
            1.0
        } else {
            ease_out_cubic((elapsed / 240.0).clamp(0.0, 1.0))
        };
        let dock_t = ease_out_cubic((elapsed / 115.0).clamp(0.0, 1.0));
        let dock_alpha = if finished { 0.0 } else { 1.0 - dock_t };
        let dock_offset_y = if finished { 6.0 } else { 6.0 * dock_t };
        let panel_alpha = if finished {
            1.0
        } else if elapsed <= 95.0 {
            0.0
        } else {
            ease_out_cubic(((elapsed - 95.0) / 250.0).clamp(0.0, 1.0))
        };
        let panel_move = if finished {
            1.0
        } else if elapsed <= 95.0 {
            0.0
        } else {
            ease_out_cubic(((elapsed - 95.0) / 270.0).clamp(0.0, 1.0))
        };
        let panel_offset_y = 14.0 * (1.0 - panel_move);
        IslandMorphFrame {
            scrim_alpha,
            dock_alpha,
            dock_offset_y,
            panel_alpha,
            panel_offset_y,
            finished,
        }
    } else {
        let finished = elapsed >= MORPH_CLOSE_MS;
        let scrim_alpha = if finished {
            0.0
        } else {
            1.0 - ease_out_cubic((elapsed / 220.0).clamp(0.0, 1.0))
        };
        let panel_t = ease_out_cubic((elapsed / 130.0).clamp(0.0, 1.0));
        let panel_alpha = if finished { 0.0 } else { 1.0 - panel_t };
        let panel_offset_y = if finished { 10.0 } else { 10.0 * panel_t };
        let dock_t = if finished {
            1.0
        } else if elapsed <= 140.0 {
            0.0
        } else {
            ease_out_cubic(((elapsed - 140.0) / 180.0).clamp(0.0, 1.0))
        };
        let dock_alpha = dock_t;
        let dock_offset_y = 6.0 * (1.0 - dock_t);
        IslandMorphFrame {
            scrim_alpha,
            dock_alpha,
            dock_offset_y,
            panel_alpha,
            panel_offset_y,
            finished,
        }
    }
}

pub fn sample_view_transition(elapsed_ms: f32, direction: f32) -> ViewTransitionFrame {
    let elapsed = elapsed_ms.max(0.0);
    let finished = elapsed >= VIEW_TRANSITION_MS;
    if finished {
        return ViewTransitionFrame {
            opacity: 1.0,
            offset_x: 0.0,
            finished: true,
        };
    }
    let opacity = ease_out_cubic((elapsed / 220.0).clamp(0.0, 1.0));
    let move_t = ease_out_cubic((elapsed / VIEW_TRANSITION_MS).clamp(0.0, 1.0));
    ViewTransitionFrame {
        opacity,
        offset_x: 16.0 * direction * (1.0 - move_t),
        finished: false,
    }
}

pub fn island_target_size(
    open: bool,
    view: SettingsView,
    is_admin: bool,
    viewport_height: f32,
) -> (f32, f32, f32) {
    if !open {
        return (DOCK_EXPANDED_WIDTH, DOCK_HEIGHT, DOCK_EXPANDED_RADIUS);
    }
    let max_h = (viewport_height - 96.0).max(260.0);
    let (w, h): (f32, f32) = match view {
        SettingsView::Menu => (404.0, if is_admin { 422.0 } else { 366.0 }),
        SettingsView::Profile => (448.0, 516.0),
        SettingsView::Users => (508.0, 504.0),
        SettingsView::UserForm => (456.0, 532.0),
    };
    (w, h.min(max_h), ISLAND_RADIUS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrance_starts_as_ball_and_settles_to_full_dock() {
        let t0 = sample_entrance(0.0, ENTRANCE_SLOT_COUNT);
        assert!(!t0.finished);
        assert!((t0.width - t0.height).abs() < 1e-4);
        assert!((t0.radius - t0.height * 0.5).abs() < 1e-4);
        assert!(t0.height < DOCK_HEIGHT);
        assert!(t0.dock_offset_y > 0.0);
        assert_eq!(t0.items.len(), ENTRANCE_SLOT_COUNT);
        assert!(t0.items.iter().all(|item| item.opacity == 0.0));

        let t120 = sample_entrance(120.0, ENTRANCE_SLOT_COUNT);
        assert!(!t120.finished);
        assert!((t120.width - t120.height).abs() < 1e-4);
        assert!((t120.radius - t120.height * 0.5).abs() < 1e-4);
        assert!(t120.dot_opacity > 0.9);

        let t400 = sample_entrance(400.0, ENTRANCE_SLOT_COUNT);
        assert!(!t400.finished);
        assert!(t400.width > DOCK_BALL_SIZE);
        assert!(t400.width <= DOCK_EXPANDED_WIDTH + 12.0);
        assert!(t400.radius < DOCK_BALL_RADIUS);
        assert!(t400.radius >= DOCK_EXPANDED_RADIUS);
        assert!(t400.items[0].opacity > t400.items[ENTRANCE_SLOT_COUNT - 1].opacity);

        let end = sample_entrance(TOTAL_ENTER_MS, ENTRANCE_SLOT_COUNT);
        assert!(end.finished);
        assert_eq!(end.width, DOCK_EXPANDED_WIDTH);
        assert_eq!(end.height, DOCK_HEIGHT);
        assert_eq!(end.radius, DOCK_EXPANDED_RADIUS);
        assert_eq!(end.dock_offset_y, 0.0);
        assert_eq!(end.dock_opacity, 1.0);
        assert_eq!(end.dot_opacity, 0.0);
        assert_eq!(end.indicator_opacity, 1.0);
        assert!(
            end.items
                .iter()
                .all(|item| item.opacity == 1.0 && item.offset_y == 0.0)
        );
    }

    #[test]
    fn indicator_rect_stretches_in_motion_and_is_exact_at_rest() {
        let rest = indicator_rect(48.0, 48.0);
        assert_eq!(rest, (48.0, 0.0, ITEM_SIZE, ITEM_SIZE));

        let (left, top, width, height) = indicator_rect(10.0, 96.0);
        assert!(width > ITEM_SIZE);
        assert!(height < ITEM_SIZE);
        assert!(left < 10.0);
        assert!(top > 0.0);
    }

    #[test]
    fn island_target_size_expands_and_clamps_height() {
        let closed = island_target_size(false, SettingsView::Profile, true, 720.0);
        assert_eq!(
            closed,
            (DOCK_EXPANDED_WIDTH, DOCK_HEIGHT, DOCK_EXPANDED_RADIUS)
        );

        let staff_menu = island_target_size(true, SettingsView::Menu, false, 720.0);
        let admin_menu = island_target_size(true, SettingsView::Menu, true, 720.0);
        assert!(admin_menu.1 > staff_menu.1);
        assert_eq!(admin_menu.1, 422.0);
        assert_eq!(admin_menu.2, ISLAND_RADIUS);

        let clamped = island_target_size(true, SettingsView::UserForm, true, 420.0);
        assert_eq!(clamped.1, 324.0);
    }

    #[test]
    fn island_morph_choreographs_fade_and_delay_both_ways() {
        let open_early = sample_island_morph(true, 50.0);
        assert!(!open_early.finished);
        assert_eq!(open_early.panel_alpha, 0.0);
        assert!(open_early.dock_alpha < 1.0);

        let open_mid = sample_island_morph(true, 200.0);
        assert!(!open_mid.finished);
        assert!(open_mid.panel_alpha > 0.0 && open_mid.panel_alpha < 1.0);
        assert!(open_mid.panel_offset_y > 0.0);

        let open_end = sample_island_morph(true, MORPH_OPEN_MS);
        assert!(open_end.finished);
        assert_eq!(open_end.panel_alpha, 1.0);
        assert_eq!(open_end.dock_alpha, 0.0);
        assert_eq!(open_end.scrim_alpha, 1.0);

        let close_early = sample_island_morph(false, 60.0);
        assert!(!close_early.finished);
        assert_eq!(close_early.dock_alpha, 0.0);
        assert!(close_early.panel_alpha < 1.0);

        let close_end = sample_island_morph(false, MORPH_CLOSE_MS);
        assert!(close_end.finished);
        assert_eq!(close_end.panel_alpha, 0.0);
        assert_eq!(close_end.dock_alpha, 1.0);
        assert_eq!(close_end.scrim_alpha, 0.0);

        let view_start = sample_view_transition(0.0, 1.0);
        assert!(!view_start.finished);
        assert_eq!(view_start.opacity, 0.0);
        assert!(view_start.offset_x > 0.0);

        let view_end = sample_view_transition(VIEW_TRANSITION_MS, -1.0);
        assert!(view_end.finished);
        assert_eq!(view_end.opacity, 1.0);
        assert_eq!(view_end.offset_x, 0.0);
    }
}
