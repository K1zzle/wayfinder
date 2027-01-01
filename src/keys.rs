//! Gameplay key bindings registered with Horizon; keeps familiar default keys under fresh IDs.

use mod_api::{ClientHost, KeyConflictContext, KeyRegistration, Registrar};

use crate::MOD_ID;

pub const ACT_OPEN_CHART: &str = "open_chart";
pub const ACT_PIN_BROWSER: &str = "pin_browser";
pub const ACT_DROP_PIN: &str = "drop_pin";
pub const ACT_OPEN_PREFS: &str = "open_prefs";
pub const ACT_ZOOM_CLOSER: &str = "zoom_closer";
pub const ACT_ZOOM_WIDER: &str = "zoom_wider";
pub const ACT_EXPAND_HUD: &str = "expand_hud";
pub const ACT_FLIP_HUD: &str = "flip_hud";
pub const ACT_FLIP_PINS: &str = "flip_pins";
pub const ACT_FLIP_RADAR: &str = "flip_radar";
pub const ACT_CYCLE_CAVE: &str = "cycle_cave";
pub const ACT_NEXT_GROUP: &str = "next_group";
pub const ACT_QUICK_PIN: &str = "quick_pin";
pub const ACT_SAVE_PNG: &str = "save_png";
pub const ACT_FLIP_CHUNKS: &str = "flip_chunks";
pub const ACT_FLIP_SLIME: &str = "flip_slime";
pub const ACT_CYCLE_LIGHT: &str = "cycle_light";

const BINDING_GROUP: &str = "wayfinder.bind.group";

pub fn register(reg: &mut dyn Registrar) {
    let defs: [(&str, &str, &str); 17] = [
        (ACT_OPEN_CHART, "key.keyboard.m", "wayfinder.bind.open_chart"),
        (
            ACT_PIN_BROWSER,
            "key.keyboard.u",
            "wayfinder.bind.pin_browser",
        ),
        (ACT_DROP_PIN, "key.keyboard.b", "wayfinder.bind.drop_pin"),
        (ACT_OPEN_PREFS, "key.keyboard.y", "wayfinder.bind.open_prefs"),
        (
            ACT_ZOOM_CLOSER,
            "key.keyboard.i",
            "wayfinder.bind.zoom_closer",
        ),
        (
            ACT_ZOOM_WIDER,
            "key.keyboard.o",
            "wayfinder.bind.zoom_wider",
        ),
        (
            ACT_EXPAND_HUD,
            "key.keyboard.z",
            "wayfinder.bind.expand_hud",
        ),
        (
            ACT_FLIP_HUD,
            "key.keyboard.unknown",
            "wayfinder.bind.flip_hud",
        ),
        (
            ACT_FLIP_PINS,
            "key.keyboard.unknown",
            "wayfinder.bind.flip_pins",
        ),
        (
            ACT_FLIP_RADAR,
            "key.keyboard.unknown",
            "wayfinder.bind.flip_radar",
        ),
        (
            ACT_CYCLE_CAVE,
            "key.keyboard.unknown",
            "wayfinder.bind.cycle_cave",
        ),
        (
            ACT_NEXT_GROUP,
            "key.keyboard.unknown",
            "wayfinder.bind.next_group",
        ),
        (ACT_QUICK_PIN, "key.keyboard.n", "wayfinder.bind.quick_pin"),
        (
            ACT_SAVE_PNG,
            "key.keyboard.unknown",
            "wayfinder.bind.save_png",
        ),
        (
            ACT_FLIP_CHUNKS,
            "key.keyboard.unknown",
            "wayfinder.bind.flip_chunks",
        ),
        (
            ACT_FLIP_SLIME,
            "key.keyboard.unknown",
            "wayfinder.bind.flip_slime",
        ),
        (
            ACT_CYCLE_LIGHT,
            "key.keyboard.unknown",
            "wayfinder.bind.cycle_light",
        ),
    ];
    for (id, default_key, label_key) in defs {
        reg.register_key_mapping(
            KeyRegistration::new(id, default_key)
                .label(label_key)
                .category(BINDING_GROUP)
                .context(KeyConflictContext::InGame),
        );
    }
}

/// Returns `true` when the binding was pressed since the last query.
/// Auto-repeats while the key stays held are drained and suppressed, so held keys cannot spam
/// one-shot actions.
pub fn pressed(
    host: &mut dyn ClientHost,
    state: &mut KeyPressState,
    action_id: &'static str,
) -> bool {
    let down = host.is_down(MOD_ID, action_id);
    let was_down = state.held.insert(action_id, down).unwrap_or(false);
    let mut clicked = false;
    while host.consume_click(MOD_ID, action_id) {
        clicked = true;
    }
    clicked && !(down && was_down)
}

/// Per-action held state used to ignore auto-repeat clicks.
#[derive(Default)]
pub struct KeyPressState {
    held: std::collections::HashMap<&'static str, bool>,
}
