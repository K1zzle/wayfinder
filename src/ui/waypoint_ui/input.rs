//! Mouse, scroll, keyboard, and text input handling for the waypoint browser/editor screen.

use std::time::Instant;

use mod_api::{ClientHost, Flow};

use crate::model::waypoint::{PIN_SWATCHES, PinAnchor, PinGroup, derive_glyph, encode_share_link, pick_swatch};
use crate::state::{AtlasState, gui_size};
use crate::ui::{
    Pending, ScreenMode, WaypointEdit, handle_text_field_key, hit, push_text_field_char, translate,
};

use super::layout::{
    ROW_H, TEXT_FIELDS, details_action_rects, edit_action_rects, layout, model_edit_rects,
};
use super::{cycle_set, filtered_indices};

fn leave_waypoints_screen(st: &mut AtlasState) {
    st.waypoint_ui.reset_transient();
    if st.waypoint_ui.return_to_map {
        st.screen_mode = ScreenMode::Map;
    } else {
        st.pending = Pending::CloseScreen;
    }
}

pub fn mouse_pressed(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    mouse: [f32; 2],
    button: i32,
    _modifiers: u32,
) -> Flow {
    let [gw, gh] = gui_size(host);
    let l = layout(gw as f32, gh as f32);
    // Any click that is not aimed at deleting the active group disarms the confirmation.
    if !(button == 0 && hit(l.delete_set, mouse) && st.pin_archive.groups.len() > 1) {
        st.waypoint_ui.set_delete_armed = false;
    }
    if crate::ui::chat_prompt_click(host, st, mouse, gw as f32, gh as f32, button) {
        return Flow::Cancel;
    }
    if button != 0 {
        return Flow::Continue;
    }

    // Clicking outside the card closes the overlay when there are no unsaved edits open.
    if !hit(l.card, mouse) {
        if st.waypoint_ui.editing.is_none() && !st.waypoint_ui.set_rename_editing {
            leave_waypoints_screen(st);
        }
        return Flow::Cancel;
    }

    if hit(l.close_btn, mouse) {
        leave_waypoints_screen(st);
        return Flow::Cancel;
    }

    // Top-level set bar buttons.
    if hit(l.prev_set, mouse) {
        st.waypoint_ui.set_rename_editing = false;
        cycle_set(host, st, -1);
        return Flow::Cancel;
    }
    if hit(l.next_set, mouse) {
        st.waypoint_ui.set_rename_editing = false;
        cycle_set(host, st, 1);
        return Flow::Cancel;
    }
    if hit(l.new_set, mouse) {
        st.waypoint_ui.set_rename_editing = false;
        let mut n = st.pin_archive.groups.len() + 1;
        let name = loop {
            let ns = n.to_string();
            let candidate =
                crate::i18n::tr_args(host, "wayfinder.ui.set_default_name", "Group {0}", &[&ns]);
            if st.pin_archive.find_group(&candidate).is_none() {
                break candidate;
            }
            n += 1;
        };
        st.pin_archive.groups.push(PinGroup::new(&name));
        st.pin_archive.active_group = name.clone();
        st.waypoint_ui.selected = None;
        st.waypoint_ui.editing = None;
        st.waypoint_ui.delete_armed = None;
        st.waypoint_ui.set_delete_armed = false;
        st.waypoint_ui.select_all = false;
        st.waypoint_ui.cursor = 0;
        st.mark_pins_dirty();
        st.save_pins(host, true);
        let msg = crate::i18n::tr_args(
            host,
            "wayfinder.msg.set_created",
            "Created group {0}",
            &[&name],
        );
        st.waypoint_ui.set_message(msg);
        return Flow::Cancel;
    }
    if hit(l.rename_set, mouse) {
        if st.waypoint_ui.set_rename_editing {
            commit_set_rename(host, st);
        } else {
            st.waypoint_ui.set_rename_editing = true;
            st.waypoint_ui.set_rename_text = st.pin_archive.active_group.clone();
            st.waypoint_ui.cursor = st.waypoint_ui.set_rename_text.chars().count();
            st.waypoint_ui.cursor_blink_at = Some(Instant::now());
            st.waypoint_ui.filter_focus = false;
            st.waypoint_ui.select_all = false;
        }
        return Flow::Cancel;
    }
    if st.waypoint_ui.set_rename_editing {
        let field_rect = super::layout::set_rename_field_rect(&l);
        if hit(field_rect, mouse) {
            return Flow::Cancel;
        }
        st.waypoint_ui.set_rename_editing = false;
        st.waypoint_ui.select_all = false;
    }
    if hit(l.delete_set, mouse) && st.pin_archive.groups.len() > 1 {
        if !st.waypoint_ui.set_delete_armed {
            st.waypoint_ui.set_delete_armed = true;
            let msg = translate(
                host,
                "wayfinder.msg.delete_set_confirm",
                "Click - again to remove group",
            );
            st.waypoint_ui.set_message(msg);
        } else {
            let cur = st.pin_archive.active_group.clone();
            st.pin_archive.groups.retain(|s| s.title != cur);
            st.pin_archive.active_group = st
                .pin_archive
                .groups
                .first()
                .map(|s| s.title.clone())
                .unwrap_or_else(|| translate(host, "wayfinder.ui.default_set", "Default"));
            st.waypoint_ui.selected = None;
            st.waypoint_ui.editing = None;
            st.waypoint_ui.delete_armed = None;
            st.waypoint_ui.set_delete_armed = false;
            st.waypoint_ui.select_all = false;
            st.waypoint_ui.cursor = 0;
            st.mark_pins_dirty();
            st.save_pins(host, true);
            let msg = crate::i18n::tr_args(
                host,
                "wayfinder.msg.set_deleted",
                "Removed group {0}",
                &[&cur],
            );
            st.waypoint_ui.set_message(msg);
        }
        return Flow::Cancel;
    }
    st.waypoint_ui.set_delete_armed = false;

    if !st.waypoint_ui.filter.is_empty() && hit(l.filter_clear_btn, mouse) {
        st.waypoint_ui.filter.clear();
        st.waypoint_ui.cursor = 0;
        st.waypoint_ui.select_all = false;
        st.waypoint_ui.scroll = 0.0;
        st.waypoint_ui.cursor_blink_at = Some(Instant::now());
        return Flow::Cancel;
    }
    if hit(l.filter, mouse) {
        st.waypoint_ui.set_rename_editing = false;
        st.waypoint_ui.filter_focus = true;
        st.waypoint_ui.cursor = st.waypoint_ui.filter.chars().count();
        st.waypoint_ui.cursor_blink_at = Some(Instant::now());
        st.waypoint_ui.select_all = false;
        return Flow::Cancel;
    }
    if hit(l.sort_btn, mouse) {
        st.waypoint_ui.sort_mode = (st.waypoint_ui.sort_mode + 1) % 4;
        st.waypoint_ui.select_all = false;
        return Flow::Cancel;
    }
    if hit(l.btn_new, mouse) {
        let set_name = st.pin_archive.active_group.clone();
        let (x, y, z) = st
            .capture
            .player
            .map(|p| {
                (
                    p.pos[0].floor() as i32,
                    p.pos[1].floor() as i32,
                    p.pos[2].floor() as i32,
                )
            })
            .unwrap_or((0, 64, 0));
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        st.waypoint_ui.selected = None;
        st.waypoint_ui.delete_armed = None;
        st.waypoint_ui.editing = Some(WaypointEdit::new_for_creation(
            set_name,
            x,
            y,
            z,
            pick_swatch(seed),
        ));
        st.waypoint_ui.filter_focus = false;
        st.waypoint_ui.select_all = false;
        st.waypoint_ui.cursor = 0;
        st.waypoint_ui.cursor_blink_at = Some(Instant::now());
        return Flow::Cancel;
    }
    if hit(l.btn_settings, mouse) {
        st.pending = Pending::CloseThenModSettings;
        return Flow::Cancel;
    }
    if hit(l.btn_back, mouse) {
        leave_waypoints_screen(st);
        return Flow::Cancel;
    }
    if hit(l.btn_share, mouse) {
        share_requested(host, st);
        return Flow::Cancel;
    }
    if hit(l.btn_delete, mouse) {
        delete_requested(host, st);
        return Flow::Cancel;
    }
    if hit(l.btn_teleport, mouse) {
        teleport_requested(host, st);
        return Flow::Cancel;
    }

    // List rows.
    if hit(l.list, mouse) {
        st.waypoint_ui.filter_focus = false;
        st.waypoint_ui.select_all = false;
        let indices = filtered_indices(st);
        let row = ((mouse[1] - l.list[1] + st.waypoint_ui.scroll * ROW_H) / ROW_H).floor() as isize;
        if row >= 0 && (row as usize) < indices.len() {
            let actual = indices[row as usize];
            let set_name = st.pin_archive.active_group.clone();
            if let Some(wp) = st
                .pin_archive
                .find_group(&set_name)
                .and_then(|s| s.pins.get(actual))
                .cloned()
            {
                let edit = WaypointEdit::from_wp(set_name, Some(actual), wp);
                st.waypoint_ui.cursor = edit.field_text(edit.field).chars().count();
                st.waypoint_ui.cursor_blink_at = Some(Instant::now());
                st.waypoint_ui.selected = Some(actual);
                st.waypoint_ui.editing = Some(edit);
                st.waypoint_ui.delete_armed = None;
            }
        }
        return Flow::Cancel;
    }

    // Right panel editor controls.
    if st.waypoint_ui.editing.is_some() {
        let rects = model_edit_rects(&l);
        if hit(rects.tilde_btn, mouse) {
            if let Some(edit) = st.waypoint_ui.editing.as_mut() {
                if edit.y_text.trim() == "~" {
                    edit.y_text = edit.wp.pos[1].to_string();
                } else {
                    edit.y_text = "~".to_owned();
                }
                if edit.field == 3 {
                    st.waypoint_ui.cursor = edit.y_text.chars().count();
                }
            }
            st.waypoint_ui.filter_focus = false;
            st.waypoint_ui.select_all = false;
            st.waypoint_ui.cursor_blink_at = Some(Instant::now());
            return Flow::Cancel;
        }
        for (rect, idx) in &rects.fields {
            let hit_rect = if *idx == 3 { rects.y_field } else { *rect };
            if hit(hit_rect, mouse) {
                if let Some(edit) = st.waypoint_ui.editing.as_mut() {
                    edit.field = *idx;
                    st.waypoint_ui.cursor = edit.field_text(*idx).chars().count();
                }
                st.waypoint_ui.filter_focus = false;
                st.waypoint_ui.select_all = false;
                st.waypoint_ui.cursor_blink_at = Some(Instant::now());
                return Flow::Cancel;
            }
        }
        for (idx, &sw_rect) in rects.color_swatches.iter().enumerate() {
            if hit(sw_rect, mouse) {
                if let Some(edit) = st.waypoint_ui.editing.as_mut() {
                    edit.wp.tint = PIN_SWATCHES[idx];
                }
                st.waypoint_ui.filter_focus = false;
                return Flow::Cancel;
            }
        }
        if hit(rects.visibility, mouse) {
            if let Some(edit) = st.waypoint_ui.editing.as_mut()
                && !edit.wp.kind.is_grave()
            {
                edit.wp.anchor = match edit.wp.anchor {
                    PinAnchor::Local => PinAnchor::World,
                    PinAnchor::World => PinAnchor::Local,
                };
            }
            st.waypoint_ui.filter_focus = false;
            return Flow::Cancel;
        }
        if hit(rects.disabled, mouse) {
            if let Some(edit) = st.waypoint_ui.editing.as_mut() {
                edit.wp.muted = !edit.wp.muted;
            }
            st.waypoint_ui.filter_focus = false;
            return Flow::Cancel;
        }
        if hit(rects.rotate, mouse) {
            if let Some(edit) = st.waypoint_ui.editing.as_mut() {
                edit.wp.turn_on_arrival = !edit.wp.turn_on_arrival;
            }
            st.waypoint_ui.filter_focus = false;
            return Flow::Cancel;
        }
        let has_error = st
            .waypoint_ui
            .editing
            .as_ref()
            .is_some_and(|e| e.error.is_some());
        let (save_btn, cancel_btn, delete_btn) = edit_action_rects(&l, has_error);
        if hit(save_btn, mouse) {
            save_edit(host, st);
            return Flow::Cancel;
        }
        if hit(cancel_btn, mouse) {
            st.waypoint_ui.editing = None;
            st.waypoint_ui.delete_armed = None;
            st.waypoint_ui.filter_focus = false;
            st.waypoint_ui.select_all = false;
            st.waypoint_ui.cursor = 0;
            return Flow::Cancel;
        }
        let has_index = st
            .waypoint_ui
            .editing
            .as_ref()
            .and_then(|e| e.index)
            .is_some();
        if has_index && hit(delete_btn, mouse) {
            delete_requested(host, st);
            return Flow::Cancel;
        }
    } else if let Some(selected) = st.waypoint_ui.selected {
        let compact = l.card[3] < 280.0;
        let (d_edit, d_tp, d_share) = details_action_rects(&l, compact);
        if hit(d_edit, mouse) {
            let set_name = st.pin_archive.active_group.clone();
            if let Some(wp) = st
                .pin_archive
                .find_group(&set_name)
                .and_then(|s| s.pins.get(selected))
                .cloned()
            {
                let edit = WaypointEdit::from_wp(set_name, Some(selected), wp);
                st.waypoint_ui.cursor = edit.field_text(edit.field).chars().count();
                st.waypoint_ui.cursor_blink_at = Some(Instant::now());
                st.waypoint_ui.editing = Some(edit);
                st.waypoint_ui.filter_focus = false;
            }
            return Flow::Cancel;
        }
        if hit(d_tp, mouse) {
            teleport_requested(host, st);
            return Flow::Cancel;
        }
        if hit(d_share, mouse) {
            share_requested(host, st);
            return Flow::Cancel;
        }
    }
    Flow::Cancel
}

fn save_edit(host: &dyn ClientHost, st: &mut AtlasState) {
    let Some(edit) = st.waypoint_ui.editing.clone() else {
        return;
    };
    let mut working = edit.clone();
    if let Err(err) = working.apply_texts() {
        if let Some(edit) = st.waypoint_ui.editing.as_mut() {
            edit.error = Some(err.to_owned());
        }
        return;
    }
    let mut wp = working.wp;
    if wp.label.trim().is_empty() {
        let xs = wp.pos[0].to_string();
        let ys = wp.pos[1].to_string();
        let zs = wp.pos[2].to_string();
        wp.label = crate::i18n::tr_args(
            host,
            "wayfinder.ui.waypoint_default_name",
            "Pin {0} {1} {2}",
            &[&xs, &ys, &zs],
        );
    }
    if wp.glyph.trim().is_empty() {
        wp.glyph = derive_glyph(&wp.label);
    } else {
        wp.glyph = wp.glyph.chars().take(3).collect();
    }
    let set_name = edit.set;
    if st.pin_archive.find_group(&set_name).is_none() {
        st.pin_archive.groups.push(PinGroup::new(&set_name));
    }
    let mut new_index = None;
    if let Some(set) = st.pin_archive.find_group_mut(&set_name) {
        match edit.index {
            Some(index) if index < set.pins.len() => {
                set.pins[index] = wp;
                new_index = Some(index);
            }
            _ => {
                set.pins.push(wp);
                new_index = set.pins.len().checked_sub(1);
            }
        }
    }
    st.waypoint_ui.editing = None;
    st.waypoint_ui.selected = new_index;
    st.waypoint_ui.delete_armed = None;
    st.waypoint_ui.select_all = false;
    st.waypoint_ui.cursor = 0;
    st.mark_pins_dirty();
    st.save_pins(host, true);
    let msg = translate(host, "wayfinder.msg.waypoint_saved", "Pin saved");
    st.waypoint_ui.set_message(msg);
}

fn delete_requested(host: &dyn ClientHost, st: &mut AtlasState) {
    let target = if let Some(edit) = st.waypoint_ui.editing.as_ref() {
        edit.index.map(|i| (edit.set.clone(), i))
    } else {
        st.waypoint_ui
            .selected
            .map(|i| (st.pin_archive.active_group.clone(), i))
    };
    let Some((set_name, index)) = target else {
        if st.waypoint_ui.editing.is_some() {
            st.waypoint_ui.editing = None;
        }
        return;
    };
    let key = (set_name.clone(), index);
    if st.waypoint_ui.delete_armed.as_ref() != Some(&key) {
        st.waypoint_ui.delete_armed = Some(key);
        let msg = translate(
            host,
            "wayfinder.msg.delete_confirm",
            "Click Remove again to confirm",
        );
        st.waypoint_ui.set_message(msg);
        return;
    }
    if let Some(set) = st.pin_archive.find_group_mut(&set_name)
        && index < set.pins.len()
    {
        let removed = set.pins.remove(index);
        let label = removed.display_text().to_owned();
        let msg = crate::i18n::tr_args(host, "wayfinder.msg.deleted", "Removed \"{0}\"", &[&label]);
        st.waypoint_ui.set_message(msg);
    }
    st.waypoint_ui.editing = None;
    st.waypoint_ui.selected = None;
    st.waypoint_ui.delete_armed = None;
    st.waypoint_ui.cursor = 0;
    st.mark_pins_dirty();
    st.save_pins(host, true);
}

fn share_requested(host: &dyn ClientHost, st: &mut AtlasState) {
    let wp = if let Some(edit) = st.waypoint_ui.editing.clone() {
        let mut working = edit.clone();
        if let Err(err) = working.apply_texts() {
            if let Some(cur) = st.waypoint_ui.editing.as_mut() {
                cur.error = Some(err.to_owned());
            }
            return;
        }
        Some(working.wp)
    } else if let Some(selected) = st.waypoint_ui.selected {
        st.pin_archive
            .find_group(&st.pin_archive.active_group)
            .and_then(|s| s.pins.get(selected))
            .cloned()
    } else {
        None
    };
    let Some(wp) = wp else {
        return;
    };
    let message = encode_share_link(&wp, &st.dimension);
    st.pending = Pending::SendChat(message);
    let msg = translate(
        host,
        "wayfinder.msg.shared_in_chat",
        "Pin link posted to chat",
    );
    st.waypoint_ui.set_message(msg);
}

fn teleport_requested(host: &dyn ClientHost, st: &mut AtlasState) {
    let wp = if let Some(edit) = st.waypoint_ui.editing.clone() {
        let mut working = edit.clone();
        if let Err(err) = working.apply_texts() {
            if let Some(cur) = st.waypoint_ui.editing.as_mut() {
                cur.error = Some(err.to_owned());
            }
            return;
        }
        Some(working.wp)
    } else if let Some(selected) = st.waypoint_ui.selected {
        st.pin_archive
            .find_group(&st.pin_archive.active_group)
            .and_then(|s| s.pins.get(selected))
            .cloned()
    } else {
        None
    };
    let Some(wp) = wp else {
        return;
    };
    let cmd = st.teleport_command_for_pin(&wp);
    st.pending = Pending::SendChat(cmd);
    let ys = if wp.use_level {
        wp.pos[1].to_string()
    } else {
        "~".to_owned()
    };
    let (xs, zs) = (wp.pos[0].to_string(), wp.pos[2].to_string());
    let msg = crate::i18n::tr_args(
        host,
        "wayfinder.msg.teleporting",
        "Teleporting to {0} {1} {2}",
        &[&xs, &ys, &zs],
    );
    st.waypoint_ui.set_message(msg);
}

pub fn mouse_released(
    _host: &dyn ClientHost,
    _st: &mut AtlasState,
    _mouse: [f32; 2],
    _button: i32,
    _modifiers: u32,
) -> Flow {
    Flow::Continue
}

pub fn mouse_dragged(
    _host: &dyn ClientHost,
    _st: &mut AtlasState,
    _delta: [f32; 2],
    _button: i32,
    _modifiers: u32,
) -> Flow {
    Flow::Continue
}

pub fn mouse_scrolled(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    scroll: [f64; 2],
    mouse: [f32; 2],
    _modifiers: u32,
) -> Flow {
    let [gw, gh] = gui_size(host);
    let l = layout(gw as f32, gh as f32);
    if hit(l.list, mouse) {
        let rows_visible = ((l.list[3] - 2.0) / ROW_H).floor().max(1.0) as usize;
        let max_scroll = filtered_indices(st).len().saturating_sub(rows_visible) as f32;
        st.waypoint_ui.scroll =
            (st.waypoint_ui.scroll - scroll[1] as f32 * 1.5).clamp(0.0, max_scroll.max(0.0));
        return Flow::Cancel;
    }
    Flow::Continue
}

fn field_max_and_filter(field: usize) -> (usize, fn(char) -> bool) {
    match field {
        0 => (64, |c| !c.is_control()),
        1 => (3, |c| !c.is_control()),
        2 | 4 => (9, |c| c.is_ascii_digit() || c == '-'),
        3 => (9, |c| c.is_ascii_digit() || c == '-' || c == '~'),
        _ => (6, |c| c.is_ascii_digit() || c == '-'),
    }
}

pub fn key_pressed(
    host: &dyn ClientHost,
    st: &mut AtlasState,
    key: &str,
    repeat: bool,
    modifiers: u32,
) -> Flow {
    let ctrl = modifiers & 2 != 0;
    let shift = modifiers & 1 != 0;
    if key == "key.keyboard.escape" {
        if st.waypoint_ui.set_rename_editing {
            st.waypoint_ui.set_rename_editing = false;
            st.waypoint_ui.select_all = false;
            return Flow::Cancel;
        }
        if st.waypoint_ui.filter_focus {
            st.waypoint_ui.filter_focus = false;
            st.waypoint_ui.select_all = false;
            return Flow::Cancel;
        }
        if st.waypoint_ui.editing.is_some() {
            st.waypoint_ui.editing = None;
            st.waypoint_ui.delete_armed = None;
            st.waypoint_ui.select_all = false;
            st.waypoint_ui.cursor = 0;
            return Flow::Cancel;
        }
        leave_waypoints_screen(st);
        return Flow::Cancel;
    }
    // Focus priority: set_rename_editing -> filter_focus -> editing.
    if st.waypoint_ui.set_rename_editing {
        if matches!(key, "key.keyboard.enter" | "key.keyboard.keypad.enter") {
            commit_set_rename(host, st);
        } else {
            handle_text_field_key(
                host,
                &mut st.waypoint_ui.set_rename_text,
                &mut st.waypoint_ui.select_all,
                &mut st.waypoint_ui.cursor,
                &mut st.waypoint_ui.cursor_blink_at,
                key,
                ctrl,
                32,
                |c| !c.is_control(),
            );
        }
        return Flow::Cancel;
    }
    if st.waypoint_ui.filter_focus {
        handle_text_field_key(
            host,
            &mut st.waypoint_ui.filter,
            &mut st.waypoint_ui.select_all,
            &mut st.waypoint_ui.cursor,
            &mut st.waypoint_ui.cursor_blink_at,
            key,
            ctrl,
            48,
            |c| !c.is_control(),
        );
        return Flow::Cancel;
    }
    if st.waypoint_ui.editing.is_some() {
        match key {
            "key.keyboard.tab" => {
                if let Some(edit) = st.waypoint_ui.editing.as_mut() {
                    edit.field = if shift {
                        (edit.field + TEXT_FIELDS - 1) % TEXT_FIELDS
                    } else {
                        (edit.field + 1) % TEXT_FIELDS
                    };
                    st.waypoint_ui.cursor = edit.field_text(edit.field).chars().count();
                }
                st.waypoint_ui.select_all = false;
                st.waypoint_ui.cursor_blink_at = Some(Instant::now());
                return Flow::Cancel;
            }
            "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                save_edit(host, st);
                return Flow::Cancel;
            }
            _ => {
                if let Some(edit) = st.waypoint_ui.editing.as_mut() {
                    let field = edit.field;
                    let (max_chars, allow) = field_max_and_filter(field);
                    handle_text_field_key(
                        host,
                        edit.field_text_mut(field),
                        &mut st.waypoint_ui.select_all,
                        &mut st.waypoint_ui.cursor,
                        &mut st.waypoint_ui.cursor_blink_at,
                        key,
                        ctrl,
                        max_chars,
                        allow,
                    );
                    if field == 0 && edit.sync_glyph {
                        edit.wp.glyph = derive_glyph(&edit.wp.label);
                        if edit.wp.label.is_empty() {
                            edit.wp.glyph.clear();
                        }
                    }
                }
                return Flow::Cancel;
            }
        }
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
        st.waypoint_ui.reset_transient();
        st.screen_mode = ScreenMode::Map;
        return Flow::Cancel;
    }
    Flow::Continue
}

pub fn char_typed(host: &dyn ClientHost, st: &mut AtlasState, c: char, _modifiers: u32) -> Flow {
    // A key that opened the editor (e.g. B on the chart) still delivers its synthesized
    // characters. Swallow the first one and every repeat while the key stays held.
    let key_down = host.is_down(crate::MOD_ID, crate::keys::ACT_DROP_PIN);
    let (next_swallow, swallow) = swallow_char(st.waypoint_ui.swallow_chars, key_down);
    st.waypoint_ui.swallow_chars = next_swallow;
    if swallow {
        return Flow::Cancel;
    }
    // Focus priority: set_rename_editing -> filter_focus -> editing.
    if st.waypoint_ui.set_rename_editing {
        push_text_field_char(
            &mut st.waypoint_ui.set_rename_text,
            &mut st.waypoint_ui.select_all,
            &mut st.waypoint_ui.cursor,
            &mut st.waypoint_ui.cursor_blink_at,
            c,
            32,
            |ch| !ch.is_control(),
        );
        return Flow::Cancel;
    }
    if st.waypoint_ui.filter_focus {
        push_text_field_char(
            &mut st.waypoint_ui.filter,
            &mut st.waypoint_ui.select_all,
            &mut st.waypoint_ui.cursor,
            &mut st.waypoint_ui.cursor_blink_at,
            c,
            48,
            |ch| !ch.is_control(),
        );
        return Flow::Cancel;
    }
    if let Some(edit) = st.waypoint_ui.editing.as_mut() {
        let field = edit.field;
        if field == 3 {
            if c == '~' {
                edit.y_text = "~".to_owned();
                st.waypoint_ui.cursor = 1;
                st.waypoint_ui.select_all = false;
                st.waypoint_ui.cursor_blink_at = Some(Instant::now());
            } else if c.is_ascii_digit() || c == '-' {
                if st.waypoint_ui.select_all || edit.y_text == "~" {
                    edit.y_text.clear();
                    st.waypoint_ui.cursor = 0;
                    st.waypoint_ui.select_all = false;
                }
                push_text_field_char(
                    &mut edit.y_text,
                    &mut st.waypoint_ui.select_all,
                    &mut st.waypoint_ui.cursor,
                    &mut st.waypoint_ui.cursor_blink_at,
                    c,
                    9,
                    |ch| ch.is_ascii_digit() || ch == '-',
                );
            }
            return Flow::Cancel;
        }
        let (max_chars, allow) = field_max_and_filter(field);
        if push_text_field_char(
            edit.field_text_mut(field),
            &mut st.waypoint_ui.select_all,
            &mut st.waypoint_ui.cursor,
            &mut st.waypoint_ui.cursor_blink_at,
            c,
            max_chars,
            allow,
        ) {
            if field == 0 && edit.sync_glyph {
                edit.wp.glyph = edit
                    .wp
                    .label
                    .chars()
                    .find(|ch| ch.is_alphanumeric())
                    .map(|ch| ch.to_uppercase().collect::<String>())
                    .unwrap_or_default();
            } else if field == 1 {
                edit.sync_glyph = false;
            }
        }
        return Flow::Cancel;
    }
    Flow::Continue
}

/// State machine for swallowing characters synthesized by the key that opened the editor:
/// 0 = off, 1 = armed (no character seen yet), 2 = at least one character swallowed.
/// Returns `(new_state, swallow_this_char)`.
fn swallow_char(state: u8, key_down: bool) -> (u8, bool) {
    match state {
        0 => (0, false),
        1 => (2, true),
        _ => {
            if key_down {
                (2, true)
            } else {
                (0, false)
            }
        }
    }
}


fn commit_set_rename(host: &dyn ClientHost, st: &mut AtlasState) {
    st.waypoint_ui.set_rename_editing = false;
    st.waypoint_ui.select_all = false;
    let name = st.waypoint_ui.set_rename_text.trim().to_owned();
    if name.is_empty() || name == st.pin_archive.active_group {
        return;
    }
    if st.pin_archive.find_group(&name).is_some() {
        let msg = translate(host, "wayfinder.msg.set_exists", "Group name already exists");
        st.waypoint_ui.set_message(msg);
        return;
    }
    let cur = st.pin_archive.active_group.clone();
    if let Some(set) = st.pin_archive.find_group_mut(&cur) {
        set.title = name.clone();
        st.pin_archive.active_group = name.clone();
        if let Some(edit) = st.waypoint_ui.editing.as_mut()
            && edit.set == cur
        {
            edit.set = name.clone();
        }
        if let Some((ref mut armed_set, _)) = st.waypoint_ui.delete_armed
            && *armed_set == cur
        {
            *armed_set = name.clone();
        }
        st.mark_pins_dirty();
        st.save_pins(host, true);
        let msg = crate::i18n::tr_args(
            host,
            "wayfinder.msg.set_renamed",
            "Renamed group to {0}",
            &[&name],
        );
        st.waypoint_ui.set_message(msg);
    }
}

#[cfg(test)]
mod tests {
    use super::swallow_char;

    #[test]
    fn key_synthesized_chars_are_swallowed_until_release() {
        // Initial char arrives while the key is still held.
        assert_eq!(swallow_char(1, true), (2, true));
        assert_eq!(swallow_char(2, true), (2, true));
        // After release the next real character goes through.
        assert_eq!(swallow_char(2, false), (0, false));
        assert_eq!(swallow_char(0, false), (0, false));
        // Fast tap: the synthesized char arrives after release and is still swallowed once.
        assert_eq!(swallow_char(1, false), (2, true));
        assert_eq!(swallow_char(2, false), (0, false));
    }
}
