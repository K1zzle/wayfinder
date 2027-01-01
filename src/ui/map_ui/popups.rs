//! Overlay popups for the world chart screen: underground strata, charts modal, shortcuts, context menu.

use mod_api::{ClientHost, DrawContext};

use crate::identity;
use crate::model::selection::{FULL_CAVE_LAYER, PickStrategy, SURFACE_LAYER};
use crate::state::AtlasState;
use crate::ui::{
    ContextAction, draw_button, draw_mc_header, draw_mc_panel, draw_mc_well, draw_scrollbar,
    draw_text_input, key_short_name, text_centered, translate,
};

use super::layout::{charts_modal_layout, menu_layout_sized, underground_popup_layout};

fn underground_mode_label(host: &dyn ClientHost, st: &AtlasState) -> String {
    let mode = if !st.settings.cave_enabled {
        0
    } else {
        st.dim_config.cave_mode_type
    };
    match mode {
        0 => translate(host, "wayfinder.ui.cave_off", "Underground: Off"),
        1 => translate(host, "wayfinder.ui.cave_on", "Underground: Auto"),
        _ => translate(host, "wayfinder.ui.cave_full", "Underground: Full"),
    }
}

pub(super) fn draw_underground_popup(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    st: &AtlasState,
    mouse: [f32; 2],
    sh: f32,
) {
    let l = underground_popup_layout(sh);
    draw_mc_panel(draw, l.panel, None);
    draw_button(
        draw,
        l.mode_btn,
        &underground_mode_label(host, st),
        Some(mouse),
        true,
        st.dim_config.cave_mode_type != 0,
    );
    let ceiling_text = match st.dim_config.cave_mode_start {
        Some(y) => crate::i18n::tr_args(
            host,
            "wayfinder.ui.cave_top_y",
            "Ceiling: {0}",
            &[&y.to_string()],
        ),
        None if st.layer != SURFACE_LAYER && st.layer != FULL_CAVE_LAYER => format!(
            "{}: {} (Y {})",
            translate(host, "wayfinder.ui.ceiling", "Ceiling"),
            translate(host, "wayfinder.choice.dim.auto", "Auto"),
            st.layer
        ),
        None => format!(
            "{}: {}",
            translate(host, "wayfinder.ui.ceiling", "Ceiling"),
            translate(host, "wayfinder.choice.dim.auto", "Auto")
        ),
    };
    text_centered(
        draw,
        &ceiling_text,
        l.panel[0] + l.panel[2] / 2.0,
        l.panel[1] + 32.0,
        0xFFFF_D060,
        true,
    );
    draw_button(
        draw,
        l.auto_btn,
        &translate(host, "wayfinder.choice.dim.auto", "Auto"),
        Some(mouse),
        true,
        st.dim_config.cave_mode_start.is_none(),
    );
    draw_button(draw, l.down_band_btn, "-32", Some(mouse), true, false);
    draw_button(draw, l.down_one_btn, "-1", Some(mouse), true, false);
    draw_button(draw, l.up_one_btn, "+1", Some(mouse), true, false);
    draw_button(draw, l.up_band_btn, "+32", Some(mouse), true, false);
}

fn strategy_label(host: &dyn ClientHost, mode: PickStrategy) -> String {
    match mode {
        PickStrategy::Unified => translate(host, "wayfinder.choice.strategy.unified", "Unified"),
        PickStrategy::Confirmed => {
            translate(host, "wayfinder.choice.strategy.confirmed", "Confirmed")
        }
        PickStrategy::SpawnLinked => translate(
            host,
            "wayfinder.choice.strategy.spawn_linked",
            "Spawn-linked",
        ),
    }
}

pub(super) fn draw_charts_modal(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    st: &AtlasState,
    mouse: [f32; 2],
    sw: f32,
    sh: f32,
) {
    let live_view = st.is_viewing_live_dimension();
    let cfg = if live_view {
        &st.dim_config
    } else {
        &st.viewed_dim_config
    };
    draw.fill([0.0, 0.0, sw, sh], 0x8800_0000);
    let l = charts_modal_layout(sw, sh, cfg.maps.len());
    draw_mc_panel(draw, l.panel, None);
    draw_mc_header(draw, l.panel, l.header_h);
    text_centered(
        draw,
        &translate(host, "wayfinder.ui.select_map", "Dimension charts"),
        l.panel[0] + l.panel[2] / 2.0,
        l.panel[1] + ((l.header_h - 8.0) * 0.5).floor().max(4.0),
        0xFFFF_D060,
        true,
    );
    let dim_label = format!(
        "{}: {}",
        translate(host, "wayfinder.ui.dimension", "Dimension"),
        identity::dimension_label_tr(host, &st.viewed_dimension)
    );
    draw_button(draw, l.dim_btn, &dim_label, Some(mouse), true, false);
    let mode_label = format!(
        "{}: {}",
        translate(host, "wayfinder.ui.selection_mode", "Chart policy"),
        strategy_label(host, cfg.mode)
    );
    draw_button(draw, l.mode_btn, &mode_label, Some(mouse), live_view, false);
    if st.map_view.slime_seed_editing {
        let prefix = format!(
            "{}: ",
            translate(host, "wayfinder.ui.slime_seed", "Slime seed")
        );
        draw_text_input(
            draw,
            l.slime_btn,
            &prefix,
            &st.map_view.slime_seed_text,
            "",
            true,
            st.map_view.select_all,
            st.map_view.cursor,
            st.map_view.cursor_blink_at,
            0.0,
        );
    } else {
        let slime_label = format!(
            "{}: {}",
            translate(host, "wayfinder.ui.slime_seed", "Slime seed"),
            st.config
                .slime_seed
                .map(|v| v.to_string())
                .unwrap_or_else(|| translate(host, "wayfinder.ui.none", "none"))
        );
        draw_button(draw, l.slime_btn, &slime_label, Some(mouse), true, false);
    }
    if st.map_view.tp_cmd_editing {
        let prefix = format!("{}: ", translate(host, "wayfinder.ui.tp_edit", "TP"));
        draw_text_input(
            draw,
            l.tp_btn,
            &prefix,
            &st.map_view.tp_cmd_text,
            "",
            true,
            st.map_view.select_all,
            st.map_view.cursor,
            st.map_view.cursor_blink_at,
            0.0,
        );
    } else {
        let tp_label = format!(
            "{}: {}",
            translate(host, "wayfinder.ui.tp_command", "Teleport template"),
            st.config.tp_pos
        );
        draw_button(draw, l.tp_btn, &tp_label, Some(mouse), true, false);
    }
    draw_mc_well(draw, l.list_well);
    let max_scroll = cfg.maps.len().saturating_sub(l.rows.len());
    let scroll = st.map_view.map_menu_scroll.min(max_scroll);
    for (i, rect) in l.rows.iter().enumerate() {
        let Some(meta) = cfg.maps.get(scroll + i) else {
            continue;
        };
        let selected = meta.id == cfg.map_id();
        if live_view && selected && st.map_view.map_rename_editing {
            draw_text_input(
                draw,
                *rect,
                "",
                &st.map_view.map_rename_text,
                "",
                true,
                st.map_view.select_all,
                st.map_view.cursor,
                st.map_view.cursor_blink_at,
                0.0,
            );
        } else {
            let label = format!(
                "{} ({})",
                crate::ui::display_map_name(host, &meta.id, &meta.name),
                meta.id
            );
            draw_button(draw, *rect, &label, Some(mouse), live_view, selected);
        }
    }
    if cfg.maps.len() > l.rows.len() {
        let track = [
            l.list_well[0] + l.list_well[2] - 6.0,
            l.list_well[1] + 2.0,
            5.0,
            (l.list_well[3] - 4.0).max(8.0),
        ];
        draw_scrollbar(
            draw,
            track,
            scroll as f32,
            l.rows.len() as f32,
            cfg.maps.len() as f32,
        );
    }
    draw_button(
        draw,
        l.new_btn,
        &translate(host, "wayfinder.ui.new", "Create"),
        Some(mouse),
        live_view,
        false,
    );
    draw_button(
        draw,
        l.rename_btn,
        &translate(host, "wayfinder.ui.rename", "Rename"),
        Some(mouse),
        live_view,
        live_view && st.map_view.map_rename_editing,
    );
    let delete_label = if st.map_view.map_delete_armed {
        translate(host, "wayfinder.ui.delete_confirm", "Confirm?")
    } else {
        translate(host, "wayfinder.ui.delete", "Remove")
    };
    draw_button(
        draw,
        l.delete_btn,
        &delete_label,
        Some(mouse),
        live_view && cfg.maps.len() > 1,
        st.map_view.map_delete_armed,
    );
    draw_button(
        draw,
        l.export_btn,
        &translate(host, "wayfinder.ui.export_short", "Export"),
        Some(mouse),
        true,
        false,
    );
    draw_button(
        draw,
        l.close_btn,
        &translate(host, "wayfinder.ui.close", "Close"),
        Some(mouse),
        true,
        false,
    );
}

pub(super) fn draw_shortcuts_panel(host: &dyn ClientHost, draw: &mut dyn DrawContext, sw: f32) {
    let key_pins = key_short_name(host, crate::keys::ACT_PIN_BROWSER, "key.keyboard.u")
        .unwrap_or_else(|| "U".to_owned());
    let key_drop = key_short_name(host, crate::keys::ACT_DROP_PIN, "key.keyboard.b")
        .unwrap_or_else(|| "B".to_owned());
    let key_prefs = key_short_name(host, crate::keys::ACT_OPEN_PREFS, "key.keyboard.y")
        .unwrap_or_else(|| "Y".to_owned());
    let key_chart = key_short_name(host, crate::keys::ACT_OPEN_CHART, "key.keyboard.m")
        .unwrap_or_else(|| "M".to_owned());
    let lines = [
        translate(host, "wayfinder.controls.drag", "Left-drag: pan chart"),
        translate(host, "wayfinder.controls.wheel", "Scroll: zoom smoothly"),
        translate(
            host,
            "wayfinder.controls.snap_zoom",
            "Ctrl+Scroll: stepped zoom",
        ),
        translate(host, "wayfinder.controls.rotate", "Q / E: turn view"),
        translate(host, "wayfinder.controls.reset_rot", "R: face north"),
        translate(host, "wayfinder.controls.move", "WASD / arrows: pan"),
        translate(host, "wayfinder.controls.center", "C: focus on player"),
        crate::i18n::tr_args(
            host,
            "wayfinder.controls.waypoints_key",
            "{0}: open pin list",
            &[&key_pins],
        ),
        crate::i18n::tr_args(
            host,
            "wayfinder.controls.new_waypoint_key",
            "{0}: drop new pin",
            &[&key_drop],
        ),
        crate::i18n::tr_args(
            host,
            "wayfinder.controls.settings_key",
            "{0}: open preferences",
            &[&key_prefs],
        ),
        translate(
            host,
            "wayfinder.controls.controls_toggle",
            "H: toggle shortcut card",
        ),
        translate(
            host,
            "wayfinder.controls.right_click",
            "Right-click: actions menu",
        ),
        crate::i18n::tr_args(
            host,
            "wayfinder.controls.close_key",
            "Esc / {0}: close chart",
            &[&key_chart],
        ),
    ];
    let max_line_w = lines
        .iter()
        .map(|l| draw.text_width(l))
        .fold(160.0_f32, f32::max);
    let w = (max_line_w + 16.0).min((sw - 28.0).max(160.0));
    let h = lines.len() as f32 * 11.0 + 12.0;
    let x = (sw - w - 26.0).max(6.0);
    let y = 46.0;
    draw_mc_panel(draw, [x, y, w, h], None);
    for (i, line) in lines.iter().enumerate() {
        draw.text(
            line,
            [x + 8.0, y + 6.0 + i as f32 * 11.0],
            0xFFE0_E5F0,
            true,
        );
    }
}

pub(super) fn context_menu_width(
    host: &dyn ClientHost,
    draw: &dyn DrawContext,
    st: &AtlasState,
    menu: &crate::ui::ContextMenu,
) -> f32 {
    let mut max_w = 114.0_f32;
    for item in &menu.items {
        let lbl = if menu.delete_armed && matches!(item.action, ContextAction::DeletePin) {
            translate(host, "wayfinder.ui.delete_confirm", "Confirm?")
        } else {
            translate(host, item.label, item.label)
        };
        max_w = max_w.max(draw.text_width(&lbl) + 18.0);
    }
    if st.settings.menu_distances
        && let Some(track) = st.capture.player
    {
        let dx = menu.world_block[0] as f64 + 0.5 - track.pos[0];
        let dz = menu.world_block[1] as f64 + 0.5 - track.pos[2];
        let dist = (dx * dx + dz * dz).sqrt() as f32;
        let txt = format!(
            "{}, {}  {}",
            menu.world_block[0],
            menu.world_block[1],
            crate::i18n::format_distance(dist, st.settings.km_threshold, st.settings.km_decimals)
        );
        max_w = max_w.max(draw.text_width(&txt) + 14.0);
    }
    max_w
}

pub(super) fn draw_context_menu(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    st: &AtlasState,
    menu: &crate::ui::ContextMenu,
    mouse: [f32; 2],
    sw: f32,
    sh: f32,
) {
    let has_dist = st.settings.menu_distances && st.capture.player.is_some();
    let width = context_menu_width(host, draw, st, menu);
    let (panel, header, rects) = menu_layout_sized(menu, has_dist, width, sw, sh);
    if let (Some(hrect), Some(track)) = (header, st.capture.player) {
        let dx = menu.world_block[0] as f64 + 0.5 - track.pos[0];
        let dz = menu.world_block[1] as f64 + 0.5 - track.pos[2];
        let dist = (dx * dx + dz * dz).sqrt() as f32;
        let txt = format!(
            "{}, {}  {}",
            menu.world_block[0],
            menu.world_block[1],
            crate::i18n::format_distance(dist, st.settings.km_threshold, st.settings.km_decimals)
        );
        draw_mc_panel(draw, hrect, None);
        text_centered(
            draw,
            &txt,
            hrect[0] + hrect[2] / 2.0,
            hrect[1] + 3.0,
            0xFFFF_D060,
            true,
        );
    }
    draw_mc_panel(draw, panel, None);
    for (item, rect) in menu.items.iter().zip(rects) {
        let is_del = matches!(item.action, ContextAction::DeletePin);
        let armed = is_del && menu.delete_armed;
        let label = if armed {
            translate(host, "wayfinder.ui.delete_confirm", "Confirm?")
        } else {
            translate(host, item.label, item.label)
        };
        draw_button(draw, rect, &label, Some(mouse), true, armed);
    }
}
