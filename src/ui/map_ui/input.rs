//! Mouse, scroll, keyboard, and text input handling for the world map screen.

use std::time::Instant;

use mod_api::{ClientHost, Flow};

use crate::identity;
use crate::model::coords;
use crate::model::waypoint::{Pin, PinAnchor, PinKind, encode_share_link, pick_swatch};
use crate::render::compose::{self, world_to_view};
use crate::state::{AtlasState, gui_size};
use crate::ui::{
    ContextAction, Pending, PinTarget, ScreenMode, WaypointEdit, handle_text_field_key, hit,
    push_text_field_char, translate,
};

use super::layout::{
    ChartActionBtn, action_slot_at, action_slot_count, charts_modal_layout, compass_box,
    drawer_filter_rect, drawer_list_top, drawer_rect, drawer_tabs, drawer_visible_rows,
    menu_layout_sized, underground_popup_layout, zoom_bounds,
};
use super::side_panel::{side_pin_targets, side_player_entries};

fn approx_context_width(
    host: &dyn ClientHost,
    st: &AtlasState,
    menu: &crate::ui::ContextMenu,
) -> f32 {
    let mut max_w = 132.0_f32;
    for item in &menu.items {
        let lbl = if menu.delete_armed && matches!(item.action, ContextAction::DeletePin) {
            translate(host, "wayfinder.ui.delete_confirm", "Confirm?")
        } else {
            translate(host, item.label, item.label)
        };
        max_w = max_w.max(lbl.chars().count() as f32 * 5.8 + 18.0);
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
        max_w = max_w.max(txt.chars().count() as f32 * 5.8 + 14.0);
    }
    max_w
}

pub fn mouse_pressed(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    mouse: [f32; 2],
    button: i32,
    _modifiers: u32,
) -> Flow {
    let [gw, gh] = gui_size(host);
    let (sw, sh) = (gw as f32, gh as f32);
    // Strict top-down Z-order dispatch consuming both left and right clicks inside overlays.
    if crate::ui::chat_prompt_click(host, st, mouse, sw, sh, button) {
        return Flow::Cancel;
    }
    if st.settings.map_require_item && !st.has_map_item(host) {
        return Flow::Continue;
    }

    // 1. Map selection modal.
    if st.map_view.map_menu_open {
        if button == 0 {
            let live_view = st.is_viewing_live_dimension();
            let cfg_len = if live_view {
                st.dim_config.maps.len()
            } else {
                st.viewed_dim_config.maps.len()
            };
            let l = charts_modal_layout(sw, sh, cfg_len);
            let delete_click = live_view && hit(l.delete_btn, mouse) && cfg_len > 1;
            if !delete_click {
                st.map_view.map_delete_armed = false;
            }
            if hit(l.close_btn, mouse) {
                commit_map_panel_edits(host, st);
                st.map_view.map_menu_open = false;
                st.map_view.map_delete_armed = false;
                return Flow::Cancel;
            }
            if hit(l.slime_btn, mouse) {
                if st.map_view.slime_seed_editing {
                    commit_slime_seed(host, st);
                } else {
                    commit_map_panel_edits(host, st);
                    st.map_view.slime_seed_editing = true;
                    st.map_view.select_all = false;
                    st.map_view.slime_seed_text = st
                        .config
                        .slime_seed
                        .map(|v| v.to_string())
                        .unwrap_or_default();
                    st.map_view.cursor = st.map_view.slime_seed_text.chars().count();
                    st.map_view.cursor_blink_at = Some(Instant::now());
                }
                return Flow::Cancel;
            }
            if hit(l.tp_btn, mouse) {
                if st.map_view.tp_cmd_editing {
                    commit_tp_command(host, st);
                } else {
                    commit_map_panel_edits(host, st);
                    st.map_view.tp_cmd_editing = true;
                    st.map_view.select_all = false;
                    st.map_view.tp_cmd_text = st.config.tp_pos.clone();
                    st.map_view.cursor = st.map_view.tp_cmd_text.chars().count();
                    st.map_view.cursor_blink_at = Some(Instant::now());
                }
                return Flow::Cancel;
            }
            if live_view && hit(l.rename_btn, mouse) {
                if st.map_view.map_rename_editing {
                    commit_map_rename(host, st);
                } else {
                    commit_map_panel_edits(host, st);
                    st.map_view.map_rename_editing = true;
                    st.map_view.select_all = false;
                    st.map_view.map_rename_text = crate::ui::display_map_name(
                        host,
                        st.dim_config.map_id(),
                        st.dim_config.map_name(),
                    );
                    st.map_view.cursor = st.map_view.map_rename_text.chars().count();
                    st.map_view.cursor_blink_at = Some(Instant::now());
                }
                return Flow::Cancel;
            }
            commit_map_panel_edits(host, st);
            if hit(l.dim_btn, mouse) {
                st.cycle_viewed_dimension(host);
                st.map_view.map_menu_scroll = 0;
                return Flow::Cancel;
            }
            if live_view && hit(l.mode_btn, mouse) {
                st.cycle_selection_mode(host);
                return Flow::Cancel;
            }
            if live_view && hit(l.new_btn, mouse) {
                st.new_map(host);
                let max_scroll = st.dim_config.maps.len().saturating_sub(l.rows.len());
                st.map_view.map_menu_scroll = max_scroll;
                return Flow::Cancel;
            }
            if delete_click {
                if !st.map_view.map_delete_armed {
                    st.map_view.map_delete_armed = true;
                    let msg = translate(
                        host,
                        "wayfinder.msg.delete_confirm",
                        "Click Delete again to confirm",
                    );
                    st.waypoint_ui.set_message(msg);
                } else {
                    st.delete_map(host);
                    st.map_view.map_delete_armed = false;
                    let max_scroll = st.dim_config.maps.len().saturating_sub(l.rows.len());
                    st.map_view.map_menu_scroll = st.map_view.map_menu_scroll.min(max_scroll);
                }
                return Flow::Cancel;
            }
            if hit(l.export_btn, mouse) {
                st.pending = Pending::ExportMap;
                st.map_view.map_menu_open = false;
                return Flow::Cancel;
            }
            if live_view {
                let max_scroll = st.dim_config.maps.len().saturating_sub(l.rows.len());
                let scroll = st.map_view.map_menu_scroll.min(max_scroll);
                for (i, rect) in l.rows.iter().enumerate() {
                    if hit(*rect, mouse) {
                        if let Some(meta) = st.dim_config.maps.get(scroll + i) {
                            let id = meta.id.clone();
                            st.switch_map(host, &id);
                        }
                        return Flow::Cancel;
                    }
                }
            }
            if !hit(l.panel, mouse) {
                st.map_view.map_menu_open = false;
            }
        }
        return Flow::Cancel;
    }

    // 2. Context menu (always consumes outside clicks so they never fall through).
    if let Some(menu) = st.map_view.context_menu.clone() {
        let has_dist = st.settings.menu_distances && st.capture.player.is_some();
        let width = approx_context_width(host, st, &menu);
        let (_, _, rects) = menu_layout_sized(&menu, has_dist, width, sw, sh);
        if button == 0 {
            for (item, rect) in menu.items.iter().zip(rects) {
                if hit(rect, mouse) {
                    if matches!(item.action, ContextAction::DeletePin) && !menu.delete_armed {
                        if let Some(active) = st.map_view.context_menu.as_mut() {
                            active.delete_armed = true;
                        }
                        let msg = translate(
                            host,
                            "wayfinder.msg.delete_confirm",
                            "Click Delete again to confirm",
                        );
                        st.waypoint_ui.set_message(msg);
                        return Flow::Cancel;
                    }
                    execute_context_action(host, st, &menu, item.action);
                    return Flow::Cancel;
                }
            }
        }
        st.map_view.context_menu = None;
        return Flow::Cancel;
    }

    // 3. Slide-out drawer tabs & open drawer (block both LPM and PPM).
    let (wp_tab, pl_tab) = drawer_tabs(sh);
    if hit(wp_tab, mouse) {
        if button == 0 {
            let next = if st.map_view.side_panel == 1 { 0 } else { 1 };
            if next != st.map_view.side_panel {
                st.map_view.side_filter.clear();
                st.map_view.cursor = 0;
            }
            st.map_view.side_panel = next;
            st.map_view.side_panel_scroll = 0;
            st.map_view.side_filter_focus = false;
            st.map_view.select_all = false;
        }
        return Flow::Cancel;
    }
    if hit(pl_tab, mouse) {
        if button == 0 {
            let next = if st.map_view.side_panel == 2 { 0 } else { 2 };
            if next != st.map_view.side_panel {
                st.map_view.side_filter.clear();
                st.map_view.cursor = 0;
            }
            st.map_view.side_panel = next;
            st.map_view.side_panel_scroll = 0;
            st.map_view.side_filter_focus = false;
            st.map_view.select_all = false;
        }
        return Flow::Cancel;
    }
    if st.map_view.side_panel != 0 {
        let panel = drawer_rect(sh, st.map_view.cave_menu_open);
        if hit(panel, mouse) {
            if button == 0 {
                let filter_rect = drawer_filter_rect(panel);
                if hit(filter_rect, mouse) {
                    st.map_view.side_filter_focus = true;
                    st.map_view.select_all = false;
                    st.map_view.cursor = st.map_view.side_filter.chars().count();
                    st.map_view.cursor_blink_at = Some(Instant::now());
                    return Flow::Cancel;
                }
                st.map_view.side_filter_focus = false;
                st.map_view.select_all = false;
                let row_h = 16.0;
                let list_y = drawer_list_top(panel);
                let visible_rows = drawer_visible_rows(panel, row_h);
                let row = ((mouse[1] - list_y) / row_h).floor() as isize;
                if row >= 0 && (row as usize) < visible_rows {
                    let filter = st.map_view.side_filter.clone();
                    if st.map_view.side_panel == 1 {
                        let entries = side_pin_targets(st, &filter);
                        let max_scroll = entries.len().saturating_sub(visible_rows);
                        let scroll = st.map_view.side_panel_scroll.min(max_scroll);
                        let idx = scroll + row as usize;
                        if let Some((_label, _color, wx, wz)) = entries.get(idx) {
                            st.map_view.center = [*wx, *wz];
                            st.map_view.zoom_anchor = None;
                        }
                    } else {
                        let entries = side_player_entries(host, st, &filter);
                        let max_scroll = entries.len().saturating_sub(visible_rows);
                        let scroll = st.map_view.side_panel_scroll.min(max_scroll);
                        let idx = scroll + row as usize;
                        if let Some((_name, x, z)) = entries.get(idx) {
                            st.map_view.center = [*x, *z];
                            st.map_view.zoom_anchor = None;
                        }
                    }
                }
            }
            return Flow::Cancel;
        }
        st.map_view.side_filter_focus = false;
        st.map_view.select_all = false;
    }

    // 4. Cave mode popup.
    if st.map_view.cave_menu_open {
        let l = underground_popup_layout(sh);
        if button == 0 {
            if hit(l.mode_btn, mouse) {
                st.cycle_cave_mode(host);
                return Flow::Cancel;
            }
            let base_y = st.dim_config.cave_mode_start.unwrap_or_else(|| {
                st.capture
                    .player
                    .map(|p| p.pos[1].floor() as i32 + 3)
                    .unwrap_or(64)
            });
            if hit(l.auto_btn, mouse) {
                st.set_cave_top_y(host, None);
                return Flow::Cancel;
            }
            if hit(l.down_band_btn, mouse) {
                st.set_cave_top_y(host, Some(base_y - 32));
                return Flow::Cancel;
            }
            if hit(l.down_one_btn, mouse) {
                st.set_cave_top_y(host, Some(base_y - 1));
                return Flow::Cancel;
            }
            if hit(l.up_one_btn, mouse) {
                st.set_cave_top_y(host, Some(base_y + 1));
                return Flow::Cancel;
            }
            if hit(l.up_band_btn, mouse) {
                st.set_cave_top_y(host, Some(base_y + 32));
                return Flow::Cancel;
            }
            if !hit(l.panel, mouse) {
                st.map_view.cave_menu_open = false;
            }
            return Flow::Cancel;
        }
        if !hit(l.panel, mouse) {
            st.map_view.cave_menu_open = false;
        }
        return Flow::Cancel;
    }

    // 5. Compass rose click resets map rotation to north.
    if button == 0 && hit(compass_box(sw), mouse) {
        st.map_view.rotation = 0.0;
        return Flow::Cancel;
    }

    // 6. Top coordinates pill click copies current map center coordinates.
    if button == 0
        && let Some(pill) = st.map_view.coords_pill_rect
        && hit(pill, mouse)
    {
        let bx = st.map_view.center[0].floor() as i32;
        let bz = st.map_view.center[1].floor() as i32;
        copy_coords(host, st, bx, bz);
        return Flow::Cancel;
    }

    // 7. Edge buttons (consume both LPM and PPM).
    for i in 0..action_slot_count(st.settings.show_zoom_controls) {
        let entry = action_slot_at(i, sw, sh, st.settings.show_zoom_controls);
        if hit(entry.rect, mouse) {
            if button == 0 {
                match entry.btn {
                    ChartActionBtn::Pins => {
                        st.waypoint_ui.return_to_map = true;
                        st.screen_mode = ScreenMode::Waypoints;
                        st.waypoint_ui.filter_focus = false;
                    }
                    ChartActionBtn::TogglePins => {
                        let next = !st.settings.map_draw_pins;
                        st.settings.map_draw_pins = next;
                        st.write_setting(
                            host,
                            "mapview.draw_pins",
                            if next { "true" } else { "false" },
                        );
                    }
                    ChartActionBtn::Players => {
                        let next = !st.settings.show_players;
                        st.settings.show_players = next;
                        st.write_setting(
                            host,
                            "mapview.show_players",
                            if next { "true" } else { "false" },
                        );
                    }
                    ChartActionBtn::Radar => {
                        let next = !st.settings.show_radar;
                        st.settings.show_radar = next;
                        st.write_setting(
                            host,
                            "mapview.show_radar",
                            if next { "true" } else { "false" },
                        );
                    }
                    ChartActionBtn::Chunks => {
                        let next = !st.settings.map_chunks;
                        st.settings.map_chunks = next;
                        st.write_setting(
                            host,
                            "mapview.show_chunks",
                            if next { "true" } else { "false" },
                        );
                    }
                    ChartActionBtn::Slime => {
                        let next = !st.settings.map_slime;
                        st.settings.map_slime = next;
                        st.write_setting(
                            host,
                            "mapview.show_slime",
                            if next { "true" } else { "false" },
                        );
                    }
                    ChartActionBtn::Light => {
                        let next = !st.settings.map_light_tint;
                        st.settings.map_light_tint = next;
                        st.write_setting(
                            host,
                            "mapview.show_light_tint",
                            if next { "true" } else { "false" },
                        );
                    }
                    ChartActionBtn::Underground => {
                        if st.settings.cave_enabled {
                            st.map_view.cave_menu_open = !st.map_view.cave_menu_open;
                            st.map_view.context_menu = None;
                        }
                    }
                    ChartActionBtn::Dimension => {
                        st.cycle_viewed_dimension(host);
                    }
                    ChartActionBtn::Prefs => st.pending = Pending::CloseThenModSettings,
                    ChartActionBtn::Help => st.map_view.controls_open = !st.map_view.controls_open,
                    ChartActionBtn::Charts => {
                        st.map_view.map_menu_open = true;
                        st.map_view.context_menu = None;
                    }
                    ChartActionBtn::SavePng => {
                        st.pending = Pending::ExportMap;
                        st.map_view.map_menu_open = false;
                    }
                    ChartActionBtn::Closer => zoom_at(st, sw, sh, [sw / 2.0, sh / 2.0], 1.0 / 1.2),
                    ChartActionBtn::Wider => zoom_at(st, sw, sh, [sw / 2.0, sh / 2.0], 1.2),
                }
            }
            return Flow::Cancel;
        }
    }

    let opts = st.map_options(gw, gh);
    if button == 1 {
        let world = compose::view_to_world(&opts, mouse[0], mouse[1]);
        let bx = world[0].floor() as i32;
        let bz = world[1].floor() as i32;
        let live_view = st.is_viewing_live_dimension();
        let wp_target = if live_view {
            waypoint_at(st, &opts, mouse)
        } else {
            None
        };
        let items = if live_view {
            st.current_context_items(wp_target.as_ref())
        } else {
            st.viewed_dimension_context_items()
        };
        st.map_view.context_menu = Some(crate::ui::ContextMenu {
            screen_pos: mouse,
            world_block: [bx, bz],
            waypoint_target: wp_target,
            items,
            delete_armed: false,
        });
        return Flow::Cancel;
    }

    if button == 0 {
        st.map_view.dragging = Some(0);
        st.map_view.drag_accum = [0.0, 0.0];
        st.map_view.drag_moved = false;
        st.map_view.zoom_anchor = None;
        return Flow::Cancel;
    }
    Flow::Continue
}

pub fn mouse_released(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    mouse: [f32; 2],
    button: i32,
    _modifiers: u32,
) -> Flow {
    if st.map_view.dragging == Some(button) {
        let was_click = button == 0 && !st.map_view.drag_moved;
        st.map_view.dragging = None;
        st.map_view.drag_accum = [0.0, 0.0];
        st.map_view.drag_moved = false;
        if was_click && st.is_viewing_live_dimension() {
            let [gw, gh] = gui_size(host);
            let opts = st.map_options(gw, gh);
            if let Some(target) = waypoint_at(st, &opts, mouse) {
                st.map_view.last_empty_click = None;
                if target.paired {
                    // Paired pins belong to the other dimension's archive: offer the read-only
                    // actions instead of opening the live editor for a different pin.
                    let world = compose::view_to_world(&opts, mouse[0], mouse[1]);
                    let bx = world[0].floor() as i32;
                    let bz = world[1].floor() as i32;
                    let items = st.current_context_items(Some(&target));
                    st.map_view.context_menu = Some(crate::ui::ContextMenu {
                        screen_pos: mouse,
                        world_block: [bx, bz],
                        waypoint_target: Some(target),
                        items,
                        delete_armed: false,
                    });
                    return Flow::Cancel;
                }
                open_edit_for_target(st, &target.set, target.index);
                return Flow::Cancel;
            }
            // Double-click on empty map opens waypoint creation at that block.
            let now = Instant::now();
            if let Some((prev_at, prev_pos)) = st.map_view.last_empty_click
                && now.duration_since(prev_at).as_millis() <= 350
                && (mouse[0] - prev_pos[0]).hypot(mouse[1] - prev_pos[1]) <= 6.0
            {
                st.map_view.last_empty_click = None;
                let world = compose::view_to_world(&opts, mouse[0], mouse[1]);
                let bx = world[0].floor() as i32;
                let bz = world[1].floor() as i32;
                let by = block_y_at(st, host, bx, bz);
                start_new_waypoint_edit(st, [bx, by, bz]);
                return Flow::Cancel;
            }
            st.map_view.last_empty_click = Some((now, mouse));
        }
    }
    Flow::Continue
}

pub fn mouse_dragged(
    _host: &dyn ClientHost,
    st: &mut AtlasState,
    delta: [f32; 2],
    button: i32,
    _modifiers: u32,
) -> Flow {
    if st.map_view.dragging == Some(button) && button == 0 {
        st.map_view.drag_accum[0] += delta[0];
        st.map_view.drag_accum[1] += delta[1];
        if st.map_view.drag_accum[0].hypot(st.map_view.drag_accum[1]) > 4.0 {
            st.map_view.drag_moved = true;
        }
        st.map_view.zoom_anchor = None;
        let bpp = st.animated_map_bpp();
        let theta = (st.map_view.rotation as f64).to_radians();
        let (cos, sin) = (theta.cos(), theta.sin());
        let dx = delta[0] as f64;
        let dy = delta[1] as f64;
        let world_dx = (dx * cos - dy * sin) * bpp;
        let world_dz = (dx * sin + dy * cos) * bpp;
        st.map_view.center[0] -= world_dx;
        st.map_view.center[1] -= world_dz;
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Steps along a clean zoom ladder: powers of two below 1x, integer magnifications above 1x.
pub(super) fn zoom_ladder_step(current: f64, direction: f64) -> f64 {
    const FRACTIONS: [f64; 5] = [0.0625, 0.125, 0.25, 0.5, 1.0];
    let tol = 1e-6;
    if direction > 0.0 {
        for &stop in &FRACTIONS {
            if current < stop - tol {
                return stop;
            }
        }
        (current + tol).floor() + 1.0
    } else if current <= 1.0 + tol {
        for &stop in FRACTIONS.iter().rev() {
            if current > stop + tol {
                return stop;
            }
        }
        (current * 0.5).max(1.0 / 512.0)
    } else {
        ((current - tol).ceil() - 1.0).max(1.0)
    }
}

pub fn mouse_scrolled(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    scroll: [f64; 2],
    mouse: [f32; 2],
    modifiers: u32,
) -> Flow {
    let [gw, gh] = gui_size(host);
    let (sw, sh) = (gw as f32, gh as f32);
    if st.map_view.map_menu_open {
        let count = if st.is_viewing_live_dimension() {
            st.dim_config.maps.len()
        } else {
            st.viewed_dim_config.maps.len()
        };
        let visible_rows = charts_modal_layout(sw, sh, count).rows.len();
        let max_scroll = count.saturating_sub(visible_rows);
        if scroll[1] > 0.0 {
            st.map_view.map_menu_scroll = st.map_view.map_menu_scroll.saturating_sub(1);
        } else if scroll[1] < 0.0 {
            st.map_view.map_menu_scroll = (st.map_view.map_menu_scroll + 1).min(max_scroll);
        }
        return Flow::Cancel;
    }
    if st.map_view.context_menu.is_some() || st.map_view.cave_menu_open {
        return Flow::Cancel;
    }
    if st.map_view.side_panel != 0 {
        let panel = drawer_rect(sh, st.map_view.cave_menu_open);
        if hit(panel, mouse) {
            let row_h = 16.0;
            let visible_rows = drawer_visible_rows(panel, row_h);
            let filter = st.map_view.side_filter.clone();
            let count = if st.map_view.side_panel == 1 {
                side_pin_targets(st, &filter).len()
            } else {
                side_player_entries(host, st, &filter).len()
            };
            let max_scroll = count.saturating_sub(visible_rows);
            let cur = st.map_view.side_panel_scroll.min(max_scroll);
            st.map_view.side_panel_scroll = if scroll[1] > 0.0 {
                cur.saturating_sub(1)
            } else if scroll[1] < 0.0 {
                (cur + 1).min(max_scroll)
            } else {
                cur
            };
            return Flow::Cancel;
        }
    }
    let amount = scroll[1];
    if amount == 0.0 {
        return Flow::Continue;
    }
    if modifiers & 2 != 0 {
        let cur_zoom = 1.0 / st.map_view.target_bpp.max(1e-9);
        let next_zoom = zoom_ladder_step(cur_zoom, amount);
        let (min_bpp, max_bpp) = zoom_bounds(&st.settings);
        let target_bpp = (1.0 / next_zoom).clamp(min_bpp, max_bpp);
        let factor = target_bpp / st.map_view.target_bpp.max(1e-9);
        zoom_at(st, sw, sh, mouse, factor);
        return Flow::Cancel;
    }
    let factor = 1.2f64.powf(-amount.clamp(-10.0, 10.0));
    zoom_at(st, sw, sh, mouse, factor);
    Flow::Cancel
}

pub fn key_pressed(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    key: &str,
    repeat: bool,
    modifiers: u32,
) -> Flow {
    let ctrl = modifiers & 2 != 0;
    if st.map_view.side_filter_focus {
        if key == "key.keyboard.escape" {
            st.map_view.side_filter_focus = false;
            st.map_view.select_all = false;
        } else if matches!(key, "key.keyboard.enter" | "key.keyboard.keypad.enter") {
            let filter = st.map_view.side_filter.clone();
            if st.map_view.side_panel == 1 {
                if let Some((_, _, wx, wz)) = side_pin_targets(st, &filter).into_iter().next()
                {
                    st.map_view.center = [wx, wz];
                    st.map_view.zoom_anchor = None;
                }
            } else if let Some((_, x, z)) =
                side_player_entries(host, st, &filter).into_iter().next()
            {
                st.map_view.center = [x, z];
                st.map_view.zoom_anchor = None;
            }
            st.map_view.side_filter_focus = false;
            st.map_view.select_all = false;
        } else {
            handle_text_field_key(
                host,
                &mut st.map_view.side_filter,
                &mut st.map_view.select_all,
                &mut st.map_view.cursor,
                &mut st.map_view.cursor_blink_at,
                key,
                ctrl,
                48,
                |c| !c.is_control(),
            );
        }
        return Flow::Cancel;
    }
    if key == "key.keyboard.escape" {
        if st.map_view.context_menu.is_some() {
            st.map_view.context_menu = None;
            return Flow::Cancel;
        }
        if st.map_view.slime_seed_editing
            || st.map_view.tp_cmd_editing
            || st.map_view.map_rename_editing
        {
            st.map_view.slime_seed_editing = false;
            st.map_view.tp_cmd_editing = false;
            st.map_view.map_rename_editing = false;
            st.map_view.select_all = false;
            return Flow::Cancel;
        }
        if st.map_view.cave_menu_open {
            st.map_view.cave_menu_open = false;
            return Flow::Cancel;
        }
        if st.map_view.map_menu_open {
            st.map_view.map_menu_open = false;
            st.map_view.map_delete_armed = false;
            return Flow::Cancel;
        }
        if st.map_view.controls_open {
            st.map_view.controls_open = false;
            return Flow::Cancel;
        }
        if st.map_view.side_panel != 0 {
            st.map_view.side_panel = 0;
            st.map_view.side_filter_focus = false;
            st.map_view.select_all = false;
            return Flow::Cancel;
        }
        return Flow::Continue;
    }
    if st.map_view.slime_seed_editing {
        if matches!(key, "key.keyboard.enter" | "key.keyboard.keypad.enter") {
            commit_slime_seed(host, st);
        } else {
            handle_text_field_key(
                host,
                &mut st.map_view.slime_seed_text,
                &mut st.map_view.select_all,
                &mut st.map_view.cursor,
                &mut st.map_view.cursor_blink_at,
                key,
                ctrl,
                20,
                |c| c.is_ascii_digit() || c == '-',
            );
        }
        return Flow::Cancel;
    }
    if st.map_view.tp_cmd_editing {
        if matches!(key, "key.keyboard.enter" | "key.keyboard.keypad.enter") {
            commit_tp_command(host, st);
        } else {
            handle_text_field_key(
                host,
                &mut st.map_view.tp_cmd_text,
                &mut st.map_view.select_all,
                &mut st.map_view.cursor,
                &mut st.map_view.cursor_blink_at,
                key,
                ctrl,
                120,
                |c| !c.is_control(),
            );
        }
        return Flow::Cancel;
    }
    if st.map_view.map_rename_editing {
        if matches!(key, "key.keyboard.enter" | "key.keyboard.keypad.enter") {
            commit_map_rename(host, st);
        } else {
            handle_text_field_key(
                host,
                &mut st.map_view.map_rename_text,
                &mut st.map_view.select_all,
                &mut st.map_view.cursor,
                &mut st.map_view.cursor_blink_at,
                key,
                ctrl,
                48,
                |c| !c.is_control(),
            );
        }
        return Flow::Cancel;
    }
    if st.map_view.map_menu_open || st.map_view.context_menu.is_some() {
        return Flow::Cancel;
    }
    let [gw, gh] = gui_size(host);
    let (sw, sh) = (gw as f32, gh as f32);
    if crate::ui::matches_mod_key(
        host,
        crate::keys::ACT_ZOOM_CLOSER,
        key,
        modifiers,
        "key.keyboard.i",
    ) {
        zoom_at(st, sw, sh, [sw / 2.0, sh / 2.0], 1.0 / 1.2);
        return Flow::Cancel;
    }
    if crate::ui::matches_mod_key(
        host,
        crate::keys::ACT_ZOOM_WIDER,
        key,
        modifiers,
        "key.keyboard.o",
    ) {
        zoom_at(st, sw, sh, [sw / 2.0, sh / 2.0], 1.2);
        return Flow::Cancel;
    }
    if !repeat
        && crate::ui::matches_mod_key(
            host,
            crate::keys::ACT_PIN_BROWSER,
            key,
            modifiers,
            "key.keyboard.u",
        )
    {
        st.waypoint_ui.return_to_map = true;
        st.screen_mode = ScreenMode::Waypoints;
        st.waypoint_ui.filter_focus = false;
        return Flow::Cancel;
    }
    if !repeat
        && crate::ui::matches_mod_key(
            host,
            crate::keys::ACT_OPEN_CHART,
            key,
            modifiers,
            "key.keyboard.m",
        )
    {
        st.pending = Pending::CloseScreen;
        return Flow::Cancel;
    }
    if !repeat
        && crate::ui::matches_mod_key(
            host,
            crate::keys::ACT_OPEN_PREFS,
            key,
            modifiers,
            "key.keyboard.y",
        )
    {
        st.pending = Pending::CloseThenModSettings;
        return Flow::Cancel;
    }
    if !repeat
        && crate::ui::matches_mod_key(
            host,
            crate::keys::ACT_DROP_PIN,
            key,
            modifiers,
            "key.keyboard.b",
        )
    {
        if let Some(track) = st.capture.player {
            let pos = [
                track.pos[0].floor() as i32,
                track.pos[1].floor() as i32,
                track.pos[2].floor() as i32,
            ];
            start_new_waypoint_edit(st, pos);
            st.waypoint_ui.swallow_chars = 1;
        }
        return Flow::Cancel;
    }
    match key {
        "key.keyboard.w" | "key.keyboard.up" | "key.keyboard.s" | "key.keyboard.down"
        | "key.keyboard.a" | "key.keyboard.left" | "key.keyboard.d" | "key.keyboard.right"
        | "key.keyboard.q" | "key.keyboard.e" => Flow::Cancel,
        "key.keyboard.equal" | "key.keyboard.keypad.add" => {
            zoom_at(st, sw, sh, [sw / 2.0, sh / 2.0], 1.0 / 1.2);
            Flow::Cancel
        }
        "key.keyboard.minus" | "key.keyboard.keypad.subtract" => {
            zoom_at(st, sw, sh, [sw / 2.0, sh / 2.0], 1.2);
            Flow::Cancel
        }
        "key.keyboard.c" => {
            center_on_player(st);
            Flow::Cancel
        }
        "key.keyboard.r" => {
            st.map_view.rotation = 0.0;
            Flow::Cancel
        }
        "key.keyboard.h" => {
            if !repeat {
                st.map_view.controls_open = !st.map_view.controls_open;
            }
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

pub fn char_typed(_host: &dyn ClientHost, st: &mut AtlasState, c: char, _modifiers: u32) -> Flow {
    if st.map_view.slime_seed_editing {
        push_text_field_char(
            &mut st.map_view.slime_seed_text,
            &mut st.map_view.select_all,
            &mut st.map_view.cursor,
            &mut st.map_view.cursor_blink_at,
            c,
            20,
            |ch| ch.is_ascii_digit() || ch == '-',
        );
        return Flow::Cancel;
    }
    if st.map_view.tp_cmd_editing {
        push_text_field_char(
            &mut st.map_view.tp_cmd_text,
            &mut st.map_view.select_all,
            &mut st.map_view.cursor,
            &mut st.map_view.cursor_blink_at,
            c,
            120,
            |ch| !ch.is_control(),
        );
        return Flow::Cancel;
    }
    if st.map_view.map_rename_editing {
        push_text_field_char(
            &mut st.map_view.map_rename_text,
            &mut st.map_view.select_all,
            &mut st.map_view.cursor,
            &mut st.map_view.cursor_blink_at,
            c,
            48,
            |ch| !ch.is_control(),
        );
        return Flow::Cancel;
    }
    if st.map_view.side_filter_focus && !c.is_control() {
        push_text_field_char(
            &mut st.map_view.side_filter,
            &mut st.map_view.select_all,
            &mut st.map_view.cursor,
            &mut st.map_view.cursor_blink_at,
            c,
            48,
            |_| true,
        );
        return Flow::Cancel;
    }
    Flow::Continue
}

fn commit_map_panel_edits(host: &dyn ClientHost, st: &mut AtlasState) {
    if st.map_view.slime_seed_editing {
        commit_slime_seed(host, st);
    }
    if st.map_view.tp_cmd_editing {
        commit_tp_command(host, st);
    }
    if st.map_view.map_rename_editing {
        commit_map_rename(host, st);
    }
}

fn commit_tp_command(host: &dyn ClientHost, st: &mut AtlasState) {
    st.map_view.tp_cmd_editing = false;
    st.map_view.select_all = false;
    let text = st.map_view.tp_cmd_text.trim().to_owned();
    if text.is_empty() {
        return;
    }
    if text != st.config.tp_pos {
        st.config.tp_pos = text;
        let path = identity::config_path();
        if !crate::store::write_json(host, &path, &st.config) {
            let msg = translate(
                host,
                "wayfinder.msg.config_save_failed",
                "Could not save the mod config",
            );
            st.set_error(msg);
        }
        let msg = translate(host, "wayfinder.msg.tp_updated", "TP command updated");
        st.waypoint_ui.set_message(msg);
    }
}

fn commit_map_rename(host: &dyn ClientHost, st: &mut AtlasState) {
    st.map_view.map_rename_editing = false;
    st.map_view.select_all = false;
    let name = st.map_view.map_rename_text.trim().to_owned();
    if !name.is_empty() {
        st.rename_current_map(host, &name);
        let msg = crate::i18n::tr_args(
            host,
            "wayfinder.msg.map_renamed",
            "Map renamed to {0}",
            &[&name],
        );
        st.waypoint_ui.set_message(msg);
    }
}

fn commit_slime_seed(host: &dyn ClientHost, st: &mut AtlasState) {
    st.map_view.slime_seed_editing = false;
    st.map_view.select_all = false;
    let text = st.map_view.slime_seed_text.trim().to_owned();
    let seed = if text.is_empty() {
        None
    } else {
        match text.parse::<i64>() {
            Ok(seed) => Some(seed),
            Err(_) => {
                let msg = translate(
                    host,
                    "wayfinder.msg.invalid_slime_seed",
                    "Invalid slime seed",
                );
                st.waypoint_ui.set_message(msg);
                return;
            }
        }
    };
    if seed != st.config.slime_seed {
        st.config.slime_seed = seed;
        let path = identity::config_path();
        if !crate::store::write_json(host, &path, &st.config) {
            let msg = translate(
                host,
                "wayfinder.msg.config_save_failed",
                "Could not save the mod config",
            );
            st.set_error(msg);
        }
        st.map_bake.clear();
        st.minimap_bake.clear();
        st.viewed_bake.clear();
        let value = seed
            .map(|v| v.to_string())
            .unwrap_or_else(|| translate(host, "wayfinder.ui.none", "none"));
        let msg = crate::i18n::tr_args(
            host,
            "wayfinder.msg.slime_seed",
            "Slime seed: {0}",
            &[&value],
        );
        st.waypoint_ui.set_message(msg);
    }
}

fn zoom_at(st: &mut AtlasState, _sw: f32, _sh: f32, mouse: [f32; 2], factor: f64) {
    let (min_bpp, max_bpp) = zoom_bounds(&st.settings);
    let new_target = (st.map_view.target_bpp * factor).clamp(min_bpp, max_bpp);
    if (new_target - st.map_view.target_bpp).abs() < 1e-12 {
        return;
    }
    st.map_view.target_bpp = new_target;
    st.map_view.zoom_anchor = Some(mouse);
}

fn center_on_player(st: &mut AtlasState) {
    if let Some(track) = st.capture.player {
        st.map_view.center = [track.pos[0], track.pos[2]];
    }
}

pub(super) fn waypoint_at(
    st: &AtlasState,
    opts: &compose::ComposeOptions,
    mouse: [f32; 2],
) -> Option<PinTarget> {
    if !st.is_viewing_live_dimension()
        || !st.settings.pins_active
        || !st.settings.map_draw_pins
    {
        return None;
    }
    let zoom = 1.0 / opts.bpp.max(1e-9);
    let local_allowed = zoom >= st.settings.local_pin_min_zoom as f64;
    let mut best: Option<(PinTarget, f32)> = None;
    let mut consider = |set: &str, index: usize, wp: &Pin, scale: f64, paired: bool| {
        if wp.muted && !st.settings.include_muted_pins {
            return;
        }
        if !local_allowed && wp.anchor == PinAnchor::Local {
            return;
        }
        let pt = world_to_view(
            opts,
            (wp.pos[0] as f64 + 0.5) * scale,
            (wp.pos[2] as f64 + 0.5) * scale,
        );
        let dx = pt[0] - mouse[0];
        let dy = pt[1] - mouse[1];
        let d2 = dx * dx + dy * dy;
        if d2 <= 11.0 * 11.0 && best.as_ref().is_none_or(|b| d2 < b.1) {
            best = Some((
                PinTarget {
                    set: set.to_owned(),
                    index,
                    paired,
                },
                d2,
            ));
        }
    };
    for set in &st.pin_archive.groups {
        if !st.settings.merge_pin_groups && set.title != st.pin_archive.active_group {
            continue;
        }
        for (i, wp) in set.pins.iter().enumerate() {
            consider(&set.title, i, wp, 1.0, false);
        }
    }
    let paired_scaled = st.settings.pair_nether_scale && st.paired_dim_tag.is_some();
    if paired_scaled {
        for set in &st.paired_pins.groups {
            if !st.settings.merge_pin_groups && set.title != st.paired_pins.active_group {
                continue;
            }
            for (i, wp) in set.pins.iter().enumerate() {
                consider(&set.title, i, wp, st.paired_dim_scale_ratio, true);
            }
        }
    }
    best.map(|(target, _)| target)
}

fn open_edit_for_target(st: &mut AtlasState, set_name: &str, index: usize) {
    let Some(set) = st.pin_archive.find_group(set_name) else {
        return;
    };
    let Some(wp) = set.pins.get(index).cloned() else {
        return;
    };
    st.pin_archive.active_group = set_name.to_owned();
    st.waypoint_ui.selected = Some(index);
    let edit = WaypointEdit::from_wp(set_name.to_owned(), Some(index), wp);
    st.waypoint_ui.cursor = edit.field_text(edit.field).chars().count();
    st.waypoint_ui.cursor_blink_at = Some(Instant::now());
    st.waypoint_ui.editing = Some(edit);
    st.waypoint_ui.return_to_map = true;
    st.screen_mode = ScreenMode::Waypoints;
    st.map_view.context_menu = None;
}

fn start_new_waypoint_edit(st: &mut AtlasState, pos: [i32; 3]) {
    let set_name = st.pin_archive.active_group.clone();
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    st.waypoint_ui.editing = Some(WaypointEdit::new_for_creation(
        set_name,
        pos[0],
        pos[1],
        pos[2],
        pick_swatch(seed),
    ));
    st.waypoint_ui.cursor = 0;
    st.waypoint_ui.cursor_blink_at = Some(Instant::now());
    st.waypoint_ui.return_to_map = true;
    st.screen_mode = ScreenMode::Waypoints;
    st.map_view.context_menu = None;
}

fn block_y_at(st: &mut AtlasState, host: &dyn ClientHost, bx: i32, bz: i32) -> i32 {
    let layer = st.active_map_layer(host);
    let (key, slot, _) = coords::block_in_region(coords::cave_layer_key(layer), bx, bz);
    let store = st.active_map_store_mut();
    if !store.is_cached(&key) {
        store.ensure(host, key);
    }
    if let Some(region) = store.region(&key)
        && let Some(tile) = region.tile(slot)
    {
        let cell = tile.get(bx.rem_euclid(16) as usize, bz.rem_euclid(16) as usize);
        if !cell.unknown() {
            return cell.height as i32 + 1;
        }
    }
    st.capture
        .player
        .map(|p| p.pos[1].floor() as i32)
        .unwrap_or(64)
}

fn copy_coords(host: &dyn ClientHost, st: &mut AtlasState, bx: i32, bz: i32) {
    let by = block_y_at(st, host, bx, bz);
    let text = format!("{bx} {by} {bz}");
    #[cfg(not(target_arch = "wasm32"))]
    {
        host.set_clipboard_text(&text);
        let msg = crate::i18n::tr_args(host, "wayfinder.msg.copied", "Copied {0}", &[&text]);
        st.waypoint_ui.set_message(msg);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (&text, host);
        let msg = translate(
            host,
            "wayfinder.msg.clipboard_unavailable",
            "Clipboard is unavailable",
        );
        st.waypoint_ui.set_message(msg);
    }
}

fn execute_context_action(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    menu: &crate::ui::ContextMenu,
    action: ContextAction,
) {
    let [bx, bz] = menu.world_block;
    st.map_view.context_menu = None;
    let live_view = st.is_viewing_live_dimension();
    if !live_view
        && matches!(
            action,
            ContextAction::CreatePin
                | ContextAction::CreateQuickPin
                | ContextAction::EditPin
                | ContextAction::TogglePin
                | ContextAction::SharePin
                | ContextAction::DeletePin
        )
    {
        return;
    }
    match action {
        ContextAction::CreatePin => {
            let by = block_y_at(st, host, bx, bz);
            start_new_waypoint_edit(st, [bx, by, bz]);
        }
        ContextAction::CreateQuickPin => {
            let by = block_y_at(st, host, bx, bz);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let mut wp = Pin::new(
                &translate(host, "wayfinder.ui.quick_marker", "Quick marker"),
                bx,
                by,
                bz,
                pick_swatch(now),
            );
            wp.glyph = "Q".to_owned();
            wp.kind = PinKind::Ephemeral;
            wp.created = now;
            wp.anchor = if st.settings.ephemeral_global {
                PinAnchor::World
            } else {
                PinAnchor::Local
            };
            st.pin_archive.active_group_mut().pins.push(wp);
            st.bump_pins_rev();
            let (xs, ys, zs) = (bx.to_string(), by.to_string(), bz.to_string());
            let msg = crate::i18n::tr_args(
                host,
                "wayfinder.msg.temp_waypoint_at",
                "Quick marker placed at {0} {1} {2}",
                &[&xs, &ys, &zs],
            );
            st.waypoint_ui.set_message(msg);
        }
        ContextAction::EditPin => {
            if let Some(target) = &menu.waypoint_target
                && !target.paired
            {
                open_edit_for_target(st, &target.set, target.index);
            }
        }
        ContextAction::TogglePin => {
            if let Some(target) = &menu.waypoint_target
                && !target.paired
                && let Some(wp) = st
                    .pin_archive
                    .find_group_mut(&target.set)
                    .and_then(|s| s.pins.get_mut(target.index))
            {
                wp.muted = !wp.muted;
                let state = if wp.muted {
                    translate(host, "wayfinder.ui.disabled", "Muted")
                } else {
                    translate(host, "wayfinder.ui.enabled", "Active")
                };
                let name = wp.display_text().to_owned();
                st.mark_pins_dirty();
                st.save_pins(host, true);
                let msg = crate::i18n::tr_args(
                    host,
                    "wayfinder.msg.waypoint_state",
                    "{0}: {1}",
                    &[&name, &state],
                );
                st.waypoint_ui.set_message(msg);
            }
        }
        ContextAction::SharePin => {
            if let Some(target) = &menu.waypoint_target {
                let (pin, dim) = if target.paired {
                    (
                        st.paired_pins
                            .find_group(&target.set)
                            .and_then(|s| s.pins.get(target.index))
                            .cloned(),
                        st.paired_dimension.clone(),
                    )
                } else {
                    (
                        st.pin_archive
                            .find_group(&target.set)
                            .and_then(|s| s.pins.get(target.index))
                            .cloned(),
                        st.dimension.clone(),
                    )
                };
                let Some(wp) = pin else {
                    return;
                };
                let msg = encode_share_link(&wp, &dim);
                st.pending = Pending::SendChat(msg);
                let msg = translate(
                    host,
                    "wayfinder.msg.shared_in_chat",
                    "Pin link posted to chat",
                );
                st.waypoint_ui.set_message(msg);
            }
        }
        ContextAction::DeletePin => {
            if let Some(target) = &menu.waypoint_target
                && !target.paired
                && let Some(set) = st.pin_archive.find_group_mut(&target.set)
                && target.index < set.pins.len()
            {
                let removed = set.pins.remove(target.index);
                st.waypoint_ui.selected = None;
                st.mark_pins_dirty();
                st.save_pins(host, true);
                let label = removed.display_text().to_owned();
                let msg = crate::i18n::tr_args(
                    host,
                    "wayfinder.msg.deleted",
                    "Removed \"{0}\"",
                    &[&label],
                );
                st.waypoint_ui.set_message(msg);
            }
        }
        ContextAction::TeleportHere => {
            let by = block_y_at(st, host, bx, bz);
            let dim = if st.is_viewing_live_dimension() {
                None
            } else {
                Some(st.viewed_dimension.as_str())
            };
            let Some(cmd) = st.teleport_command_for_pos(bx, by, bz, None, dim) else {
                let msg = translate(
                    host,
                    "wayfinder.msg.teleport_invalid_dimension",
                    "Cannot teleport: invalid dimension",
                );
                st.set_error(msg);
                return;
            };
            st.pending = Pending::SendChat(cmd);
            let (xs, ys, zs) = (bx.to_string(), by.to_string(), bz.to_string());
            let msg = crate::i18n::tr_args(
                host,
                "wayfinder.msg.teleporting",
                "Teleporting to {0} {1} {2}",
                &[&xs, &ys, &zs],
            );
            st.waypoint_ui.set_message(msg);
        }
        ContextAction::CopyCoords => {
            copy_coords(host, st, bx, bz);
        }
        ContextAction::CenterHere => {
            st.map_view.center = [bx as f64 + 0.5, bz as f64 + 0.5];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_ladder_step_handles_fractions_and_integers() {
        let mut z = 1.0f64;
        for _ in 0..100 {
            z = zoom_ladder_step(z, 1.0);
        }
        assert_eq!(z, 101.0);
        assert_eq!(zoom_ladder_step(49.0 - 1e-12, 1.0), 50.0);
        assert_eq!(zoom_ladder_step(49.0 + 1e-12, -1.0), 48.0);
        assert_eq!(zoom_ladder_step(0.5, -1.0), 0.25);
        assert_eq!(zoom_ladder_step(0.25, 1.0), 0.5);
        assert_eq!(zoom_ladder_step(0.125, -1.0), 0.0625);
    }
}
