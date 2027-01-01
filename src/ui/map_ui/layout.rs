//! Zone-based geometry definitions for the full-screen world chart interface.

use crate::settings::Preferences;

const GEAR_SIDE: f32 = 28.0;
const TOOL_SIDE: f32 = 20.0;
const TOOL_STRIDE: f32 = 21.0;
const EDGE_INSET: f32 = 4.0;
const COMPASS_SIDE: f32 = 34.0;

/// Returns `(min_bpp, max_bpp)` zoom bounds from the current preferences.
pub(super) fn zoom_bounds(prefs: &Preferences) -> (f64, f64) {
    let min_bpp = if prefs.free_zoom_in {
        1.0 / 1_000_000.0
    } else {
        1.0 / 50.0
    };
    let max_bpp = if prefs.free_zoom_out {
        512.0
    } else {
        16.0
    };
    (min_bpp, max_bpp)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ChartActionBtn {
    Pins,
    TogglePins,
    Players,
    Radar,
    Chunks,
    Slime,
    Light,
    Underground,
    Dimension,
    Prefs,
    Help,
    Charts,
    SavePng,
    Closer,
    Wider,
}

pub(super) struct ActionSlot {
    pub btn: ChartActionBtn,
    pub rect: [f32; 4],
    pub icon: [f32; 4],
    pub key: &'static str,
    pub fallback: &'static str,
}

pub(super) fn action_slot_count(show_zoom: bool) -> usize {
    if show_zoom { 15 } else { 13 }
}

pub(super) fn action_slot_at(index: usize, sw: f32, sh: f32, show_zoom: bool) -> ActionSlot {
    let make = |btn, rect, icon, key, fallback| ActionSlot {
        btn,
        rect,
        icon,
        key,
        fallback,
    };
    let left_x = EDGE_INSET;
    let right_x = sw - EDGE_INSET - TOOL_SIDE;
    let bottom_y = |row: f32| sh - EDGE_INSET - TOOL_SIDE - row * TOOL_STRIDE;

    match index {
        0 => make(
            ChartActionBtn::Prefs,
            [EDGE_INSET, EDGE_INSET, GEAR_SIDE, GEAR_SIDE],
            crate::embedded_sheets::ICON_SETTINGS,
            "wayfinder.ui.settings",
            "Preferences",
        ),
        1 => make(
            ChartActionBtn::Charts,
            [left_x, bottom_y(0.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_MAPS,
            "wayfinder.ui.maps",
            "Charts",
        ),
        2 => make(
            ChartActionBtn::Underground,
            [left_x, bottom_y(1.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_CAVE,
            "wayfinder.ui.cave",
            "Underground",
        ),
        3 => make(
            ChartActionBtn::Dimension,
            [left_x, bottom_y(2.0), TOOL_SIDE, TOOL_SIDE],
            [0.0, 0.0, 0.0, 0.0],
            "wayfinder.ui.dimension",
            "Cycle dimension",
        ),
        4 => make(
            ChartActionBtn::Pins,
            [right_x, bottom_y(0.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_WAYPOINTS,
            "wayfinder.ui.waypoints",
            "Pins",
        ),
        5 => make(
            ChartActionBtn::TogglePins,
            [right_x, bottom_y(1.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_EYE_ON,
            "wayfinder.ui.render_waypoints",
            "Show pins",
        ),
        6 => make(
            ChartActionBtn::Players,
            [right_x, bottom_y(2.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_PLAYERS,
            "wayfinder.ui.players",
            "Players",
        ),
        7 => make(
            ChartActionBtn::Radar,
            [right_x, bottom_y(3.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_RADAR_ON,
            "wayfinder.ui.radar",
            "Entity radar",
        ),
        8 => make(
            ChartActionBtn::Chunks,
            [right_x, bottom_y(4.0), TOOL_SIDE, TOOL_SIDE],
            [0.0, 0.0, 0.0, 0.0],
            "wayfinder.ui.grid",
            "Chunk borders",
        ),
        9 => make(
            ChartActionBtn::Slime,
            [right_x, bottom_y(5.0), TOOL_SIDE, TOOL_SIDE],
            [0.0, 0.0, 0.0, 0.0],
            "wayfinder.ui.slime",
            "Slime overlay",
        ),
        10 => make(
            ChartActionBtn::Light,
            [right_x, bottom_y(6.0), TOOL_SIDE, TOOL_SIDE],
            [0.0, 0.0, 0.0, 0.0],
            "wayfinder.ui.light_overlay",
            "Light tint",
        ),
        11 => make(
            ChartActionBtn::SavePng,
            [right_x, bottom_y(7.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_EXPORT,
            "wayfinder.ui.export",
            "Save PNG",
        ),
        12 => make(
            ChartActionBtn::Help,
            [right_x, bottom_y(8.0), TOOL_SIDE, TOOL_SIDE],
            crate::embedded_sheets::ICON_CONTROLS,
            "wayfinder.ui.controls",
            "Shortcuts",
        ),
        13 if show_zoom => make(
            ChartActionBtn::Wider,
            if sh <= 265.0 {
                [right_x - TOOL_STRIDE, bottom_y(0.0), TOOL_SIDE, TOOL_SIDE]
            } else {
                [right_x, bottom_y(9.0), TOOL_SIDE, TOOL_SIDE]
            },
            crate::embedded_sheets::ICON_ZOOM_OUT,
            "wayfinder.ui.zoom_out",
            "Zoom out",
        ),
        14 if show_zoom => make(
            ChartActionBtn::Closer,
            if sh <= 265.0 {
                [right_x - TOOL_STRIDE * 2.0, bottom_y(0.0), TOOL_SIDE, TOOL_SIDE]
            } else {
                [right_x, bottom_y(10.0), TOOL_SIDE, TOOL_SIDE]
            },
            crate::embedded_sheets::ICON_ZOOM_IN,
            "wayfinder.ui.zoom_in",
            "Zoom in",
        ),
        _ => make(
            ChartActionBtn::Prefs,
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            "wayfinder.ui.settings",
            "Preferences",
        ),
    }
}

pub(super) fn compass_box(sw: f32) -> [f32; 4] {
    [sw - COMPASS_SIDE - 6.0, 6.0, COMPASS_SIDE, COMPASS_SIDE]
}

pub(super) fn drawer_tabs(sh: f32) -> ([f32; 4], [f32; 4]) {
    let _ = sh;
    let x0 = EDGE_INSET + GEAR_SIDE + 4.0;
    ([x0, 5.0, 26.0, 18.0], [x0 + 28.0, 5.0, 26.0, 18.0])
}

pub(super) fn drawer_rect(sh: f32, cave_open: bool) -> [f32; 4] {
    let max_h = if cave_open {
        (sh - 150.0).max(60.0)
    } else {
        (sh - 108.0).clamp(64.0, 264.0)
    };
    [EDGE_INSET, 36.0, 174.0, max_h.min(264.0)]
}

pub(super) fn drawer_filter_rect(panel: [f32; 4]) -> [f32; 4] {
    [panel[0] + 6.0, panel[1] + 23.0, panel[2] - 12.0, 16.0]
}

pub(super) fn drawer_list_rect(panel: [f32; 4]) -> [f32; 4] {
    let top = panel[1] + 43.0;
    [
        panel[0] + 6.0,
        top,
        panel[2] - 12.0,
        (panel[1] + panel[3] - top - 6.0).max(18.0),
    ]
}

pub(super) fn drawer_list_top(panel: [f32; 4]) -> f32 {
    drawer_list_rect(panel)[1] + 1.0
}

pub(super) fn drawer_visible_rows(panel: [f32; 4], row_h: f32) -> usize {
    (((drawer_list_rect(panel)[3] - 2.0) / row_h).floor().max(1.0)) as usize
}

pub(super) fn menu_layout_sized(
    menu: &crate::ui::ContextMenu,
    with_header: bool,
    width: f32,
    sw: f32,
    sh: f32,
) -> ([f32; 4], Option<[f32; 4]>, Vec<[f32; 4]>) {
    let w = width.clamp(130.0, (sw - 12.0).max(130.0));
    let item_h = 16.0;
    let extra = if with_header { 15.0 } else { 0.0 };
    let total_h = extra + menu.items.len() as f32 * item_h + 6.0;
    let x = menu.screen_pos[0].min(sw - w - 4.0).max(4.0);
    let y = menu.screen_pos[1].min(sh - total_h - 4.0).max(4.0);
    let header = with_header.then_some([x, y, w, 13.0]);
    let panel = [
        x,
        y + extra - if with_header { 2.0 } else { 0.0 },
        w,
        menu.items.len() as f32 * item_h + 6.0,
    ];
    let items = (0..menu.items.len())
        .map(|i| {
            [
                x + 3.0,
                panel[1] + 3.0 + i as f32 * item_h,
                w - 6.0,
                item_h - 1.0,
            ]
        })
        .collect();
    (panel, header, items)
}

#[cfg(test)]
pub(super) fn menu_layout(
    menu: &crate::ui::ContextMenu,
    with_header: bool,
    sw: f32,
    sh: f32,
) -> ([f32; 4], Option<[f32; 4]>, Vec<[f32; 4]>) {
    menu_layout_sized(menu, with_header, 134.0, sw, sh)
}

pub(super) struct UndergroundPopupLayout {
    pub panel: [f32; 4],
    pub mode_btn: [f32; 4],
    pub auto_btn: [f32; 4],
    pub down_band_btn: [f32; 4],
    pub down_one_btn: [f32; 4],
    pub up_one_btn: [f32; 4],
    pub up_band_btn: [f32; 4],
}

pub(super) fn underground_popup_layout(sh: f32) -> UndergroundPopupLayout {
    let panel = [28.0, (sh - 110.0).max(4.0), 196.0, 76.0];
    let mode_btn = [panel[0] + 6.0, panel[1] + 6.0, panel[2] - 12.0, 18.0];
    let row_y = panel[1] + 49.0;
    UndergroundPopupLayout {
        panel,
        mode_btn,
        auto_btn: [panel[0] + 6.0, row_y, 44.0, 18.0],
        down_band_btn: [panel[0] + 54.0, row_y, 32.0, 18.0],
        down_one_btn: [panel[0] + 90.0, row_y, 26.0, 18.0],
        up_one_btn: [panel[0] + 120.0, row_y, 26.0, 18.0],
        up_band_btn: [panel[0] + 150.0, row_y, 40.0, 18.0],
    }
}

pub(super) struct ChartsModalLayout {
    pub panel: [f32; 4],
    pub header_h: f32,
    pub dim_btn: [f32; 4],
    pub mode_btn: [f32; 4],
    pub slime_btn: [f32; 4],
    pub tp_btn: [f32; 4],
    pub list_well: [f32; 4],
    pub rows: Vec<[f32; 4]>,
    pub new_btn: [f32; 4],
    pub rename_btn: [f32; 4],
    pub delete_btn: [f32; 4],
    pub export_btn: [f32; 4],
    pub close_btn: [f32; 4],
}

pub(super) fn charts_modal_layout(sw: f32, sh: f32, count: usize) -> ChartsModalLayout {
    let w = 424.0_f32.min(sw - 20.0).max(264.0);
    let header_h = 22.0;
    let row_h = 18.0;
    let max_rows = ((sh - 180.0) / row_h).floor().max(1.0) as usize;
    let rows = count.clamp(1, 8).min(max_rows);
    let well_h = rows as f32 * row_h + 4.0;
    let h = (158.0 + well_h).min((sh - 8.0).max(158.0));
    let x = ((sw - w) * 0.5).floor().max(0.0);
    let y = ((sh - h) * 0.5).floor().max(4.0);
    let panel = [x, y, w, h];
    let inner_x = x + 10.0;
    let inner_w = w - 20.0;
    let dim_btn = [inner_x, y + header_h + 6.0, inner_w, 18.0];
    let mode_btn = [inner_x, y + header_h + 28.0, inner_w, 18.0];
    let slime_btn = [inner_x, y + header_h + 50.0, inner_w, 18.0];
    let tp_btn = [inner_x, y + header_h + 72.0, inner_w, 18.0];
    let list_y = y + header_h + 96.0;
    let list_well = [inner_x, list_y, inner_w, well_h];
    let has_sb = count > rows;
    let row_w = inner_w - 4.0 - if has_sb { 6.0 } else { 0.0 };
    let row_rects = (0..rows)
        .map(|i| {
            [
                inner_x + 2.0,
                list_y + 2.0 + i as f32 * row_h,
                row_w,
                row_h - 1.0,
            ]
        })
        .collect();
    let btn_y = (list_y + well_h + 6.0).min(y + h - 24.0);
    let gap = 4.0;
    let avail = (inner_w - gap * 4.0).max(120.0);
    let weights = [0.85_f32, 1.45, 0.90, 0.95, 0.90];
    let sum: f32 = weights.iter().sum();
    let mut bx = inner_x;
    let mut btns = [[0.0f32; 4]; 5];
    for (i, weight) in weights.iter().enumerate() {
        let bw = (avail * (*weight / sum)).floor();
        let final_w = if i == 4 {
            (inner_x + inner_w - bx).max(bw)
        } else {
            bw
        };
        btns[i] = [bx, btn_y, final_w, 18.0];
        bx += final_w + gap;
    }
    ChartsModalLayout {
        panel,
        header_h,
        dim_btn,
        mode_btn,
        slime_btn,
        tp_btn,
        list_well,
        rows: row_rects,
        new_btn: btns[0],
        rename_btn: btns[1],
        delete_btn: btns[2],
        export_btn: btns[3],
        close_btn: btns[4],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::ContextAction;

    #[test]
    fn context_menu_shifts_for_header_and_clamps_to_screen() {
        let menu = crate::ui::ContextMenu {
            screen_pos: [100.0, 100.0],
            world_block: [10, 20],
            waypoint_target: None,
            items: vec![
                crate::ui::ContextItem {
                    label: "a",
                    action: ContextAction::CreatePin,
                },
                crate::ui::ContextItem {
                    label: "b",
                    action: ContextAction::CopyCoords,
                },
            ],
            delete_armed: false,
        };
        let (_, h_no, items_no) = menu_layout(&menu, false, 640.0, 360.0);
        let (p_yes, h_yes, items_yes) = menu_layout(&menu, true, 640.0, 360.0);
        assert!(h_no.is_none());
        assert!(h_yes.is_some());
        assert!(items_yes[0][1] > items_no[0][1]);
        assert!(items_yes[0][1] >= p_yes[1]);

        let clamped = crate::ui::ContextMenu {
            screen_pos: [635.0, 358.0],
            ..menu
        };
        let (p_clamped, _, _) = menu_layout(&clamped, true, 640.0, 360.0);
        assert!(p_clamped[0] + p_clamped[2] <= 640.0);
        assert!(p_clamped[1] + p_clamped[3] <= 360.0);
    }

    #[test]
    fn compact_viewport_places_zoom_buttons_horizontally() {
        let out_btn = action_slot_at(13, 640.0, 240.0, true);
        let in_btn = action_slot_at(14, 640.0, 240.0, true);
        assert!((out_btn.rect[1] - in_btn.rect[1]).abs() < 0.01);
        assert!(in_btn.rect[0] < out_btn.rect[0]);
    }
}
