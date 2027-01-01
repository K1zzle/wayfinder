//! Per-dimension chart archive selection and underground band defaults.

use serde::{Deserialize, Serialize};

/// Sentinel key for the open-sky surface layer.
pub const SURFACE_LAYER: i32 = i32::MAX;
/// Sentinel key for the full-column underground layer.
pub const FULL_CAVE_LAYER: i32 = i32::MIN;

/// Default chart identifier inside a dimension.
pub const DEFAULT_MAP_ID: &str = "default";
/// Fallback chart identifier when spawn position is not yet known.
pub const UNKNOWN_MAP_ID: &str = "unknown";

/// Strategy for choosing the active chart archive within a dimension.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PickStrategy {
    /// One shared chart (`default`) for the dimension.
    #[default]
    Unified,
    /// Player selects and confirms which chart belongs to this world.
    Confirmed,
    /// Chart bound to the world spawn 64-block cell.
    SpawnLinked,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapMeta {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub spawn_key: Option<[i32; 3]>,
}

impl MapMeta {
    pub fn new(id: &str, name: &str, created_at: u64) -> Self {
        Self {
            id: id.to_owned(),
            name: name.to_owned(),
            created_at,
            spawn_key: None,
        }
    }
}

fn default_maps() -> Vec<MapMeta> {
    vec![MapMeta::new(DEFAULT_MAP_ID, "Default", 0)]
}

fn default_selected() -> Option<String> {
    Some(DEFAULT_MAP_ID.to_owned())
}

fn default_band_depth() -> u8 {
    30
}

/// Stored in `dimension.json` under each `(source, dimension)` folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DimensionConfig {
    pub maps: Vec<MapMeta>,
    pub selected: Option<String>,
    pub mode: PickStrategy,
    /// 0 off, 1 auto, 2 full.
    pub cave_mode_type: u8,
    /// Fixed underground ceiling Y; `None` lets auto-detection pick.
    pub cave_mode_start: Option<i32>,
    pub cave_mode_depth: u8,
    /// Whether the active chart has been explicitly acknowledged in `Confirmed` mode.
    pub confirmed: bool,
    pub surface_only: bool,
}

impl Default for DimensionConfig {
    fn default() -> Self {
        Self {
            maps: default_maps(),
            selected: default_selected(),
            mode: PickStrategy::Unified,
            cave_mode_type: 0,
            cave_mode_start: None,
            cave_mode_depth: default_band_depth(),
            confirmed: true,
            surface_only: false,
        }
    }
}

impl DimensionConfig {
    pub fn ensure(&mut self) {
        let mut seen = std::collections::HashSet::new();
        let mut cleaned = Vec::with_capacity(self.maps.len());
        let old_selected = self.selected.clone();
        let mut remapped: Option<String> = None;
        for mut meta in self.maps.drain(..) {
            let safe_id = crate::identity::sanitize_component(&meta.id);
            if seen.insert(safe_id.clone()) {
                if old_selected.as_deref() == Some(meta.id.as_str()) {
                    remapped = Some(safe_id.clone());
                }
                meta.id = safe_id;
                cleaned.push(meta);
            }
        }
        self.maps = cleaned;
        if self.maps.is_empty() {
            self.maps.push(MapMeta::new(DEFAULT_MAP_ID, "Default", 0));
        }
        self.selected = remapped.or_else(|| {
            self.selected
                .clone()
                .filter(|id| self.maps.iter().any(|m| &m.id == id))
        });
        if self.selected.is_none() {
            self.selected = Some(self.maps[0].id.clone());
        }
        self.cave_mode_type = self.cave_mode_type.min(2);
        self.cave_mode_depth = self.cave_mode_depth.clamp(4, 64);
    }

    pub fn map_id(&self) -> &str {
        self.selected.as_deref().unwrap_or(DEFAULT_MAP_ID)
    }

    pub fn map_name(&self) -> &str {
        self.selected
            .as_ref()
            .and_then(|id| self.maps.iter().find(|m| &m.id == id))
            .map(|m| m.name.as_str())
            .unwrap_or("Default")
    }

    pub fn map_mut(&mut self, id: &str) -> Option<&mut MapMeta> {
        self.maps.iter_mut().find(|m| m.id == id)
    }

    pub fn add_map(&mut self, meta: MapMeta) {
        if let Some(existing) = self.maps.iter_mut().find(|m| m.id == meta.id) {
            *existing = meta;
        } else {
            self.maps.push(meta);
        }
    }

    pub fn map_id_for_spawn(spawn: [i32; 3]) -> String {
        format!(
            "spawn_{}_{}_{}",
            spawn[0] >> 6,
            spawn[1] >> 6,
            spawn[2] >> 6
        )
    }

    pub fn resolve_chart_id(
        &self,
        spawn: Option<[i32; 3]>,
        server_level_id: Option<i32>,
    ) -> String {
        match self.mode {
            PickStrategy::Unified => self.map_id().to_owned(),
            PickStrategy::SpawnLinked => match spawn {
                Some(s) => Self::map_id_for_spawn(s),
                None => UNKNOWN_MAP_ID.to_owned(),
            },
            PickStrategy::Confirmed => match server_level_id {
                Some(id) => format!("level_{id}"),
                None => self.map_id().to_owned(),
            },
        }
    }

    #[cfg(test)]
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec_pretty(self).unwrap_or_else(|_| b"{}".to_vec())
    }

    #[cfg(test)]
    pub fn from_json(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_repairs_empty_or_invalid_selection() {
        let mut cfg = DimensionConfig {
            maps: Vec::new(),
            selected: Some("nope".to_owned()),
            ..DimensionConfig::default()
        };
        cfg.ensure();
        assert_eq!(cfg.maps.len(), 1);
        assert_eq!(cfg.map_id(), DEFAULT_MAP_ID);
        cfg.selected = None;
        cfg.ensure();
        assert_eq!(cfg.map_id(), DEFAULT_MAP_ID);
    }

    #[test]
    fn spawn_key_rounds_down() {
        assert_eq!(
            DimensionConfig::map_id_for_spawn([0, 64, -1]),
            "spawn_0_1_-1"
        );
        assert_eq!(
            DimensionConfig::map_id_for_spawn([127, -65, 64]),
            "spawn_1_-2_1"
        );
    }

    #[test]
    fn strategy_picks_expected_chart_ids() {
        let mut cfg = DimensionConfig {
            mode: PickStrategy::Unified,
            selected: Some(DEFAULT_MAP_ID.to_owned()),
            ..DimensionConfig::default()
        };
        assert_eq!(
            cfg.resolve_chart_id(Some([100, 64, 100]), None),
            DEFAULT_MAP_ID
        );
        cfg.mode = PickStrategy::SpawnLinked;
        assert_eq!(
            cfg.resolve_chart_id(Some([100, 64, 100]), None),
            "spawn_1_1_1"
        );
        assert_eq!(cfg.resolve_chart_id(None, None), UNKNOWN_MAP_ID);
        cfg.mode = PickStrategy::Confirmed;
        assert_eq!(cfg.resolve_chart_id(Some([100, 64, 100]), Some(7)), "level_7");
    }

    #[test]
    fn json_round_trip_fills_defaults() {
        let mut cfg = DimensionConfig::default();
        cfg.add_map(MapMeta::new("level_7", "Creative", 123));
        cfg.mode = PickStrategy::Confirmed;
        let back = DimensionConfig::from_json(&cfg.to_json()).unwrap();
        assert_eq!(back, cfg);
        let partial: DimensionConfig = serde_json::from_str(r#"{"selected":"default"}"#).unwrap();
        assert_eq!(partial.maps.len(), 1);
        assert_eq!(partial.cave_mode_depth, 30);
    }

    #[test]
    fn ensure_sanitizes_dedups_ids_remaps_selected_and_clamps_cave() {
        let mut cfg = DimensionConfig {
            maps: vec![
                MapMeta::new("../evil", "Evil", 1),
                MapMeta::new("../evil", "Dup", 2),
                MapMeta::new("second", "Second", 3),
            ],
            selected: Some("../evil".to_owned()),
            cave_mode_type: 99,
            cave_mode_depth: 2,
            ..DimensionConfig::default()
        };
        cfg.ensure();
        assert_eq!(cfg.maps.len(), 2);
        assert!(!cfg.maps[0].id.contains('/'));
        assert!(!cfg.maps[0].id.contains(".."));
        assert_eq!(cfg.maps[1].id, "second");
        assert_eq!(cfg.selected.as_deref(), Some(cfg.maps[0].id.as_str()));
        assert_eq!(cfg.cave_mode_type, 2);
        assert_eq!(cfg.cave_mode_depth, 4);

        cfg.cave_mode_depth = 200;
        cfg.ensure();
        assert_eq!(cfg.cave_mode_depth, 64);
    }
}
