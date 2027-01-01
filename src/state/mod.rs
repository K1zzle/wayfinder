//! Runtime state shared between ticks, HUD rendering, and interactive screens.

mod frame;
mod maps;
mod teleport;
mod waypoints;

use std::collections::VecDeque;
use std::time::Instant;

use mod_api::ClientHost;

use crate::capture::Capture;
use crate::identity::{self, WorldSource};
use crate::model::selection::{
    DEFAULT_MAP_ID, DimensionConfig, MapMeta, PickStrategy, SURFACE_LAYER,
};
use crate::model::waypoint::{Pin, PinArchive};
use crate::render::bake::BakedCache;
use crate::render::far_terrain::FarTerrainCache;
use crate::render::palette::PaletteCache;
use crate::render::region_gpu::RegionGpuCache;
use crate::render::texture::DynamicTexture;
use crate::settings::Preferences;
use crate::store::{self, MapStore};
use crate::ui::{MapViewState, Pending, ScreenMode, WaypointUi};

fn default_tp_pos() -> String {
    teleport::DEFAULT_TP_POS.to_owned()
}
fn default_tp_face() -> String {
    teleport::DEFAULT_TP_FACE.to_owned()
}
fn default_tp_dim() -> String {
    teleport::DEFAULT_TP_DIM.to_owned()
}

/// Persistent mod config stored in `config.json` (outside the Options > Mods registry).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ModConfig {
    pub slime_seed: Option<i64>,
    pub chart_item_id: Option<String>,
    #[serde(default = "default_tp_pos")]
    pub tp_pos: String,
    #[serde(default = "default_tp_face")]
    pub tp_face: String,
    #[serde(default = "default_tp_dim")]
    pub tp_dim: String,
}

impl Default for ModConfig {
    fn default() -> Self {
        Self {
            slime_seed: None,
            chart_item_id: None,
            tp_pos: default_tp_pos(),
            tp_face: default_tp_face(),
            tp_dim: default_tp_dim(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FarMapKey {
    cell: [i32; 2],
    bpp_100: u64,
    rot: i32,
    opacity_100: u32,
    size: [u32; 2],
    cfg: crate::render::far_terrain::FarConfig,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FarMinimapKey {
    cell: [i32; 2],
    bpp_100: u64,
    rot: i32,
    circle: bool,
    opacity_100: u32,
    far_opacity_100: u32,
    minimap_size: u32,
    cfg: crate::render::far_terrain::FarConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilteredPinKey {
    pub filter: String,
    pub sort_mode: u8,
    pub active_group: String,
    pub pins_rev: u64,
    pub player_block: Option<[i32; 2]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidePinKey {
    pub filter: String,
    pub viewed_dim: String,
    pub pins_rev: u64,
    pub merge_groups: bool,
    pub include_muted: bool,
}

pub type SidePinCache = (SidePinKey, Vec<(String, u32, f64, f64)>);
pub type HoverBiomeKey = (i32, i32, String, i32);
pub type HoverBiomeCache = (HoverBiomeKey, Option<String>);

pub struct AtlasState {
    pub settings: Preferences,
    pub store: MapStore,
    pub palette: PaletteCache,
    pub capture: Capture,
    pub source: Option<WorldSource>,
    source_base_folder: String,
    source_meta: identity::SourceMeta,
    source_meta_dirty: bool,
    last_source_meta_save: Option<Instant>,
    world_check_pending: bool,
    world_check_ticks: u32,
    pub dimension: String,
    pub dim_folder: String,
    pub viewed_dimension: String,
    pub viewed_dim_folder: String,
    pub viewed_store: MapStore,
    pub viewed_dim_config: DimensionConfig,
    pub viewed_layer: i32,
    pub viewed_pins: PinArchive,
    pub available_dimensions: Vec<String>,
    pub paired_pins: PinArchive,
    pub paired_dim_scale_ratio: f64,
    pub paired_dim_tag: Option<&'static str>,
    pub paired_dimension: String,
    pub dim_config: DimensionConfig,
    pub layer: i32,
    pub pin_archive: PinArchive,
    pub pin_key: Option<(String, String, String)>,
    pub pending_chat_pins: Vec<PendingSharedPin>,
    chat_wp_window: Option<Instant>,
    chat_wp_window_count: u32,
    pub export_job: Option<crate::ui::export::PendingExport>,
    pub export_store: MapStore,
    pub export_bake: BakedCache,
    pub key_state: crate::keys::KeyPressState,
    pub pins_dirty: bool,
    pub pins_rev: u64,
    pub last_pin_save: Option<Instant>,
    pub filtered_pin_cache: Option<(FilteredPinKey, Vec<usize>)>,
    pub side_pin_cache: Option<SidePinCache>,
    pub hover_biome_cache: Option<HoverBiomeCache>,
    pub map_view: MapViewState,
    pub screen_mode: ScreenMode,
    pub waypoint_ui: WaypointUi,
    pub ui_icons_tex: DynamicTexture,
    pub markers_tex: DynamicTexture,
    pub mob_icons_tex: DynamicTexture,
    pub minimap_enlarged: bool,
    pub minimap_zoom_cur: f32,
    pub map_bake: BakedCache,
    pub minimap_bake: BakedCache,
    pub viewed_bake: BakedCache,
    pub region_gpu: RegionGpuCache,
    pub minimap_region_gpu: RegionGpuCache,
    pub viewed_region_gpu: RegionGpuCache,
    pub minimap_uses_own_gpu: bool,
    pub far_terrain: FarTerrainCache,
    pub far_map_tex: DynamicTexture,
    pub far_minimap_tex: DynamicTexture,
    pub far_map_ready: bool,
    pub far_minimap_ready: bool,
    pub(crate) far_map_key: Option<FarMapKey>,
    pub(crate) far_minimap_key: Option<FarMinimapKey>,
    pub minimap_info_lines: Vec<String>,
    minimap_info_key: Option<([i32; 3], i32, i32, i32, u64)>,
    last_map_preload: Option<(i32, [i32; 4], bool, u64)>,
    last_minimap_preload: Option<(i32, [i32; 4], bool, u64)>,
    settings_dirty: bool,
    views_seen_seq: u64,
    far_last_preload: Option<Instant>,
    pub pending: Pending,
    pub config: ModConfig,
    pub last_error: Option<(String, Instant)>,
    pub last_compose_ms: f32,
    cave_pending_target: Option<(bool, Instant)>,
    pending_spawn_select: bool,
    has_map_item_cached: bool,
    last_item_check_tick: u64,
    respawned_at: Option<u64>,
    was_alive: bool,
    global_brightness: f32,
    pending_unloads: VecDeque<String>,
}

#[derive(Clone, Debug)]
pub struct PendingSharedPin {
    pub dim_folder: String,
    pub pin: Pin,
}

impl Default for AtlasState {
    fn default() -> Self {
        Self {
            settings: Preferences::default(),
            store: MapStore::new(),
            palette: PaletteCache::new(),
            capture: Capture::default(),
            source: None,
            source_base_folder: String::new(),
            source_meta: identity::SourceMeta::default(),
            source_meta_dirty: false,
            last_source_meta_save: None,
            world_check_pending: false,
            world_check_ticks: 0,
            dimension: String::new(),
            dim_folder: String::new(),
            viewed_dimension: String::new(),
            viewed_dim_folder: String::new(),
            viewed_store: MapStore::new(),
            viewed_dim_config: DimensionConfig::default(),
            viewed_layer: SURFACE_LAYER,
            viewed_pins: PinArchive::default(),
            available_dimensions: Vec::new(),
            paired_pins: PinArchive::default(),
            paired_dim_scale_ratio: 1.0,
            paired_dim_tag: None,
            paired_dimension: String::new(),
            dim_config: DimensionConfig::default(),
            layer: SURFACE_LAYER,
            pin_archive: PinArchive::default(),
            pin_key: None,
            pending_chat_pins: Vec::new(),
            chat_wp_window: None,
            chat_wp_window_count: 0,
            export_job: None,
            export_store: MapStore::new(),
            export_bake: BakedCache::new(2048),
            key_state: crate::keys::KeyPressState::default(),
            pins_dirty: false,
            pins_rev: 0,
            last_pin_save: None,
            filtered_pin_cache: None,
            side_pin_cache: None,
            hover_biome_cache: None,
            map_view: MapViewState {
                bpp: 1.0,
                target_bpp: 1.0,
                ..MapViewState::default()
            },
            screen_mode: ScreenMode::Map,
            waypoint_ui: WaypointUi::default(),
            ui_icons_tex: DynamicTexture::new(crate::render::texture::UI_ICONS_TEXTURE_ID),
            markers_tex: DynamicTexture::new(crate::render::texture::MARKERS_TEXTURE_ID),
            mob_icons_tex: DynamicTexture::new(crate::render::texture::MOB_ICONS_TEXTURE_ID),
            minimap_enlarged: false,
            minimap_zoom_cur: 1.0,
            map_bake: BakedCache::new(4096),
            minimap_bake: BakedCache::new(2048),
            viewed_bake: BakedCache::new(2048),
            region_gpu: RegionGpuCache::with_prefix(64, "wreg"),
            minimap_region_gpu: RegionGpuCache::with_prefix_and_lod(16, "mreg", 0),
            viewed_region_gpu: RegionGpuCache::with_prefix(64, "vreg"),
            minimap_uses_own_gpu: false,
            far_terrain: FarTerrainCache::default(),
            far_map_tex: DynamicTexture::new(crate::render::texture::FAR_MAP_TEXTURE_ID),
            far_minimap_tex: DynamicTexture::new(crate::render::texture::FAR_MINIMAP_TEXTURE_ID),
            far_map_ready: false,
            far_minimap_ready: false,
            far_map_key: None,
            far_minimap_key: None,
            minimap_info_lines: Vec::new(),
            minimap_info_key: None,
            last_map_preload: None,
            last_minimap_preload: None,
            settings_dirty: true,
            views_seen_seq: 0,
            far_last_preload: None,
            pending: Pending::None,
            config: ModConfig::default(),
            last_error: None,
            last_compose_ms: 0.0,
            cave_pending_target: None,
            pending_spawn_select: false,
            has_map_item_cached: true,
            last_item_check_tick: 0,
            respawned_at: None,
            was_alive: true,
            global_brightness: 1.0,
            pending_unloads: VecDeque::new(),
        }
    }
}

impl AtlasState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bump_pins_rev(&mut self) {
        self.pins_rev = self.pins_rev.wrapping_add(1);
    }

    pub fn set_error(&mut self, msg: String) {
        self.last_error = Some((msg, Instant::now()));
    }

    pub fn active_error(&self) -> Option<&str> {
        let (msg, at) = self.last_error.as_ref()?;
        if at.elapsed().as_secs() < 8 {
            Some(msg.as_str())
        } else {
            None
        }
    }

    pub fn refresh_settings(&mut self, host: &dyn ClientHost) {
        self.settings_dirty = false;
        let settings = Preferences::load(host);
        if settings != self.settings {
            let depth_changed = settings.cave_band_thickness != self.settings.cave_band_thickness;
            self.settings = settings;
            if depth_changed {
                self.dim_config.cave_mode_depth = self.settings.cave_band_thickness;
                self.save_dimension_config(host);
                self.capture
                    .set_layer_and_depth(self.layer, self.dim_config.cave_mode_depth, true);
            }
            self.minimap_info_key = None;
            self.store.max_loaded = self.settings.region_budget;
            self.viewed_store.max_loaded = self.settings.region_budget;
        }
    }

    fn load_config(&mut self, host: &dyn ClientHost) {
        self.config = store::read_json(host, &identity::config_path()).unwrap_or_default();
    }

    pub fn start_level(&mut self, host: &mut dyn ClientHost, dimension: &str) {
        let prev_source_folder = self.source.as_ref().map(|s| s.folder.clone());
        if self.source.is_some() {
            if !self.world_check_pending {
                self.save_pins(&*host, true);
                self.save_dimension_config(&*host);
            }
            // Also retries regions left over from an earlier identity.
            if !self.store.flush_all(&*host) {
                eprintln!("wayfinder: some chart regions could not be saved before switching level");
            }
            self.save_source_meta(&*host, true);
            if !self.dimension.is_empty() {
                self.pending_unloads.push_back(self.dimension.clone());
            }
        }
        self.refresh_settings(host);
        self.pending = Pending::None;
        self.export_job = None;
        self.last_error = None;
        self.cave_pending_target = None;
        self.respawned_at = None;
        self.was_alive = true;
        self.map_view.reset_transient();
        self.map_view.side_panel = 0;
        self.map_view.side_filter.clear();
        self.map_view.centered_once = false;
        self.waypoint_ui.reset_transient();
        self.waypoint_ui.return_to_map = false;
        self.hover_biome_cache = None;
        self.screen_mode = ScreenMode::Map;
        self.store.max_loaded = self.settings.region_budget;
        self.viewed_store.max_loaded = self.settings.region_budget;

        let split = self.settings.split_servers;
        let server = host.client_session().client_server();
        let mut next_source = WorldSource::from_server(server.as_ref(), split);
        let prev_base = self.source_base_folder.clone();
        let prev_pending = self.world_check_pending;
        self.source_base_folder.clear();
        self.source_meta = identity::SourceMeta::default();
        self.source_meta_dirty = false;
        self.last_source_meta_save = None;
        self.world_check_pending = false;
        self.world_check_ticks = 0;
        let mut early_replaced = false;
        if let Some(src) = next_source.as_mut()
            && src.kind == identity::SourceKind::Singleplayer
        {
            let base = src.folder.clone();
            let same_base = !prev_base.is_empty() && prev_base == base;
            let meta_path = identity::source_meta_path(&base);
            let mut meta = match store::read_bytes(host, &meta_path) {
                None => identity::SourceMeta::default(),
                Some(bytes) => match serde_json::from_slice::<identity::SourceMeta>(&bytes) {
                    Ok(meta) => meta,
                    Err(e) => {
                        eprintln!(
                            "wayfinder: cannot parse world identity metadata {meta_path}: {e}; starting a fresh archive"
                        );
                        let backup = store::unique_backup_path(host, &meta_path);
                        if store::write_bytes(host, &backup, &bytes).is_ok() {
                            let msg = crate::i18n::tr_args(
                                host,
                                "wayfinder.msg.source_meta_corrupt",
                                "World identity metadata was unreadable; starting a fresh map archive (backup: {0})",
                                &[&backup],
                            );
                            self.set_error(msg);
                        }
                        identity::SourceMeta {
                            generation: next_source_generation(host, &base),
                            ..Default::default()
                        }
                    }
                },
            };
            self.source_base_folder = base.clone();
            if same_base {
                // Dimension change inside the same loaded world: keep the active generation.
                src.folder = identity::source_folder_for_generation(&base, meta.generation);
                self.source_meta = meta;
                // If the previous level was still waiting for its identity check, keep waiting.
                self.world_check_pending =
                    prev_pending && self.source_meta.max_game_time.is_some();
            } else {
                let level_opt = host.client_session().client_level();
                let cur_gt = level_opt.and_then(|l| l.game_time(&*host));
                let cur_spawn = if dimension == "minecraft:overworld" {
                    level_opt
                        .and_then(|l| l.respawn_data(&*host))
                        .map(|d| d.pos)
                } else {
                    None
                };
                if let Some(gt) = cur_gt
                    && gt > 0
                {
                    if identity::looks_like_replaced_world(
                        meta.max_game_time,
                        meta.overworld_spawn,
                        gt,
                        cur_spawn,
                    ) {
                        meta.generation = meta.generation.saturating_add(1);
                        meta.max_game_time = Some(gt);
                        meta.overworld_spawn = cur_spawn;
                        early_replaced = true;
                        self.source_meta_dirty = true;
                    } else {
                        if meta.max_game_time.is_none_or(|prev| gt > prev) {
                            meta.max_game_time = Some(gt);
                            self.source_meta_dirty = true;
                        }
                        if cur_spawn.is_some() && meta.overworld_spawn != cur_spawn {
                            meta.overworld_spawn = cur_spawn;
                            self.source_meta_dirty = true;
                        }
                    }
                    src.folder = identity::source_folder_for_generation(&base, meta.generation);
                    self.source_meta = meta;
                    self.save_source_meta(&*host, true);
                } else {
                    src.folder = identity::source_folder_for_generation(&base, meta.generation);
                    self.source_meta = meta;
                    self.world_check_pending = self.source_meta.max_game_time.is_some();
                }
            }
        }
        self.source = next_source;
        let same_source = !early_replaced
            && prev_source_folder.is_some()
            && prev_source_folder.as_deref() == self.source.as_ref().map(|s| s.folder.as_str());
        if !same_source {
            self.pending_chat_pins.clear();
            self.filtered_pin_cache = None;
            self.side_pin_cache = None;
        }
        self.dimension = dimension.to_owned();
        self.dim_folder = identity::dimension_folder(dimension);
        self.viewed_dimension = self.dimension.clone();
        self.viewed_dim_folder = self.dim_folder.clone();
        self.viewed_store.reset();
        self.viewed_bake.clear();
        self.viewed_dim_config = DimensionConfig::default();
        self.viewed_layer = SURFACE_LAYER;
        self.viewed_pins = PinArchive::default();
        self.load_config(host);

        let mut config = self
            .source
            .as_ref()
            .and_then(|s| {
                store::read_json::<DimensionConfig>(
                    host,
                    &identity::dimension_config_path(&s.folder, &self.dim_folder),
                )
            })
            .unwrap_or_else(|| {
                let mode = match self.settings.pick_strategy {
                    1 => PickStrategy::Confirmed,
                    2 => PickStrategy::SpawnLinked,
                    _ => PickStrategy::Unified,
                };
                DimensionConfig {
                    cave_mode_type: self.settings.cave_initial_mode,
                    cave_mode_depth: self.settings.cave_band_thickness,
                    mode,
                    confirmed: mode != PickStrategy::Confirmed,
                    ..DimensionConfig::default()
                }
            });
        config.ensure();
        let manual_needs_choice = config.mode == PickStrategy::Confirmed && !config.confirmed;
        let mut selected_spawn: Option<[i32; 3]> = None;
        if config.mode == PickStrategy::SpawnLinked {
            let spawn = host
                .client_session()
                .client_level()
                .and_then(|level| level.respawn_data(&*host))
                .map(|data| data.pos);
            if let Some(sp) = spawn {
                let target_id = config.resolve_chart_id(Some(sp), None);
                config.selected = Some(target_id);
                selected_spawn = Some([sp[0] >> 6, sp[1] >> 6, sp[2] >> 6]);
                self.pending_spawn_select = false;
            } else {
                self.pending_spawn_select = true;
            }
        } else {
            self.pending_spawn_select = false;
        }
        let map_id = config.map_id().to_owned();
        if config.maps.iter().all(|m| m.id != map_id) {
            let name = if map_id == DEFAULT_MAP_ID {
                crate::i18n::tr(&*host, "wayfinder.ui.default_map", "Default")
            } else {
                map_id.clone()
            };
            let mut meta = MapMeta::new(&map_id, &name, now_millis());
            meta.spawn_key = selected_spawn;
            config.add_map(meta);
        }
        config.ensure();
        self.dim_config = config;
        if manual_needs_choice {
            let msg = crate::i18n::tr(
                &*host,
                "wayfinder.msg.manual_select_map",
                "Pick a chart in the Charts menu",
            );
            self.waypoint_ui.set_message(msg);
            self.map_view.map_menu_open = true;
        }

        let map_id = self.dim_config.map_id().to_owned();
        if let Some(source) = &self.source {
            if !self.world_check_pending {
                self.store
                    .configure(&source.folder, &self.dim_folder, &map_id);
                self.pin_key = None;
                self.ensure_pins(host);
                self.save_dimension_config(host);
                self.discover_dimensions(host);
                self.refresh_paired_pins(host);
            } else {
                self.store.reset();
                self.pin_archive = PinArchive::default();
                self.pin_key = None;
                self.paired_pins = PinArchive::default();
                self.paired_dim_tag = None;
                self.paired_dim_scale_ratio = 1.0;
                self.paired_dimension.clear();
            }
        } else {
            self.store.reset();
            self.pin_archive = PinArchive::default();
            self.pin_key = None;
            self.available_dimensions.clear();
            self.paired_pins = PinArchive::default();
            self.paired_dim_tag = None;
            self.paired_dim_scale_ratio = 1.0;
            self.paired_dimension.clear();
        }

        self.layer = SURFACE_LAYER;
        self.capture.active_layer = SURFACE_LAYER;
        self.capture.active_depth = self.dim_config.cave_mode_depth;
        self.capture.start_level(host, dimension);
        if self.capture.player.is_none() {
            self.capture.update_player(host);
        }
        self.has_map_item_cached = self.carries_map_item(&*host);
        self.last_item_check_tick = self.capture.current_tick();
        if let Some(track) = self.capture.player
            && !self.map_view.centered_once
        {
            self.map_view.center = [track.pos[0], track.pos[2]];
            self.map_view.centered_once = true;
        }
        self.minimap_info_key = None;
        self.last_map_preload = None;
        self.last_minimap_preload = None;
        self.far_terrain.clear();
        self.far_map_ready = false;
        self.far_minimap_ready = false;
        self.far_map_key = None;
        self.far_minimap_key = None;
        self.map_bake.clear();
        self.minimap_bake.clear();
        self.export_bake.clear();
        self.export_store.reset();
        self.region_gpu.release_all(host);
        self.minimap_region_gpu.release_all(host);
        self.viewed_region_gpu.release_all(host);
    }

    pub fn on_level_unload(&mut self, host: &mut dyn ClientHost, dimension: &str) {
        if let Some(pos) = self.pending_unloads.iter().position(|d| d == dimension) {
            self.pending_unloads.remove(pos);
            return;
        }
        self.leave_level(host);
    }

    pub fn leave_level(&mut self, host: &mut dyn ClientHost) {
        self.pending_unloads.clear();
        if !self.world_check_pending {
            self.save_pins(host, true);
            self.save_dimension_config(host);
        }
        if !self.store.flush_all(host) {
            eprintln!("wayfinder: some chart regions could not be saved before leaving");
        }
        self.save_source_meta(host, true);
        self.store.reset();
        self.viewed_store.reset();
        self.map_bake.clear();
        self.minimap_bake.clear();
        self.viewed_bake.clear();
        self.export_bake.clear();
        self.export_store.reset();
        self.region_gpu.release_all(host);
        self.minimap_region_gpu.release_all(host);
        self.viewed_region_gpu.release_all(host);
        self.minimap_info_lines.clear();
        self.minimap_info_key = None;
        self.last_map_preload = None;
        self.last_minimap_preload = None;
        self.capture.reset();
        self.palette.clear();
        self.source = None;
        self.source_base_folder.clear();
        self.source_meta = identity::SourceMeta::default();
        self.source_meta_dirty = false;
        self.last_source_meta_save = None;
        self.world_check_pending = false;
        self.world_check_ticks = 0;
        self.dimension.clear();
        self.viewed_dimension.clear();
        self.viewed_dim_folder.clear();
        self.viewed_dim_config = DimensionConfig::default();
        self.viewed_layer = SURFACE_LAYER;
        self.viewed_pins = PinArchive::default();
        self.available_dimensions.clear();
        self.paired_pins = PinArchive::default();
        self.paired_dim_tag = None;
        self.paired_dim_scale_ratio = 1.0;
        self.paired_dimension.clear();
        self.pin_archive = PinArchive::default();
        self.pin_key = None;
        self.pending = Pending::None;
        self.export_job = None;
        self.pending_chat_pins.clear();
        self.last_error = None;
        self.cave_pending_target = None;
        self.pending_spawn_select = false;
        self.respawned_at = None;
        self.was_alive = true;
        self.map_view.reset_transient();
        self.map_view.side_panel = 0;
        self.map_view.side_filter.clear();
        self.map_view.centered_once = false;
        self.waypoint_ui.selected = None;
        self.waypoint_ui.filter.clear();
        self.waypoint_ui.reset_transient();
        self.waypoint_ui.return_to_map = false;
        self.filtered_pin_cache = None;
        self.side_pin_cache = None;
        self.hover_biome_cache = None;
        self.far_terrain.clear();
        self.far_map_ready = false;
        self.far_minimap_ready = false;
        self.far_map_key = None;
        self.far_minimap_key = None;
        self.minimap_enlarged = false;
        self.minimap_zoom_cur = 1.0;
    }

    pub fn stopping(&mut self, host: &mut dyn ClientHost) {
        if !self.world_check_pending {
            self.save_pins(host, true);
            self.save_dimension_config(host);
        }
        if !self.store.flush_all(host) {
            eprintln!("wayfinder: some chart regions could not be saved while stopping");
        }
        self.save_source_meta(host, true);
        self.ui_icons_tex.release(host);
        self.markers_tex.release(host);
        self.mob_icons_tex.release(host);
        self.far_map_tex.release(host);
        self.far_minimap_tex.release(host);
        self.region_gpu.release_all(host);
        self.minimap_region_gpu.release_all(host);
        self.viewed_region_gpu.release_all(host);
    }

    pub fn save_dimension_config(&self, host: &dyn ClientHost) {
        let Some(source) = &self.source else {
            return;
        };
        let path = identity::dimension_config_path(&source.folder, &self.dim_folder);
        let _ = store::write_json(host, &path, &self.dim_config);
    }

    pub fn save_source_meta(&mut self, host: &dyn ClientHost, force: bool) {
        if self.source_base_folder.is_empty() || !self.source_meta_dirty {
            return;
        }
        if !force
            && let Some(at) = self.last_source_meta_save
            && at.elapsed().as_secs() < 30
        {
            return;
        }
        let path = identity::source_meta_path(&self.source_base_folder);
        if store::write_json(host, &path, &self.source_meta) {
            self.source_meta_dirty = false;
            self.last_source_meta_save = Some(Instant::now());
        }
    }

    /// Checks whether a newly loaded singleplayer save folder actually holds a new world
    /// (reused folder name after deletion), rotating to a fresh archive generation before any
    /// tiles are captured into the old world's folder. Returns `false` while still waiting
    /// for the initial `game_time` sync.
    pub(super) fn check_singleplayer_world_identity(&mut self, host: &mut dyn ClientHost) -> bool {
        if self.source_base_folder.is_empty() {
            self.world_check_pending = false;
            return true;
        }
        let Some(level) = self.capture.level.or_else(|| host.client_session().client_level()) else {
            return !self.world_check_pending;
        };
        let cur_gt = level.game_time(&*host).unwrap_or(0);
        let cur_spawn = if self.dimension == "minecraft:overworld" {
            level.respawn_data(&*host).map(|d| d.pos)
        } else {
            None
        };
        if self.world_check_pending {
            if cur_gt <= 0 {
                self.world_check_ticks = self.world_check_ticks.saturating_add(1);
                if self.world_check_ticks < 40 {
                    return false;
                }
                self.world_check_pending = false;
                // Without game_time, a changed overworld spawn is the one reliable signal
                // that a recreated world reused the save folder. Rotate instead of merging.
                if let (Some(prev_spawn), Some(cur_spawn)) =
                    (self.source_meta.overworld_spawn, cur_spawn)
                    && prev_spawn != cur_spawn
                {
                    self.rotate_source_generation(host, cur_gt, Some(cur_spawn));
                    return true;
                }
                let map_id = self.dim_config.map_id().to_owned();
                if let Some(source) = self.source.clone() {
                    self.store
                        .configure(&source.folder, &self.dim_folder, &map_id);
                    self.pin_key = None;
                    self.ensure_pins(&*host);
                    self.save_dimension_config(&*host);
                    self.discover_dimensions(&*host);
                    self.refresh_paired_pins(&*host);
                }
                return true;
            }
            self.world_check_pending = false;
            if identity::looks_like_replaced_world(
                self.source_meta.max_game_time,
                self.source_meta.overworld_spawn,
                cur_gt,
                cur_spawn,
            ) {
                self.rotate_source_generation(host, cur_gt, cur_spawn);
                return true;
            }
            // Same world confirmed after waiting for initial `game_time` sync: attach store/pins.
            let map_id = self.dim_config.map_id().to_owned();
            if let Some(source) = self.source.clone() {
                self.store
                    .configure(&source.folder, &self.dim_folder, &map_id);
                self.pin_key = None;
                self.ensure_pins(&*host);
                self.save_dimension_config(&*host);
                self.discover_dimensions(&*host);
                self.refresh_paired_pins(&*host);
            }
        }
        if cur_gt > 0 && self.source_meta.max_game_time.is_none_or(|prev| cur_gt > prev) {
            self.source_meta.max_game_time = Some(cur_gt);
            self.source_meta_dirty = true;
        }
        if cur_spawn.is_some() && self.source_meta.overworld_spawn != cur_spawn {
            self.source_meta.overworld_spawn = cur_spawn;
            self.source_meta_dirty = true;
        }
        self.save_source_meta(&*host, false);
        true
    }

    fn rotate_source_generation(
        &mut self,
        host: &mut dyn ClientHost,
        cur_gt: i64,
        cur_spawn: Option<[i32; 3]>,
    ) {
        self.source_meta.generation = self.source_meta.generation.saturating_add(1);
        // An unavailable/zero game_time is not a fingerprint; keep it unknown.
        self.source_meta.max_game_time = (cur_gt > 0).then_some(cur_gt);
        self.source_meta.overworld_spawn = cur_spawn;
        self.source_meta_dirty = true;
        self.save_source_meta(&*host, true);

        let new_folder = identity::source_folder_for_generation(
            &self.source_base_folder,
            self.source_meta.generation,
        );
        if let Some(src) = self.source.as_mut() {
            src.folder = new_folder.clone();
        }
        let mode = match self.settings.pick_strategy {
            1 => PickStrategy::Confirmed,
            2 => PickStrategy::SpawnLinked,
            _ => PickStrategy::Unified,
        };
        let mut config = DimensionConfig {
            cave_mode_type: self.settings.cave_initial_mode,
            cave_mode_depth: self.settings.cave_band_thickness,
            mode,
            confirmed: mode != PickStrategy::Confirmed,
            ..DimensionConfig::default()
        };
        let name = crate::i18n::tr(&*host, "wayfinder.ui.default_map", "Default");
        config.add_map(MapMeta::new(DEFAULT_MAP_ID, &name, now_millis()));
        config.ensure();
        self.dim_config = config;
        self.save_dimension_config(&*host);

        self.store.reset();
        self.store
            .configure(&new_folder, &self.dim_folder, DEFAULT_MAP_ID);
        self.viewed_store.reset();
        self.viewed_dim_config = DimensionConfig::default();
        self.viewed_layer = SURFACE_LAYER;
        self.viewed_pins = PinArchive::default();

        self.pin_archive = PinArchive::default();
        self.pin_key = None;
        self.pins_dirty = false;
        self.ensure_pins(&*host);
        self.discover_dimensions(&*host);
        self.refresh_paired_pins(&*host);
        self.pending_chat_pins.clear();
        self.filtered_pin_cache = None;
        self.side_pin_cache = None;
        self.hover_biome_cache = None;
        self.export_job = None;

        self.layer = SURFACE_LAYER;
        self.capture.active_layer = SURFACE_LAYER;
        self.capture.active_depth = self.dim_config.cave_mode_depth;
        self.capture.known_bounds = None;
        self.capture.requeue_all();
        self.palette.clear();

        self.minimap_info_key = None;
        self.last_map_preload = None;
        self.last_minimap_preload = None;
        self.map_bake.clear();
        self.minimap_bake.clear();
        self.viewed_bake.clear();
        self.export_bake.clear();
        self.export_store.reset();
        self.far_terrain.clear();
        self.far_map_ready = false;
        self.far_minimap_ready = false;
        self.far_map_key = None;
        self.far_minimap_key = None;
        self.region_gpu.release_all(host);
        self.minimap_region_gpu.release_all(host);
        self.viewed_region_gpu.release_all(host);
        self.bump_pins_rev();
    }

    pub fn write_setting(&mut self, host: &dyn ClientHost, key: &str, value: &str) {
        host.set_setting(crate::MOD_ID, key, value);
        self.settings_dirty = true;
    }

    fn carries_map_item(&self, host: &dyn ClientHost) -> bool {
        let matches_item = |id: &str| match self.config.chart_item_id.as_deref() {
            Some(want) => id == want,
            None => id == "minecraft:filled_map" || id == "minecraft:map",
        };
        if let Some(off) = host.local_held_stack(mod_api::Hand::Off)
            && matches_item(&off.item().id(host))
        {
            return true;
        }
        if let Some(main) = host.local_held_stack(mod_api::Hand::Main)
            && matches_item(&main.item().id(host))
        {
            return true;
        }
        let Some(player) = host.local_player() else {
            return true;
        };
        let Some(stacks) = player.inventory(host) else {
            return true;
        };
        stacks
            .iter()
            .any(|stack| matches_item(&stack.item().id(host)))
    }

    pub fn has_map_item(&self, _host: &dyn ClientHost) -> bool {
        !self.settings.map_require_item || self.has_map_item_cached
    }

    pub fn has_minimap_item(&self, _host: &dyn ClientHost) -> bool {
        !self.settings.hud_require_item || self.has_map_item_cached
    }
}

pub(super) fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// First unused generation folder under `worlds/<base>` (used after the identity metadata was
/// unreadable, so old archives are never merged into a fresh world).
fn next_source_generation(host: &dyn ClientHost, base: &str) -> u32 {
    let mut highest = 0u32;
    for entry in store::list_folder(host, &format!("worlds/{base}")) {
        if let Some(rest) = entry.strip_prefix("__g")
            && let Ok(generation) = rest.parse::<u32>()
        {
            highest = highest.max(generation);
        }
    }
    highest.saturating_add(1).max(1)
}

pub fn gui_size(host: &dyn ClientHost) -> [u32; 2] {
    let scale = host.gui_scale().unwrap_or(2).max(1);
    match host.window_size() {
        Some([w, h]) => [
            ((w.saturating_add(scale - 1)) / scale).clamp(64, 4096),
            ((h.saturating_add(scale - 1)) / scale).clamp(64, 4096),
        ],
        None => [640, 360],
    }
}

pub fn effective_hud_zoom(settings: &Preferences, enlarged: bool, layer: i32) -> f32 {
    let mut zoom = settings.hud_zoom as f64;
    if zoom < 1.0 && !settings.hud_wide_zoom {
        zoom = 1.0;
    }
    if enlarged && settings.hud_expanded_zoom >= 0.5 {
        zoom = settings.hud_expanded_zoom as f64;
    }
    if layer != SURFACE_LAYER {
        zoom *= settings.hud_underground_zoom_mult.max(1.0) as f64;
    }
    let min = if enlarged || settings.hud_wide_zoom {
        0.25
    } else {
        1.0
    };
    zoom.clamp(min, 6.0) as f32
}

pub fn effective_hud_size(base: f32, enlarged: bool, gui_w: u32, gui_h: u32) -> u32 {
    let base = if base <= 0.0 {
        let min_side = gui_w.min(gui_h) as f32;
        (min_side * 0.25).clamp(64.0, 240.0)
    } else {
        base.clamp(32.0, 512.0)
    };
    let size = if enlarged {
        (gui_w.min(gui_h) as f32 * 0.74).max(base).min(512.0)
    } else {
        base
    };
    size.round().clamp(32.0, 512.0) as u32
}
