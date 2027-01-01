//! Mod settings registered under Options > Mods and read into a typed snapshot each frame/tick.

use mod_api::{ClientHost, Registrar, SettingSpecBuilder};

use crate::MOD_ID;

const CHOICE_PREFIX: &str = "wayfinder.choice";

pub fn register(reg: &mut dyn Registrar) {
    let mut spec = SettingSpecBuilder::new(MOD_ID);

    spec.group("hud", |g| {
        g.toggle("visible", true);
        g.choice(
            "dimension_px",
            [
                format!("{CHOICE_PREFIX}.dim.auto"),
                format!("{CHOICE_PREFIX}.dim.96"),
                format!("{CHOICE_PREFIX}.dim.128"),
                format!("{CHOICE_PREFIX}.dim.192"),
                format!("{CHOICE_PREFIX}.dim.256"),
            ],
            0,
        );
        g.choice(
            "outline_shape",
            [
                format!("{CHOICE_PREFIX}.shape.box"),
                format!("{CHOICE_PREFIX}.shape.disc"),
            ],
            0,
        );
        g.choice(
            "anchor_corner",
            [
                format!("{CHOICE_PREFIX}.anchor.nw"),
                format!("{CHOICE_PREFIX}.anchor.ne"),
                format!("{CHOICE_PREFIX}.anchor.sw"),
                format!("{CHOICE_PREFIX}.anchor.se"),
            ],
            1,
        );
        g.range("shift_h", -256.0, 256.0, 1.0, 0.0);
        g.range("shift_v", -256.0, 256.0, 1.0, 0.0);
        g.toggle("lock_north", false);
        g.range("magnification", 0.25, 6.0, 0.25, 1.0);
        g.range("pointer_scale", 0.5, 3.0, 0.1, 1.5);
        g.range("pointer_alpha", 10.0, 100.0, 5.0, 100.0);
        g.choice(
            "pointer_hue",
            [
                format!("{CHOICE_PREFIX}.hue.crimson"),
                format!("{CHOICE_PREFIX}.hue.emerald"),
                format!("{CHOICE_PREFIX}.hue.azure"),
                format!("{CHOICE_PREFIX}.hue.gold"),
                format!("{CHOICE_PREFIX}.hue.orchid"),
                format!("{CHOICE_PREFIX}.hue.frost"),
                format!("{CHOICE_PREFIX}.hue.obsidian"),
                format!("{CHOICE_PREFIX}.hue.rust"),
            ],
            0,
        );
        g.range("alpha", 0.25, 1.0, 0.05, 1.0);
        g.toggle("use_lighting", true);
        g.choice(
            "border_style",
            [
                format!("{CHOICE_PREFIX}.border.bevel"),
                format!("{CHOICE_PREFIX}.border.wide"),
                format!("{CHOICE_PREFIX}.border.hairline"),
                format!("{CHOICE_PREFIX}.border.none"),
            ],
            0,
        );
        g.color("border_tint", 0x6A8CEB);
        g.toggle("readout_pos", true);
        g.toggle("readout_biome", false);
        g.toggle("readout_light", false);
        g.toggle("readout_time", false);
        g.toggle("readout_angles", false);
        g.toggle("draw_pins", true);
        g.toggle("draw_entities", true);
        g.toggle("show_chunks", false);
        g.toggle("show_slime", false);
        g.choice(
            "light_tint_mode",
            [
                format!("{CHOICE_PREFIX}.light_mode.none"),
                format!("{CHOICE_PREFIX}.light_mode.block"),
                format!("{CHOICE_PREFIX}.light_mode.sky"),
                format!("{CHOICE_PREFIX}.light_mode.combined"),
            ],
            0,
        );
        g.toggle("center_when_expanded", false);
        g.toggle("latch_expanded", false);
        g.toggle("require_chart_item", false);
        g.toggle("allow_wide_zoom", false);
        g.range("underground_zoom_mult", 1.0, 4.0, 1.0, 2.0);
        g.range("expanded_zoom", 0.0, 6.0, 1.0, 0.0);
        g.choice(
            "cardinal_placement",
            [
                format!("{CHOICE_PREFIX}.cardinals.hidden"),
                format!("{CHOICE_PREFIX}.cardinals.inner"),
                format!("{CHOICE_PREFIX}.cardinals.rim"),
            ],
            1,
        );
        g.range("cardinal_scale", 0.5, 2.0, 0.1, 1.0);
        g.color("cardinal_shadow_tint", 0x6485E2);
        g.color("north_shadow_tint", 0x6485E2);
        g.toggle("cardinals_on_top", true);
        g.toggle("suppress_on_debug", true);
        g.toggle("suppress_on_menu", true);
        g.range("unseen_alpha", 0.0, 100.0, 5.0, 50.0);
        g.range("readout_bg_alpha", 0.0, 100.0, 5.0, 40.0);
        g.color("readout_bg_tint", 0x0B0D12);
        g.toggle("smooth_filtering", true);
        g.toggle("distant_lod", false);
        g.choice(
            "readout_align",
            [
                format!("{CHOICE_PREFIX}.align.middle"),
                format!("{CHOICE_PREFIX}.align.start"),
                format!("{CHOICE_PREFIX}.align.end"),
            ],
            0,
        );
    });

    spec.group("mapview", |g| {
        g.toggle("elevation_shade", true);
        g.choice(
            "relief_style",
            [
                format!("{CHOICE_PREFIX}.relief.flat"),
                format!("{CHOICE_PREFIX}.relief.stepped"),
                format!("{CHOICE_PREFIX}.relief.directional"),
                format!("{CHOICE_PREFIX}.relief.north_south"),
            ],
            2,
        );
        g.choice(
            "block_palette",
            [
                format!("{CHOICE_PREFIX}.palette.sampled"),
                format!("{CHOICE_PREFIX}.palette.classic"),
            ],
            0,
        );
        g.toggle("classic_biome_tint", false);
        g.toggle("use_lighting", true);
        g.toggle("show_trail", true);
        g.toggle("cursor_coords", true);
        g.toggle("cursor_biome", true);
        g.toggle("show_zoom_controls", true);
        g.toggle("show_zoom_readout", true);
        g.toggle("show_ceiling_readout", true);
        g.toggle("intro_zoom", true);
        g.toggle("menu_distances", true);
        g.toggle("show_players", true);
        g.toggle("show_radar", true);
        g.toggle("draw_pins", true);
        g.range("local_pin_min_zoom", 0.0, 3.0, 0.25, 0.0);
        g.choice(
            "pointer_hue",
            [
                format!("{CHOICE_PREFIX}.hue.match_hud"),
                format!("{CHOICE_PREFIX}.hue.crimson"),
                format!("{CHOICE_PREFIX}.hue.emerald"),
                format!("{CHOICE_PREFIX}.hue.azure"),
                format!("{CHOICE_PREFIX}.hue.gold"),
                format!("{CHOICE_PREFIX}.hue.orchid"),
                format!("{CHOICE_PREFIX}.hue.frost"),
                format!("{CHOICE_PREFIX}.hue.obsidian"),
                format!("{CHOICE_PREFIX}.hue.rust"),
            ],
            0,
        );
        g.toggle("show_chunks", false);
        g.toggle("pin_label_box", true);
        g.range("pin_scale", 0.5, 2.0, 0.1, 1.0);
        g.toggle("show_slime", false);
        g.toggle("show_light_tint", false);
        g.toggle("require_chart_item", false);
        g.toggle("pause_world_render", true);
        g.toggle("distant_lod", false);
        g.range("distant_lod_alpha", 20.0, 100.0, 5.0, 75.0);
        g.toggle("free_zoom_in", false);
        g.toggle("free_zoom_out", false);
    });

    spec.group("cave", |g| {
        g.toggle("enabled", true);
        g.choice(
            "initial_mode",
            [
                format!("{CHOICE_PREFIX}.underground.off"),
                format!("{CHOICE_PREFIX}.underground.auto"),
                format!("{CHOICE_PREFIX}.underground.full"),
            ],
            1,
        );
        g.range("band_thickness", 4.0, 64.0, 1.0, 30.0);
        g.toggle("flat_shading", false);
        g.range("switch_delay_sec", 0.0, 10.0, 0.5, 1.0);
    });

    spec.group("pins", |g| {
        g.toggle("active", true);
        g.toggle("record_graves", true);
        g.toggle("archive_old_graves", true);
        g.toggle("clear_reached_graves", true);
        g.toggle("merge_groups", false);
        g.toggle("include_muted", false);
        g.toggle("display_coords", true);
        g.range("world_range", 16.0, 2048.0, 16.0, 256.0);
        g.toggle("display_distance", true);
        g.toggle("display_label", true);
        g.range("world_scale", 0.5, 2.0, 0.1, 1.0);
        g.toggle("ephemeral_global", true);
        g.toggle("in_world", true);
        g.toggle("pair_nether_scale", true);
        g.toggle("screen_edge_pointers", false);
        g.range("gaze_cone_deg", 0.0, 45.0, 1.0, 10.0);
        g.toggle("cap_depth_scale", true);
        g.range("hud_scale", 0.5, 2.0, 0.1, 1.0);
        g.range("hud_alpha", 10.0, 100.0, 5.0, 90.0);
        g.range("km_threshold", 0.0, 20000.0, 1000.0, 10000.0);
        g.range("km_decimals", 0.0, 3.0, 1.0, 1.0);
        g.range("world_alpha", 10.0, 100.0, 5.0, 80.0);
        g.choice(
            "share_policy",
            [
                format!("{CHOICE_PREFIX}.share.disabled"),
                format!("{CHOICE_PREFIX}.share.prompt"),
                format!("{CHOICE_PREFIX}.share.accept"),
            ],
            1,
        );
    });

    spec.group("entities", |g| {
        g.toggle("show_players", true);
        g.toggle("show_hostiles", true);
        g.toggle("show_passives", true);
        g.toggle("show_drops", false);
        g.toggle("show_misc", false);
        g.toggle("show_labels", false);
        g.toggle("skip_invisible", true);
        g.choice(
            "player_sprites",
            [
                format!("{CHOICE_PREFIX}.sprite_vis.never"),
                format!("{CHOICE_PREFIX}.sprite_vis.scoreboard"),
                format!("{CHOICE_PREFIX}.sprite_vis.always"),
            ],
            2,
        );
        g.choice(
            "mob_sprites",
            [
                format!("{CHOICE_PREFIX}.sprite_vis.never"),
                format!("{CHOICE_PREFIX}.sprite_vis.scoreboard"),
                format!("{CHOICE_PREFIX}.sprite_vis.always"),
            ],
            2,
        );
        g.range("sprite_scale", 0.5, 2.0, 0.1, 1.0);
        g.toggle("mob_models_3d", false);
        g.toggle("drop_diamonds", true);
        g.toggle("antialiased_blips", true);
        g.choice(
            "blip_design",
            [
                format!("{CHOICE_PREFIX}.blip.round"),
                format!("{CHOICE_PREFIX}.blip.classic"),
            ],
            0,
        );
        g.choice(
            "self_indicator",
            [
                format!("{CHOICE_PREFIX}.self.cross"),
                format!("{CHOICE_PREFIX}.self.blip"),
                format!("{CHOICE_PREFIX}.self.pointer"),
            ],
            2,
        );
        g.range("self_blip_tier", 1.0, 4.0, 1.0, 2.0);
        g.range("label_scale", 0.5, 2.0, 0.1, 1.0);
        g.color("tint_players", 0xF2F5FC);
        g.color("tint_hostiles", 0xF4DC4D);
        g.color("tint_passives", 0xE6D35B);
        g.color("tint_drops", 0xE04B4B);
        g.color("tint_misc", 0xD26CE8);
        g.toggle("depth_dim", true);
        g.range("vertical_span", 5.0, 80.0, 1.0, 20.0);
        g.range("dim_start_offset", 0.0, 64.0, 1.0, 0.0);
    });

    spec.group("overlay", |g| {
        g.range("light_floor", 0.0, 15.0, 1.0, 0.0);
        g.range("light_ceiling", 0.0, 15.0, 1.0, 7.0);
        g.color("light_tint", 0xF4C93B);
    });

    spec.group("archive", |g| {
        g.toggle("split_servers", true);
        g.range("region_budget", 16.0, 256.0, 16.0, 64.0);
        g.choice(
            "pick_strategy",
            [
                format!("{CHOICE_PREFIX}.strategy.unified"),
                format!("{CHOICE_PREFIX}.strategy.confirmed"),
                format!("{CHOICE_PREFIX}.strategy.spawn_linked"),
            ],
            0,
        );
    });

    for entry in spec.build() {
        let key = entry.spec.key.clone();
        if let Err(err) = reg.register_setting(entry.spec) {
            eprintln!("wayfinder: setting {key} failed to register: {err}");
            continue;
        }
        if let Some(category) = entry.category {
            let _ = reg.categorize_setting(&key, &category);
        }
    }
}

/// Typed snapshot of every registered preference.
#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    // hud
    pub hud_visible: bool,
    pub hud_dimension_px: f32,
    pub hud_disc: bool,
    pub hud_anchor: u8,
    pub hud_shift: [f32; 2],
    pub hud_lock_north: bool,
    pub hud_zoom: f32,
    pub hud_pointer_scale: f32,
    pub hud_pointer_alpha: f32,
    pub hud_pointer_hue: u8,
    pub hud_alpha: f32,
    pub hud_lighting: bool,
    pub hud_border_style: u8,
    pub hud_border_tint: u32,
    pub hud_readout_pos: bool,
    pub hud_readout_biome: bool,
    pub hud_readout_light: bool,
    pub hud_readout_time: bool,
    pub hud_readout_angles: bool,
    pub hud_draw_pins: bool,
    pub hud_draw_entities: bool,
    pub hud_chunks: bool,
    pub hud_slime: bool,
    pub hud_light_tint_mode: u8,
    pub hud_center_expanded: bool,
    pub hud_latch_expanded: bool,
    pub hud_require_item: bool,
    pub hud_wide_zoom: bool,
    pub hud_underground_zoom_mult: f32,
    pub hud_expanded_zoom: f32,
    pub hud_cardinal_placement: u8,
    pub hud_cardinal_scale: f32,
    pub hud_cardinal_shadow: u32,
    pub hud_north_shadow: u32,
    pub hud_cardinals_on_top: bool,
    pub hud_hide_on_debug: bool,
    pub hud_hide_on_menu: bool,
    pub hud_unseen_alpha: f32,
    pub hud_readout_bg_alpha: f32,
    pub hud_readout_bg_tint: u32,
    pub hud_smooth_filter: bool,
    pub hud_distant_lod: bool,
    pub hud_readout_align: u8,
    // mapview
    pub elevation_shade: bool,
    pub relief_style: u8,
    pub classic_palette: bool,
    pub classic_biome_tint: bool,
    pub map_lighting: bool,
    pub show_trail: bool,
    pub cursor_coords: bool,
    pub cursor_biome: bool,
    pub show_zoom_controls: bool,
    pub show_zoom_readout: bool,
    pub show_ceiling_readout: bool,
    pub intro_zoom: bool,
    pub menu_distances: bool,
    pub show_players: bool,
    pub show_radar: bool,
    pub map_draw_pins: bool,
    pub local_pin_min_zoom: f32,
    pub map_pointer_hue: u8,
    pub map_chunks: bool,
    pub pin_label_box: bool,
    pub map_pin_scale: f32,
    pub map_slime: bool,
    pub map_light_tint: bool,
    pub map_require_item: bool,
    pub pause_world_render: bool,
    pub map_distant_lod: bool,
    pub map_distant_lod_alpha: f32,
    pub free_zoom_in: bool,
    pub free_zoom_out: bool,
    // cave
    pub cave_enabled: bool,
    pub cave_initial_mode: u8,
    pub cave_band_thickness: u8,
    pub cave_flat_shading: bool,
    pub cave_switch_delay: f64,
    // pins
    pub pins_active: bool,
    pub record_graves: bool,
    pub archive_old_graves: bool,
    pub clear_reached_graves: bool,
    pub merge_pin_groups: bool,
    pub include_muted_pins: bool,
    pub pin_display_coords: bool,
    pub pin_world_range: f32,
    pub pin_display_distance: bool,
    pub pin_display_label: bool,
    pub pin_world_scale: f32,
    pub ephemeral_global: bool,
    pub pins_in_world: bool,
    pub pair_nether_scale: bool,
    pub screen_edge_pointers: bool,
    pub gaze_cone_deg: f32,
    pub cap_depth_scale: bool,
    pub pin_hud_scale: f32,
    pub pin_hud_alpha: f32,
    pub km_threshold: f32,
    pub km_decimals: usize,
    pub pin_world_alpha: f32,
    /// 0 disabled, 1 prompt, 2 auto-accept.
    pub share_policy: u8,
    // entities
    pub ent_players: bool,
    pub ent_hostiles: bool,
    pub ent_passives: bool,
    pub ent_drops: bool,
    pub ent_misc: bool,
    pub ent_labels: bool,
    pub ent_skip_invisible: bool,
    pub ent_player_sprites: u8,
    pub ent_mob_sprites: u8,
    pub ent_sprite_scale: f32,
    pub ent_models_3d: bool,
    pub ent_drop_diamonds: bool,
    pub ent_aa_blips: bool,
    pub ent_blip_design: u8,
    pub ent_self_indicator: u8,
    pub ent_self_blip_tier: u8,
    pub ent_label_scale: f32,
    pub ent_tint_players: u32,
    pub ent_tint_hostiles: u32,
    pub ent_tint_passives: u32,
    pub ent_tint_drops: u32,
    pub ent_tint_misc: u32,
    pub ent_depth_dim: bool,
    pub ent_vertical_span: f32,
    pub ent_dim_start_offset: f32,
    // overlay
    pub light_floor: u8,
    pub light_ceiling: u8,
    pub light_tint: u32,
    // archive
    pub split_servers: bool,
    pub region_budget: usize,
    pub pick_strategy: u8,
}

impl Preferences {
    pub fn load(host: &dyn ClientHost) -> Self {
        let tb = |k: &str, d: bool| host.setting_bool(k).unwrap_or(d);
        let tc = |k: &str, d: u32| host.setting_choice(k).unwrap_or(d);
        let tr = |k: &str, d: f64| host.setting_f64(k).unwrap_or(d);
        let tcol = |k: &str, d: u32| host.setting_color(k).unwrap_or(d);

        let dim_px = match tc("hud.dimension_px", 0) {
            0 => 0.0,
            1 => 96.0,
            2 => 128.0,
            3 => 192.0,
            _ => 256.0,
        };

        Self {
            hud_visible: tb("hud.visible", true),
            hud_dimension_px: dim_px,
            hud_disc: tc("hud.outline_shape", 0) == 1,
            hud_anchor: tc("hud.anchor_corner", 1) as u8,
            hud_shift: [tr("hud.shift_h", 0.0) as f32, tr("hud.shift_v", 0.0) as f32],
            hud_lock_north: tb("hud.lock_north", false),
            hud_zoom: tr("hud.magnification", 1.0) as f32,
            hud_pointer_scale: tr("hud.pointer_scale", 1.5) as f32,
            hud_pointer_alpha: (tr("hud.pointer_alpha", 100.0) as f32 / 100.0).clamp(0.1, 1.0),
            hud_pointer_hue: tc("hud.pointer_hue", 0).min(7) as u8,
            hud_alpha: tr("hud.alpha", 1.0) as f32,
            hud_lighting: tb("hud.use_lighting", true),
            hud_border_style: tc("hud.border_style", 0).min(3) as u8,
            hud_border_tint: tcol("hud.border_tint", 0x6A8CEB),
            hud_readout_pos: tb("hud.readout_pos", true),
            hud_readout_biome: tb("hud.readout_biome", false),
            hud_readout_light: tb("hud.readout_light", false),
            hud_readout_time: tb("hud.readout_time", false),
            hud_readout_angles: tb("hud.readout_angles", false),
            hud_draw_pins: tb("hud.draw_pins", true),
            hud_draw_entities: tb("hud.draw_entities", true),
            hud_chunks: tb("hud.show_chunks", false),
            hud_slime: tb("hud.show_slime", false),
            hud_light_tint_mode: tc("hud.light_tint_mode", 0).min(3) as u8,
            hud_center_expanded: tb("hud.center_when_expanded", false),
            hud_latch_expanded: tb("hud.latch_expanded", false),
            hud_require_item: tb("hud.require_chart_item", false),
            hud_wide_zoom: tb("hud.allow_wide_zoom", false),
            hud_underground_zoom_mult: tr("hud.underground_zoom_mult", 2.0).clamp(1.0, 4.0) as f32,
            hud_expanded_zoom: tr("hud.expanded_zoom", 0.0).clamp(0.0, 6.0) as f32,
            hud_cardinal_placement: tc("hud.cardinal_placement", 1).min(2) as u8,
            hud_cardinal_scale: tr("hud.cardinal_scale", 1.0).clamp(0.5, 2.0) as f32,
            hud_cardinal_shadow: tcol("hud.cardinal_shadow_tint", 0x6485E2),
            hud_north_shadow: tcol("hud.north_shadow_tint", 0x6485E2),
            hud_cardinals_on_top: tb("hud.cardinals_on_top", true),
            hud_hide_on_debug: tb("hud.suppress_on_debug", true),
            hud_hide_on_menu: tb("hud.suppress_on_menu", true),
            hud_unseen_alpha: (tr("hud.unseen_alpha", 50.0) as f32 / 100.0).clamp(0.0, 1.0),
            hud_readout_bg_alpha: (tr("hud.readout_bg_alpha", 40.0) as f32 / 100.0).clamp(0.0, 1.0),
            hud_readout_bg_tint: tcol("hud.readout_bg_tint", 0x0B0D12),
            hud_smooth_filter: tb("hud.smooth_filtering", true),
            hud_distant_lod: tb("hud.distant_lod", false),
            hud_readout_align: tc("hud.readout_align", 0).min(2) as u8,

            elevation_shade: tb("mapview.elevation_shade", true),
            relief_style: tc("mapview.relief_style", 2).min(3) as u8,
            classic_palette: tc("mapview.block_palette", 0) == 1,
            classic_biome_tint: tb("mapview.classic_biome_tint", false),
            map_lighting: tb("mapview.use_lighting", true),
            show_trail: tb("mapview.show_trail", true),
            cursor_coords: tb("mapview.cursor_coords", true),
            cursor_biome: tb("mapview.cursor_biome", true),
            show_zoom_controls: tb("mapview.show_zoom_controls", true),
            show_zoom_readout: tb("mapview.show_zoom_readout", true),
            show_ceiling_readout: tb("mapview.show_ceiling_readout", true),
            intro_zoom: tb("mapview.intro_zoom", true),
            menu_distances: tb("mapview.menu_distances", true),
            show_players: tb("mapview.show_players", true),
            show_radar: tb("mapview.show_radar", true),
            map_draw_pins: tb("mapview.draw_pins", true),
            local_pin_min_zoom: tr("mapview.local_pin_min_zoom", 0.0).clamp(0.0, 3.0) as f32,
            map_pointer_hue: tc("mapview.pointer_hue", 0).min(8) as u8,
            map_chunks: tb("mapview.show_chunks", false),
            pin_label_box: tb("mapview.pin_label_box", true),
            map_pin_scale: tr("mapview.pin_scale", 1.0) as f32,
            map_slime: tb("mapview.show_slime", false),
            map_light_tint: tb("mapview.show_light_tint", false),
            map_require_item: tb("mapview.require_chart_item", false),
            pause_world_render: tb("mapview.pause_world_render", true),
            map_distant_lod: tb("mapview.distant_lod", false),
            map_distant_lod_alpha: (tr("mapview.distant_lod_alpha", 75.0) as f32 / 100.0)
                .clamp(0.2, 1.0),
            free_zoom_in: tb("mapview.free_zoom_in", false),
            free_zoom_out: tb("mapview.free_zoom_out", false),

            cave_enabled: tb("cave.enabled", true),
            cave_initial_mode: tc("cave.initial_mode", 1).min(2) as u8,
            cave_band_thickness: tr("cave.band_thickness", 30.0).round().clamp(4.0, 64.0) as u8,
            cave_flat_shading: tb("cave.flat_shading", false),
            cave_switch_delay: tr("cave.switch_delay_sec", 1.0),

            pins_active: tb("pins.active", true),
            record_graves: tb("pins.record_graves", true),
            archive_old_graves: tb("pins.archive_old_graves", true),
            clear_reached_graves: tb("pins.clear_reached_graves", true),
            merge_pin_groups: tb("pins.merge_groups", false),
            include_muted_pins: tb("pins.include_muted", false),
            pin_display_coords: tb("pins.display_coords", true),
            pin_world_range: tr("pins.world_range", 256.0) as f32,
            pin_display_distance: tb("pins.display_distance", true),
            pin_display_label: tb("pins.display_label", true),
            pin_world_scale: tr("pins.world_scale", 1.0) as f32,
            ephemeral_global: tb("pins.ephemeral_global", true),
            pins_in_world: tb("pins.in_world", true),
            pair_nether_scale: tb("pins.pair_nether_scale", true),
            screen_edge_pointers: tb("pins.screen_edge_pointers", false),
            gaze_cone_deg: tr("pins.gaze_cone_deg", 10.0).clamp(0.0, 45.0) as f32,
            cap_depth_scale: tb("pins.cap_depth_scale", true),
            pin_hud_scale: tr("pins.hud_scale", 1.0).clamp(0.5, 2.0) as f32,
            pin_hud_alpha: (tr("pins.hud_alpha", 90.0) as f32 / 100.0).clamp(0.1, 1.0),
            km_threshold: tr("pins.km_threshold", 10000.0).clamp(0.0, 20000.0) as f32,
            km_decimals: tr("pins.km_decimals", 1.0).round().clamp(0.0, 3.0) as usize,
            pin_world_alpha: (tr("pins.world_alpha", 80.0) as f32 / 100.0).clamp(0.1, 1.0),
            share_policy: tc("pins.share_policy", 1).min(2) as u8,

            ent_players: tb("entities.show_players", true),
            ent_hostiles: tb("entities.show_hostiles", true),
            ent_passives: tb("entities.show_passives", true),
            ent_drops: tb("entities.show_drops", false),
            ent_misc: tb("entities.show_misc", false),
            ent_labels: tb("entities.show_labels", false),
            ent_skip_invisible: tb("entities.skip_invisible", true),
            ent_player_sprites: tc("entities.player_sprites", 2).min(2) as u8,
            ent_mob_sprites: tc("entities.mob_sprites", 2).min(2) as u8,
            ent_sprite_scale: tr("entities.sprite_scale", 1.0).clamp(0.5, 2.0) as f32,
            ent_models_3d: tb("entities.mob_models_3d", false),
            ent_drop_diamonds: tb("entities.drop_diamonds", true),
            ent_aa_blips: tb("entities.antialiased_blips", true),
            ent_blip_design: tc("entities.blip_design", 0).min(1) as u8,
            ent_self_indicator: tc("entities.self_indicator", 2).min(2) as u8,
            ent_self_blip_tier: tr("entities.self_blip_tier", 2.0).round().clamp(1.0, 4.0) as u8,
            ent_label_scale: tr("entities.label_scale", 1.0).clamp(0.5, 2.0) as f32,
            ent_tint_players: tcol("entities.tint_players", 0xF2F5FC),
            ent_tint_hostiles: tcol("entities.tint_hostiles", 0xF4DC4D),
            ent_tint_passives: tcol("entities.tint_passives", 0xE6D35B),
            ent_tint_drops: tcol("entities.tint_drops", 0xE04B4B),
            ent_tint_misc: tcol("entities.tint_misc", 0xD26CE8),
            ent_depth_dim: tb("entities.depth_dim", true),
            ent_vertical_span: tr("entities.vertical_span", 20.0).round().clamp(5.0, 80.0) as f32,
            ent_dim_start_offset: tr("entities.dim_start_offset", 0.0).round().clamp(0.0, 64.0)
                as f32,

            light_floor: tr("overlay.light_floor", 0.0).round().clamp(0.0, 15.0) as u8,
            light_ceiling: tr("overlay.light_ceiling", 7.0).round().clamp(0.0, 15.0) as u8,
            light_tint: tcol("overlay.light_tint", 0xF4C93B),

            split_servers: tb("archive.split_servers", true),
            region_budget: tr("archive.region_budget", 64.0).round().clamp(16.0, 256.0) as usize,
            pick_strategy: tc("archive.pick_strategy", 0).min(2) as u8,
        }
    }

    #[cfg(test)]
    pub fn effective_cave_mode(&self, configured: u8) -> u8 {
        if self.cave_enabled {
            configured.min(2)
        } else {
            0
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            hud_visible: true,
            hud_dimension_px: 0.0,
            hud_disc: false,
            hud_anchor: 1,
            hud_shift: [0.0, 0.0],
            hud_lock_north: false,
            hud_zoom: 1.0,
            hud_pointer_scale: 1.5,
            hud_pointer_alpha: 1.0,
            hud_pointer_hue: 0,
            hud_alpha: 1.0,
            hud_lighting: true,
            hud_border_style: 0,
            hud_border_tint: 0x6A8CEB,
            hud_readout_pos: true,
            hud_readout_biome: false,
            hud_readout_light: false,
            hud_readout_time: false,
            hud_readout_angles: false,
            hud_draw_pins: true,
            hud_draw_entities: true,
            hud_chunks: false,
            hud_slime: false,
            hud_light_tint_mode: 0,
            hud_center_expanded: false,
            hud_latch_expanded: false,
            hud_require_item: false,
            hud_wide_zoom: false,
            hud_underground_zoom_mult: 2.0,
            hud_expanded_zoom: 0.0,
            hud_cardinal_placement: 1,
            hud_cardinal_scale: 1.0,
            hud_cardinal_shadow: 0x6485E2,
            hud_north_shadow: 0x6485E2,
            hud_cardinals_on_top: true,
            hud_hide_on_debug: true,
            hud_hide_on_menu: true,
            hud_unseen_alpha: 0.5,
            hud_readout_bg_alpha: 0.4,
            hud_readout_bg_tint: 0x0B0D12,
            hud_smooth_filter: true,
            hud_distant_lod: false,
            hud_readout_align: 0,
            elevation_shade: true,
            relief_style: 2,
            classic_palette: false,
            classic_biome_tint: false,
            map_lighting: true,
            show_trail: true,
            cursor_coords: true,
            cursor_biome: true,
            show_zoom_controls: true,
            show_zoom_readout: true,
            show_ceiling_readout: true,
            intro_zoom: true,
            menu_distances: true,
            show_players: true,
            show_radar: true,
            map_draw_pins: true,
            local_pin_min_zoom: 0.0,
            map_pointer_hue: 0,
            map_chunks: false,
            pin_label_box: true,
            map_pin_scale: 1.0,
            map_slime: false,
            map_light_tint: false,
            map_require_item: false,
            pause_world_render: true,
            map_distant_lod: false,
            map_distant_lod_alpha: 0.75,
            free_zoom_in: false,
            free_zoom_out: false,
            cave_enabled: true,
            cave_initial_mode: 1,
            cave_band_thickness: 30,
            cave_flat_shading: false,
            cave_switch_delay: 1.0,
            pins_active: true,
            record_graves: true,
            archive_old_graves: true,
            clear_reached_graves: true,
            merge_pin_groups: false,
            include_muted_pins: false,
            pin_display_coords: true,
            pin_world_range: 256.0,
            pin_display_distance: true,
            pin_display_label: true,
            pin_world_scale: 1.0,
            ephemeral_global: true,
            pins_in_world: true,
            pair_nether_scale: true,
            screen_edge_pointers: false,
            gaze_cone_deg: 10.0,
            cap_depth_scale: true,
            pin_hud_scale: 1.0,
            pin_hud_alpha: 0.9,
            km_threshold: 10000.0,
            km_decimals: 1,
            pin_world_alpha: 0.8,
            share_policy: 1,
            ent_players: true,
            ent_hostiles: true,
            ent_passives: true,
            ent_drops: false,
            ent_misc: false,
            ent_labels: false,
            ent_skip_invisible: true,
            ent_player_sprites: 2,
            ent_mob_sprites: 2,
            ent_sprite_scale: 1.0,
            ent_models_3d: false,
            ent_drop_diamonds: true,
            ent_aa_blips: true,
            ent_blip_design: 0,
            ent_self_indicator: 2,
            ent_self_blip_tier: 2,
            ent_label_scale: 1.0,
            ent_tint_players: 0xF2F5FC,
            ent_tint_hostiles: 0xF4DC4D,
            ent_tint_passives: 0xE6D35B,
            ent_tint_drops: 0xE04B4B,
            ent_tint_misc: 0xD26CE8,
            ent_depth_dim: true,
            ent_vertical_span: 20.0,
            ent_dim_start_offset: 0.0,
            light_floor: 0,
            light_ceiling: 7,
            light_tint: 0xF4C93B,
            split_servers: true,
            region_budget: 64,
            pick_strategy: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn underground_mode_defaults_auto_and_obeys_gate() {
        let mut p = Preferences::default();
        assert_eq!(p.cave_initial_mode, 1);
        assert_eq!(p.effective_cave_mode(0), 0);
        assert_eq!(p.effective_cave_mode(2), 2);
        p.cave_enabled = false;
        assert_eq!(p.effective_cave_mode(2), 0);
    }

    #[test]
    fn defaults_match_expected_ux_bounds() {
        let p = Preferences::default();
        assert!(p.hud_visible);
        assert_eq!(p.hud_dimension_px, 0.0);
        assert_eq!(p.cave_band_thickness, 30);
        assert_eq!(p.km_threshold, 10000.0);
        assert_eq!(p.km_decimals, 1);
        assert!((p.pin_hud_alpha - 0.9).abs() < 1e-6);
        assert!((p.pin_world_alpha - 0.8).abs() < 1e-6);
        assert!(p.ephemeral_global);
        assert!((p.ent_vertical_span - 20.0).abs() < 1e-6);
        assert_eq!(p.region_budget, 64);
    }
}
