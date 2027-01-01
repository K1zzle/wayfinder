//! Pin archive persistence, cross-dimension scaling, grave recording, cleanup, and chat sharing.

use std::time::{Duration, Instant};

use mod_api::ClientHost;

use crate::identity;
use crate::model::selection::{DEFAULT_MAP_ID, DimensionConfig};
use crate::model::waypoint::{Pin, PinAnchor, PinArchive, PinGroup, PinKind, decode_share_link};
use crate::store;

use super::{AtlasState, PendingSharedPin, now_millis};

const GRAVE_GRACE_MS: u64 = 5_000;
const REACH_RADIUS: f64 = 4.0;
const MAX_PINS_PER_GROUP: usize = 1000;

impl AtlasState {
    pub fn ensure_pins(&mut self, host: &dyn ClientHost) {
        let Some(source) = &self.source else {
            return;
        };
        let subworld = self.dim_config.map_id().to_owned();
        let key = (
            source.folder.clone(),
            subworld.clone(),
            self.dim_folder.clone(),
        );
        if self.pin_key.as_ref() == Some(&key) {
            return;
        }
        self.save_pins(host, true);
        let path = identity::pins_path(&key.0, &key.1, &key.2);
        let archive: PinArchive = match store::read_json(host, &path) {
            Some(f) => f,
            None => {
                if let Some(bytes) = store::read_bytes(host, &path) {
                    let backup_path = store::unique_backup_path(host, &path);
                    if store::write_bytes(host, &backup_path, &bytes).is_ok() {
                        let msg = crate::i18n::tr_args(
                            host,
                            "wayfinder.msg.pins_corrupt_backup",
                            "Unreadable pins file backed up to {0}",
                            &[&backup_path],
                        );
                        self.set_error(msg);
                    }
                }
                PinArchive::default()
            }
        };
        self.pin_archive = archive;
        self.pin_key = Some(key);
        self.pins_dirty = false;
        self.bump_pins_rev();
        self.waypoint_ui.selected = None;
        self.waypoint_ui.editing = None;
    }

    pub fn save_pins(&mut self, host: &dyn ClientHost, force: bool) {
        if !self.pins_dirty {
            return;
        }
        if !force
            && let Some(at) = self.last_pin_save
            && at.elapsed().as_secs() < 2
        {
            return;
        }
        let Some((folder, subworld, dim)) = self.pin_key.clone() else {
            return;
        };
        let path = identity::pins_path(&folder, &subworld, &dim);
        let mut to_save = self.pin_archive.clone();
        to_save.version = 2;
        for group in &mut to_save.groups {
            group.pins.retain(|p| p.kind != PinKind::Ephemeral);
        }
        let ok = store::write_json(host, &path, &to_save);
        self.last_pin_save = Some(Instant::now());
        if ok {
            self.pins_dirty = false;
        }
    }

    pub fn refresh_paired_pins(&mut self, host: &dyn ClientHost) {
        let Some(source) = &self.source else {
            self.paired_pins = PinArchive::default();
            self.paired_dim_tag = None;
            self.paired_dimension.clear();
            return;
        };
        let (paired_dim, ratio) = match self.dimension.as_str() {
            "minecraft:the_nether" => ("minecraft:overworld", 1.0 / 8.0),
            "minecraft:overworld" => ("minecraft:the_nether", 8.0),
            _ => {
                self.paired_pins = PinArchive::default();
                self.paired_dim_tag = None;
                self.paired_dim_scale_ratio = 1.0;
                self.paired_dimension.clear();
                return;
            }
        };
        let paired_folder = identity::dimension_folder(paired_dim);
        let dim_cfg = store::read_json::<DimensionConfig>(
            host,
            &identity::dimension_config_path(&source.folder, &paired_folder),
        );
        let subworld = dim_cfg
            .as_ref()
            .and_then(|c| c.selected.as_deref())
            .unwrap_or(DEFAULT_MAP_ID);
        let path = identity::pins_path(&source.folder, subworld, &paired_folder);
        self.paired_pins = store::read_json(host, &path).unwrap_or_default();
        self.paired_dim_scale_ratio = ratio;
        self.paired_dim_tag = Some(identity::dimension_short_tag(paired_dim));
        self.paired_dimension = paired_dim.to_owned();
        self.bump_pins_rev();
    }

    pub fn scaled_pins_iter(&self) -> impl Iterator<Item = (f64, f64, &Pin, Option<&'static str>)> + '_ {
        self.scaled_pins_iter_inner(true)
    }

    pub fn scaled_pins_for_map_iter(
        &self,
    ) -> impl Iterator<Item = (f64, f64, &Pin, Option<&'static str>)> + '_ {
        self.scaled_pins_iter_inner(false)
    }

    fn scaled_pins_iter_inner(
        &self,
        cull_distance: bool,
    ) -> impl Iterator<Item = (f64, f64, &Pin, Option<&'static str>)> + '_ {
        let merge_groups = self.settings.merge_pin_groups;
        let include_muted = self.settings.include_muted_pins;
        let active_title = self.pin_archive.active_group.as_str();
        let live = self
            .pin_archive
            .groups
            .iter()
            .filter(move |g| merge_groups || g.title == active_title)
            .flat_map(|g| g.pins.iter())
            .filter(move |p| include_muted || !p.muted)
            .filter(move |p| !cull_distance || self.pin_render_visible(p))
            .map(|p| (p.pos[0] as f64 + 0.5, p.pos[2] as f64 + 0.5, p, None));
        let scaled = self.settings.pair_nether_scale && self.paired_dim_tag.is_some();
        let ratio = self.paired_dim_scale_ratio;
        let paired_tag = self.paired_dim_tag;
        let paired_active = self.paired_pins.active_group.as_str();
        let player = self.capture.player.map(|p| p.pos);
        let world_range = self.settings.pin_world_range;
        let paired = self
            .paired_pins
            .groups
            .iter()
            .filter(move |g| scaled && (merge_groups || g.title == paired_active))
            .flat_map(|g| g.pins.iter())
            .filter(move |p| include_muted || !p.muted)
            .filter_map(move |p| {
                let wx = (p.pos[0] as f64 + 0.5) * ratio;
                let wz = (p.pos[2] as f64 + 0.5) * ratio;
                if cull_distance
                    && !p.goal
                    && p.anchor == PinAnchor::Local
                    && let Some(player) = player
                {
                    let dx = wx - player[0];
                    let dz = wz - player[2];
                    if (dx * dx + dz * dz).sqrt() as f32 > world_range {
                        return None;
                    }
                }
                Some((wx, wz, p, paired_tag))
            });
        live.chain(paired)
    }

    pub fn side_panel_pins(&self) -> Vec<(f64, f64, &Pin, Option<&'static str>)> {
        if self.is_viewing_live_dimension() {
            return self.scaled_pins_for_map_iter().collect();
        }
        let merge_groups = self.settings.merge_pin_groups;
        let include_muted = self.settings.include_muted_pins;
        let active_title = self.viewed_pins.active_group.as_str();
        self.viewed_pins
            .groups
            .iter()
            .filter(move |g| merge_groups || g.title == active_title)
            .flat_map(|g| g.pins.iter())
            .filter(move |p| include_muted || !p.muted)
            .map(|p| (p.pos[0] as f64 + 0.5, p.pos[2] as f64 + 0.5, p, None))
            .collect()
    }

    pub fn mark_pins_dirty(&mut self) {
        self.pins_dirty = true;
        self.bump_pins_rev();
    }

    pub fn record_grave_pin(&mut self, host: &dyn ClientHost, pos: [i32; 3]) {
        if self.source.is_none() {
            return;
        }
        let mut removed_any = false;
        for group in &mut self.pin_archive.groups {
            let mut kept = Vec::with_capacity(group.pins.len());
            for mut pin in group.pins.drain(..) {
                if pin.kind == PinKind::Grave {
                    if self.settings.archive_old_graves {
                        pin.kind = PinKind::ExpiredGrave;
                        pin.label =
                            crate::i18n::tr(host, "wayfinder.ui.expired_grave", "Expired grave");
                        pin.glyph = "G".to_owned();
                        pin.goal = true;
                        kept.push(pin);
                    } else {
                        removed_any = true;
                    }
                } else {
                    kept.push(pin);
                }
            }
            group.pins = kept;
        }
        if removed_any {
            self.waypoint_ui.selected = None;
            self.waypoint_ui.editing = None;
            self.waypoint_ui.delete_armed = None;
        }
        let mut pin = Pin::grave(pos[0], pos[1], pos[2], now_millis());
        pin.label = crate::i18n::tr(host, "wayfinder.ui.grave_marker", "Grave marker");
        self.pin_archive.active_group_mut().pins.push(pin);
        self.mark_pins_dirty();
        self.save_pins(host, true);
    }

    pub fn pin_render_visible(&self, pin: &Pin) -> bool {
        if pin.goal || pin.anchor != PinAnchor::Local {
            return true;
        }
        let Some(player) = self.capture.player else {
            return true;
        };
        let dx = (pin.pos[0] as f64 + 0.5) - player.pos[0];
        let dz = (pin.pos[2] as f64 + 0.5) - player.pos[2];
        let dist = (dx * dx + dz * dz).sqrt() as f32;
        dist <= self.settings.pin_world_range
    }

    pub fn pins_for_render_iter(&self) -> impl Iterator<Item = &Pin> + '_ {
        let merge_groups = self.settings.merge_pin_groups;
        let include_muted = self.settings.include_muted_pins;
        let active_title = self.pin_archive.active_group.as_str();
        self.pin_archive
            .groups
            .iter()
            .filter(move |g| merge_groups || g.title == active_title)
            .flat_map(|g| g.pins.iter())
            .filter(move |p| include_muted || !p.muted)
            .filter(move |p| self.pin_render_visible(p))
    }

    /// Processes an incoming chat message containing a v2 pin share link (`wayfinder-wp2?`).
    pub fn on_chat_received(&mut self, host: &mut dyn ClientHost, line: &str) {
        if self.source.is_none() || self.settings.share_policy == 0 {
            return;
        }
        let clean: String = {
            let mut out = String::with_capacity(line.len());
            let mut chars = line.chars();
            while let Some(c) = chars.next() {
                if c == '§' {
                    let _ = chars.next();
                } else {
                    out.push(c);
                }
            }
            out
        };
        let Some((mut pin, target_dim)) = decode_share_link(&clean) else {
            return;
        };
        if pin.label.is_empty() {
            pin.label = crate::i18n::tr(host, "wayfinder.ui.default_pin", "Marker");
        }
        let target_dim_folder = target_dim.as_deref().map(identity::dimension_folder);
        let dim_folder = target_dim_folder.unwrap_or_else(|| self.dim_folder.clone());
        pin.created = now_millis();

        let dup_pending = self.pending_chat_pins.iter().any(|p| {
            p.dim_folder == dim_folder && p.pin.pos == pin.pos && p.pin.label == pin.label
        });
        if dup_pending {
            return;
        }
        if dim_folder == self.dim_folder {
            let dup_local = self
                .pin_archive
                .groups
                .iter()
                .flat_map(|g| g.pins.iter())
                .any(|w| w.pos == pin.pos && w.label == pin.label);
            if dup_local {
                return;
            }
        }

        const RATE_WINDOW: Duration = Duration::from_secs(10);
        const RATE_LIMIT: u32 = 5;
        let now = Instant::now();
        let active_window = self
            .chat_wp_window
            .map(|at| now.duration_since(at) < RATE_WINDOW)
            .unwrap_or(false);
        if active_window {
            if self.chat_wp_window_count >= RATE_LIMIT {
                let msg = crate::i18n::tr(
                    host,
                    "wayfinder.msg.rate_limit",
                    "Shared pin skipped: too many messages received",
                );
                self.waypoint_ui.set_message(msg);
                return;
            }
            self.chat_wp_window_count += 1;
        } else {
            self.chat_wp_window = Some(now);
            self.chat_wp_window_count = 1;
        }

        if self.settings.share_policy >= 2 {
            self.store_received_pin(host, &dim_folder, pin);
        } else {
            const MAX_PENDING: usize = 8;
            if self.pending_chat_pins.len() >= MAX_PENDING {
                self.pending_chat_pins.remove(0);
            }
            let title = pin.display_text().to_owned();
            let ys = if pin.use_level {
                pin.pos[1].to_string()
            } else {
                "~".to_owned()
            };
            let (xs, zs) = (pin.pos[0].to_string(), pin.pos[2].to_string());
            self.pending_chat_pins
                .push(PendingSharedPin { dim_folder, pin });
            let msg = crate::i18n::tr_args(
                host,
                "wayfinder.msg.shared_waiting",
                "Incoming pin: {0} ({1} {2} {3})",
                &[&title, &xs, &ys, &zs],
            );
            let _ = host.show_action_bar(mod_api::Text::literal(msg.clone()));
            self.waypoint_ui.set_message(msg);
        }
    }

    pub fn store_received_pin(&mut self, host: &dyn ClientHost, dim_folder: &str, pin: Pin) {
        let [x, y, z] = pin.pos;
        let label = pin.label.clone();
        let ys = if pin.use_level {
            y.to_string()
        } else {
            "~".to_owned()
        };
        let (xs, zs) = (x.to_string(), z.to_string());
        if dim_folder != self.dim_folder {
            let allowed_dim = self
                .available_dimensions
                .iter()
                .find(|d| identity::dimension_folder(d) == dim_folder)
                .cloned();
            let Some(dim_id) = allowed_dim else {
                let msg = crate::i18n::tr(
                    host,
                    "wayfinder.msg.invalid_dimension",
                    "Shared pin skipped: unrecognized dimension",
                );
                self.set_error(msg);
                return;
            };
            if let Some(source_folder) = self.source.as_ref().map(|s| s.folder.clone()) {
                let dim_cfg = store::read_json::<DimensionConfig>(
                    host,
                    &identity::dimension_config_path(&source_folder, dim_folder),
                );
                let subworld = dim_cfg
                    .as_ref()
                    .and_then(|c| c.selected.as_deref())
                    .unwrap_or(DEFAULT_MAP_ID);
                let path = identity::pins_path(&source_folder, subworld, dim_folder);
                let mut other: PinArchive = store::read_json(host, &path).unwrap_or_default();
                let exists = other
                    .groups
                    .iter()
                    .flat_map(|g| g.pins.iter())
                    .any(|w| w.pos == [x, y, z] && w.label == label);
                if !exists {
                    let grp = other.active_group_mut();
                    if grp.pins.len() >= MAX_PINS_PER_GROUP {
                        return;
                    }
                    grp.pins.push(pin);
                    if !store::write_json(host, &path, &other) {
                        let msg = crate::i18n::tr(
                            host,
                            "wayfinder.msg.save_failed",
                            "Failed to save pin archive",
                        );
                        self.set_error(msg);
                        return;
                    }
                    if !self.is_viewing_live_dimension() && dim_folder == self.viewed_dim_folder {
                        self.viewed_pins = other;
                    }
                    self.refresh_paired_pins(host);
                    let dim_label = identity::dimension_label_tr(host, &dim_id);
                    let msg = crate::i18n::tr_args(
                        host,
                        "wayfinder.msg.received_dim",
                        "Added pin ({0}): {1} {2} {3} {4}",
                        &[&dim_label, &label, &xs, &ys, &zs],
                    );
                    self.waypoint_ui.set_message(msg);
                }
            }
            return;
        }
        let exists = self
            .pin_archive
            .groups
            .iter()
            .flat_map(|g| g.pins.iter())
            .any(|w| w.pos == [x, y, z] && w.label == label);
        if exists {
            return;
        }
        if self
            .pin_archive
            .find_group(&self.pin_archive.active_group)
            .is_none()
        {
            self.pin_archive
                .groups
                .push(PinGroup::new(&self.pin_archive.active_group));
        }
        if self.pin_archive.active_group_mut().pins.len() >= MAX_PINS_PER_GROUP {
            return;
        }
        self.pin_archive.active_group_mut().pins.push(pin);
        self.mark_pins_dirty();
        self.save_pins(host, true);
        let msg = crate::i18n::tr_args(
            host,
            "wayfinder.msg.received",
            "Added pin: {0} {1} {2} {3}",
            &[&label, &xs, &ys, &zs],
        );
        self.waypoint_ui.set_message(msg);
    }

    pub fn accept_pending_chat_pin(&mut self, host: &dyn ClientHost, index: usize) {
        if index >= self.pending_chat_pins.len() {
            return;
        }
        let pending = self.pending_chat_pins.remove(index);
        self.store_received_pin(host, &pending.dim_folder, pending.pin);
    }

    pub fn dismiss_pending_chat_pin(&mut self, index: usize) {
        if index < self.pending_chat_pins.len() {
            self.pending_chat_pins.remove(index);
        }
    }

    pub(super) fn prune_arrived_pins(&mut self) -> (bool, bool) {
        let Some(player) = self.capture.player else {
            return (false, false);
        };
        if !player.alive {
            return (false, false);
        }
        let prune_graves = self.settings.clear_reached_graves;
        let now = now_millis();
        let respawn_ms = self.respawned_at.unwrap_or(0);
        let reach_sq = REACH_RADIUS * REACH_RADIUS;
        let mut any_dropped = false;
        let mut persistent_dropped = false;
        // Removed pin indices per group, so UI references (selection, open editor, pending
        // delete confirmation, context menu) can be remapped instead of being wiped.
        let mut removed: std::collections::HashMap<String, Vec<usize>> =
            std::collections::HashMap::new();
        for group in &mut self.pin_archive.groups {
            let old_pins = std::mem::take(&mut group.pins);
            let mut kept = Vec::with_capacity(old_pins.len());
            for (old_index, pin) in old_pins.into_iter().enumerate() {
                let removable = match pin.kind {
                    PinKind::Ephemeral => true,
                    PinKind::Grave => prune_graves,
                    PinKind::Marker | PinKind::ExpiredGrave => false,
                };
                let mut remove = false;
                if removable {
                    let origin_ms = if pin.kind == PinKind::Grave {
                        respawn_ms.max(pin.created)
                    } else {
                        pin.created
                    };
                    let past_grace = origin_ms == 0 || now.saturating_sub(origin_ms) >= GRAVE_GRACE_MS;
                    if past_grace {
                        let de = (pin.pos[0] as f64 + 0.5) - player.pos[0];
                        let dl = if pin.use_level {
                            (pin.pos[1] as f64 + 0.5) - player.pos[1]
                        } else {
                            0.0
                        };
                        let ds = (pin.pos[2] as f64 + 0.5) - player.pos[2];
                        remove = de * de + dl * dl + ds * ds < reach_sq;
                    }
                }
                if remove {
                    any_dropped = true;
                    if pin.kind != PinKind::Ephemeral {
                        persistent_dropped = true;
                    }
                    removed.entry(group.title.clone()).or_default().push(old_index);
                } else {
                    kept.push(pin);
                }
            }
            group.pins = kept;
        }
        if any_dropped {
            self.bump_pins_rev();
            let remap = |set: &str, index: usize| -> Option<usize> {
                let gone = removed.get(set).map(Vec::as_slice).unwrap_or(&[]);
                remap_pin_index(gone, index)
            };
            if let Some(selected) = self.waypoint_ui.selected {
                let active = self.pin_archive.active_group.clone();
                self.waypoint_ui.selected = remap(&active, selected);
            }
            let editing_action = self.waypoint_ui.editing.as_ref().and_then(|edit| {
                edit.index.map(|index| (edit.set.clone(), remap(&edit.set, index)))
            });
            match editing_action {
                Some((_, Some(new_index))) => {
                    if let Some(edit) = self.waypoint_ui.editing.as_mut() {
                        edit.index = Some(new_index);
                    }
                }
                Some((_, None)) => {
                    self.waypoint_ui.editing = None;
                    self.waypoint_ui.select_all = false;
                    self.waypoint_ui.cursor = 0;
                }
                None => {}
            }
            self.waypoint_ui.delete_armed = self.waypoint_ui.delete_armed.clone().and_then(
                |(set, index)| remap(&set, index).map(|new_index| (set, new_index)),
            );
            let mut close_menu = false;
            let mut new_target_index = None;
            if let Some(menu) = self.map_view.context_menu.as_ref()
                && let Some(target) = menu.waypoint_target.as_ref()
                && !target.paired
            {
                match remap(&target.set, target.index) {
                    Some(new_index) => new_target_index = Some(new_index),
                    None => close_menu = true,
                }
            }
            if close_menu {
                self.map_view.context_menu = None;
            } else if let Some(new_index) = new_target_index
                && let Some(menu) = self.map_view.context_menu.as_mut()
                && let Some(target) = menu.waypoint_target.as_mut()
            {
                target.index = new_index;
            }
        }
        (any_dropped, persistent_dropped)
    }
}

/// Maps an index into a pin list to its position after entries in `removed` were deleted.
/// Returns `None` when the referenced pin itself was removed.
fn remap_pin_index(removed: &[usize], index: usize) -> Option<usize> {
    if removed.contains(&index) {
        None
    } else {
        Some(index - removed.iter().filter(|&&r| r < index).count())
    }
}

#[cfg(test)]
mod tests {
    use super::remap_pin_index;

    #[test]
    fn remap_pin_index_shifts_and_clears() {
        assert_eq!(remap_pin_index(&[], 3), Some(3));
        assert_eq!(remap_pin_index(&[1], 3), Some(2));
        assert_eq!(remap_pin_index(&[0, 1, 2], 3), Some(0));
        assert_eq!(remap_pin_index(&[2, 5], 4), Some(3));
        assert_eq!(remap_pin_index(&[2], 2), None);
        assert_eq!(remap_pin_index(&[0], 0), None);
    }
}
