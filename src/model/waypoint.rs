//! Map pins, groups, JSON v2 persistence under `pins/`, and chat sharing (`wayfinder-wp2?`).

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// World border limits in blocks.
pub const COORD_FLOOR: i32 = -30_000_000;
pub const COORD_CEIL: i32 = 30_000_000;

pub(crate) fn clamp_coord(v: i32) -> i32 {
    v.clamp(COORD_FLOOR, COORD_CEIL)
}

/// Default pin tint (warm crimson-red).
pub const BASE_PIN_COLOR: u32 = 0xE0_5656;

/// Independently curated 16-swatch pin palette spanning standard recognizable hues.
pub const PIN_SWATCHES: [u32; 16] = [
    0x16_181E, // charcoal black
    0x26_408B, // deep indigo
    0x1F_7A3A, // forest green
    0x1E_7E85, // deep teal
    0xA8_2D35, // dark crimson
    0x7B_3A9E, // royal plum
    0xDE_9826, // amber gold
    0xA6_AAB5, // silver grey
    0x56_5C68, // slate grey
    0x4F_7DF2, // sky blue
    0x54_D166, // bright mint
    0x4D_CFD4, // aqua cyan
    0xE0_5656, // coral red
    0xDA_63E6, // orchid magenta
    0xF2_DB4D, // sunlit yellow
    0xF5_F6FA, // frost white
];

/// Selects a swatch deterministically from `seed` (used for newly created pins).
pub fn pick_swatch(seed: u64) -> u32 {
    PIN_SWATCHES[(seed as usize) % PIN_SWATCHES.len()]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinKind {
    #[default]
    Marker,
    Grave,
    ExpiredGrave,
    Ephemeral,
}

impl PinKind {
    /// Drawn with the grave marker sprite.
    pub fn is_grave(self) -> bool {
        matches!(self, Self::Grave | Self::ExpiredGrave)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinAnchor {
    #[default]
    Local,
    World,
}

fn default_pin_tint() -> u32 {
    BASE_PIN_COLOR
}

fn default_true() -> bool {
    true
}

fn serialize_hex_rgb<S>(color: &u32, ser: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let hex = format!("{:06X}", color & 0x00FF_FFFF);
    ser.serialize_str(&hex)
}

fn deserialize_hex_rgb<'de, D>(de: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(de)?;
    parse_hex_rgb(&raw)
        .ok_or_else(|| serde::de::Error::custom(format!("invalid hex RGB tint: {raw}")))
}

pub fn parse_hex_rgb(raw: &str) -> Option<u32> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

pub fn format_hex_rgb(color: u32) -> String {
    format!("{:06X}", color & 0x00FF_FFFF)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pin {
    pub label: String,
    pub glyph: String,
    pub pos: [i32; 3],
    #[serde(default = "default_true")]
    pub use_level: bool,
    #[serde(
        default = "default_pin_tint",
        serialize_with = "serialize_hex_rgb",
        deserialize_with = "deserialize_hex_rgb"
    )]
    pub tint: u32,
    pub muted: bool,
    pub kind: PinKind,
    pub anchor: PinAnchor,
    pub turn_on_arrival: bool,
    pub heading: i32,
    pub goal: bool,
    pub created: u64,
}

impl Default for Pin {
    fn default() -> Self {
        Self {
            label: String::new(),
            glyph: String::new(),
            pos: [0, 0, 0],
            use_level: true,
            tint: BASE_PIN_COLOR,
            muted: false,
            kind: PinKind::Marker,
            anchor: PinAnchor::Local,
            turn_on_arrival: false,
            heading: 0,
            goal: false,
            created: 0,
        }
    }
}

impl Pin {
    pub fn new(label: &str, x: i32, y: i32, z: i32, tint: u32) -> Self {
        Self {
            label: label.to_owned(),
            glyph: derive_glyph(label),
            pos: [clamp_coord(x), clamp_coord(y), clamp_coord(z)],
            tint: tint & 0x00FF_FFFF,
            ..Self::default()
        }
    }

    /// Creates a grave pin: world-visible, marked as a navigation goal, dark tint.
    pub fn grave(x: i32, y: i32, z: i32, created: u64) -> Self {
        Self {
            label: "Grave marker".to_owned(),
            glyph: "G".to_owned(),
            pos: [clamp_coord(x), clamp_coord(y), clamp_coord(z)],
            use_level: true,
            tint: 0x16_181E,
            muted: false,
            kind: PinKind::Grave,
            anchor: PinAnchor::World,
            turn_on_arrival: false,
            heading: 0,
            goal: true,
            created,
        }
    }

    pub fn display_text(&self) -> &str {
        if self.label.is_empty() {
            &self.glyph
        } else {
            &self.label
        }
    }
}

/// Derives a single-character glyph from a pin label (first alphanumeric character, uppercased).
pub fn derive_glyph(label: &str) -> String {
    label
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "M".to_owned())
}

/// Prefix for Wayfinder v2 chat-shared pins.
pub const SHARE_PREFIX: &str = "wayfinder-wp2?";

fn strip_formatting_and_ctl(raw: &str) -> String {
    let mut clean = String::with_capacity(raw.len());
    let mut iter = raw.chars();
    while let Some(c) = iter.next() {
        if c == '§' {
            let _ = iter.next();
        } else if !c.is_control() {
            clean.push(c);
        }
    }
    clean
}

fn percent_encode(raw: &str) -> String {
    let clean = strip_formatting_and_ctl(raw);
    let mut out = String::with_capacity(clean.len());
    for byte in clean.bytes() {
        let safe = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.');
        if safe {
            out.push(byte as char);
        } else {
            out.push('%');
            let hi = b"0123456789ABCDEF"[(byte >> 4) as usize] as char;
            let lo = b"0123456789ABCDEF"[(byte & 0x0F) as usize] as char;
            out.push(hi);
            out.push(lo);
        }
    }
    out
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_nibble(bytes[i + 1]), hex_nibble(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn validate_dim_token(raw: &str) -> Option<String> {
    let token = raw.split_whitespace().next()?;
    let cleaned: String = token.chars().filter(|c| !c.is_control()).collect();
    if cleaned.is_empty() || cleaned.len() > 128 {
        return None;
    }
    let normalized = if cleaned.contains(':') {
        cleaned
    } else {
        format!("minecraft:{cleaned}")
    };
    if normalized.len() > 128 {
        return None;
    }
    let (ns, path) = normalized.split_once(':')?;
    if ns.is_empty() || path.is_empty() || path.contains(':') {
        return None;
    }
    let ns_ok = ns
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'-'));
    let path_ok = path.bytes().all(|b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'-' | b'/')
    });
    (ns_ok && path_ok).then_some(normalized)
}

fn trim_encoded_to_budget(encoded: &str, max_len: usize) -> &str {
    let bytes = encoded.as_bytes();
    let mut i = 0usize;
    let mut last_ok = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if i + 3 > max_len {
                break;
            }
            i += 3;
            last_ok = i;
        } else {
            let next = encoded[i..]
                .chars()
                .next()
                .map(|c| i + c.len_utf8())
                .unwrap_or(bytes.len());
            if next > max_len {
                break;
            }
            i = next;
            last_ok = i;
        }
    }
    &encoded[..last_ok]
}

/// Encodes a pin into the v2 chat exchange format:
/// `wayfinder-wp2?dim=<enc>&e=<x>&n=<z>&h=<y>&label=<enc>&glyph=<enc>&tint=RRGGBB&turn=0|1&face=<deg>`.
pub fn encode_share_link(pin: &Pin, dimension: &str) -> String {
    // Only a valid dimension id is shared; fall back to the overworld instead of emitting
    // characters the receiver would reject.
    let dim_clean = validate_dim_token(dimension).unwrap_or_else(|| "minecraft:overworld".to_owned());
    let dim_enc = percent_encode(&dim_clean);
    let h_part = if pin.use_level {
        pin.pos[1].to_string()
    } else {
        String::new()
    };
    let glyph_clean: String = strip_formatting_and_ctl(&pin.glyph).chars().take(3).collect();
    let glyph_enc = percent_encode(&glyph_clean);
    let tint_hex = format_hex_rgb(pin.tint);
    let turn_flag = if pin.turn_on_arrival { '1' } else { '0' };
    let tail_part = format!("&glyph={glyph_enc}&tint={tint_hex}&turn={turn_flag}&face={}", pin.heading);
    let make_head = |with_dim: bool| -> String {
        let dim_part = if with_dim {
            format!("dim={dim_enc}&")
        } else {
            String::new()
        };
        format!(
            "{SHARE_PREFIX}{dim_part}e={}&n={}&h={h_part}&label=",
            pin.pos[0], pin.pos[2]
        )
    };
    let mut head_part = make_head(true);
    if head_part.len() + tail_part.len() > 255 {
        // Exotic long dimension ids no longer fit the chat limit; omit dim so the receiver
        // uses its current dimension rather than sending an over-long, unparseable link.
        head_part = make_head(false);
    }
    let label_enc = percent_encode(&pin.label);
    let full = format!("{head_part}{label_enc}{tail_part}");
    if full.len() <= 255 {
        return full;
    }
    let budget = 255usize.saturating_sub(head_part.len() + tail_part.len());
    let clipped = trim_encoded_to_budget(&label_enc, budget);
    // Trim trailing lone replacement char if byte boundary sliced a UTF-8 char.
    let decoded = percent_decode(clipped);
    let safe_label = decoded.trim_end_matches('\u{FFFD}');
    let re_enc = percent_encode(safe_label);
    let final_enc = if re_enc.len() <= budget {
        re_enc
    } else {
        let mut end = safe_label.chars().count();
        loop {
            let sub: String = safe_label.chars().take(end).collect();
            let e = percent_encode(&sub);
            if e.len() <= budget || end == 0 {
                break e;
            }
            end -= 1;
        }
    };
    format!("{head_part}{final_enc}{tail_part}")
}

/// Parses a `wayfinder-wp2?...` message from plain chat text.
/// Rejects older formats strictly.
pub fn decode_share_link(line: &str) -> Option<(Pin, Option<String>)> {
    let start = line.find(SHARE_PREFIX)?;
    let query_full = &line[start + SHARE_PREFIX.len()..];
    let query = query_full.split_whitespace().next()?;

    let mut dim_raw: Option<&str> = None;
    let mut east: Option<i32> = None;
    let mut north: Option<i32> = None;
    let mut level_raw: Option<&str> = None;
    let mut label_raw: Option<&str> = None;
    let mut glyph_raw: Option<&str> = None;
    let mut tint_raw: Option<&str> = None;
    let mut turn = false;
    let mut heading = 0i32;

    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        match k {
            "dim" => dim_raw = Some(v),
            "e" => east = v.parse::<i32>().ok().map(clamp_coord),
            "n" => north = v.parse::<i32>().ok().map(clamp_coord),
            "h" => level_raw = Some(v),
            "label" => label_raw = Some(v),
            "glyph" => glyph_raw = Some(v),
            "tint" => tint_raw = Some(v),
            "turn" => turn = v == "1",
            "face" => {
                heading = v
                    .parse::<i32>()
                    .map(|h| h.rem_euclid(360))
                    .unwrap_or(0)
            }
            _ => {}
        }
    }

    let x = east?;
    let z = north?;
    let (y, use_level) = match level_raw {
        Some("") | None => (0, false),
        Some(raw) => (raw.parse::<i32>().ok().map(clamp_coord)?, true),
    };
    let clean_field = |raw: &str, max_chars: usize| -> String {
        strip_formatting_and_ctl(&percent_decode(raw))
            .chars()
            .take(max_chars)
            .collect::<String>()
            .trim()
            .to_owned()
    };
    let label = label_raw.map(|r| clean_field(r, 64)).unwrap_or_default();
    let glyph = glyph_raw.map(|r| clean_field(r, 3)).unwrap_or_default();
    let tint = tint_raw.and_then(parse_hex_rgb).unwrap_or(BASE_PIN_COLOR);
    let target_dim = dim_raw.and_then(|r| validate_dim_token(&percent_decode(r)));

    let mut pin = Pin::new(&label, x, y, z, tint);
    if !glyph.is_empty() {
        pin.glyph = glyph;
    }
    pin.use_level = use_level;
    pin.turn_on_arrival = turn;
    pin.heading = heading;
    Some((pin, target_dim))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PinGroup {
    pub title: String,
    pub pins: Vec<Pin>,
}

impl Default for PinGroup {
    fn default() -> Self {
        Self {
            title: "Default".to_owned(),
            pins: Vec::new(),
        }
    }
}

impl PinGroup {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            pins: Vec::new(),
        }
    }
}

fn default_schema_version() -> u32 {
    2
}

/// Persisted v2 pin archive for a single `(source, map, dimension)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PinArchive {
    #[serde(default = "default_schema_version")]
    pub version: u32,
    pub active_group: String,
    pub groups: Vec<PinGroup>,
}

impl Default for PinArchive {
    fn default() -> Self {
        Self {
            version: 2,
            active_group: "Default".to_owned(),
            groups: vec![PinGroup::default()],
        }
    }
}

impl PinArchive {
    pub fn active_group_index(&mut self) -> usize {
        if self.groups.is_empty() {
            self.groups.push(PinGroup::default());
        }
        if let Some(idx) = self.groups.iter().position(|g| g.title == self.active_group) {
            return idx;
        }
        self.active_group = self.groups[0].title.clone();
        0
    }

    pub fn active_group_mut(&mut self) -> &mut PinGroup {
        let idx = self.active_group_index();
        &mut self.groups[idx]
    }

    pub fn find_group(&self, title: &str) -> Option<&PinGroup> {
        self.groups.iter().find(|g| g.title == title)
    }

    pub fn find_group_mut(&mut self, title: &str) -> Option<&mut PinGroup> {
        self.groups.iter_mut().find(|g| g.title == title)
    }

    #[cfg(test)]
    pub fn visible_pins(&self, merge_groups: bool, include_muted: bool) -> Vec<&Pin> {
        let mut out = Vec::new();
        if merge_groups {
            for group in &self.groups {
                for pin in &group.pins {
                    if include_muted || !pin.muted {
                        out.push(pin);
                    }
                }
            }
        } else if let Some(group) = self.find_group(&self.active_group) {
            for pin in &group.pins {
                if include_muted || !pin.muted {
                    out.push(pin);
                }
            }
        }
        out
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
    fn coords_clamp_to_world_border() {
        let p = Pin::new("Far", 40_000_000, 50_000_000, -40_000_000, BASE_PIN_COLOR);
        assert_eq!(p.pos, [COORD_CEIL, COORD_CEIL, COORD_FLOOR]);
        let g = Pin::grave(i32::MIN, i32::MAX, 123, 0);
        assert_eq!(g.pos, [COORD_FLOOR, COORD_CEIL, 123]);
    }

    #[test]
    fn derive_glyph_uses_first_alnum() {
        assert_eq!(derive_glyph("Base"), "B");
        assert_eq!(derive_glyph("my cool base"), "M");
        assert_eq!(derive_glyph("  "), "M");
    }

    #[test]
    fn json_v2_round_trip_and_hex_tint() {
        let mut archive = PinArchive::default();
        archive
            .active_group_mut()
            .pins
            .push(Pin::new("Home", 10, 64, 20, PIN_SWATCHES[1]));
        archive.groups.push(PinGroup {
            title: "Mining".to_owned(),
            pins: vec![Pin::grave(5, 30, -9, 42)],
        });
        archive.active_group = "Mining".to_owned();
        let json = String::from_utf8(archive.to_json()).unwrap();
        assert!(json.contains("\"version\": 2"));
        assert!(json.contains("\"active_group\": \"Mining\""));
        assert!(json.contains("\"tint\": \"26408B\""));
        assert!(json.contains("\"kind\": \"grave\""));
        assert!(json.contains("\"anchor\": \"world\""));
        assert!(json.contains("\"goal\": true"));

        let mut back = PinArchive::from_json(json.as_bytes()).unwrap();
        assert_eq!(back.groups.len(), 2);
        assert_eq!(back.active_group_mut().title, "Mining");
        assert_eq!(back.active_group_mut().pins[0].kind, PinKind::Grave);
        assert_eq!(back.visible_pins(false, false).len(), 1);
        assert_eq!(back.visible_pins(true, false).len(), 2);
    }

    #[test]
    fn defaults_fill_missing_v2_fields() {
        let pin: Pin = serde_json::from_str(r#"{"label":"Camp","pos":[1,0,2]}"#).unwrap();
        assert!(pin.use_level);
        assert_eq!(pin.tint, BASE_PIN_COLOR);
        assert_eq!(pin.kind, PinKind::Marker);
        assert_eq!(pin.anchor, PinAnchor::Local);
    }

    #[test]
    fn grave_kinds_identified() {
        assert!(PinKind::Grave.is_grave());
        assert!(PinKind::ExpiredGrave.is_grave());
        assert!(!PinKind::Marker.is_grave());
        assert!(!PinKind::Ephemeral.is_grave());
    }

    #[test]
    fn missing_active_group_falls_back() {
        let mut archive = PinArchive {
            version: 2,
            active_group: "Gone".to_owned(),
            groups: vec![PinGroup::new("First")],
        };
        assert_eq!(archive.active_group_mut().title, "First");
        assert_eq!(archive.active_group, "First");
    }

    #[test]
    fn share_link_v2_round_trips_and_rejects_legacy() {
        let mut pin = Pin::new("A&B=C%:*", 4, 70, -9, PIN_SWATCHES[12]);
        pin.glyph = "H§a!".to_owned();
        pin.turn_on_arrival = true;
        pin.heading = 45;
        let encoded = encode_share_link(&pin, "minecraft:overworld");
        assert!(encoded.starts_with(SHARE_PREFIX));
        assert!(encoded.contains("tint=E05656"));
        assert!(encoded.contains("turn=1"));
        assert!(encoded.contains("face=45"));
        assert!(encoded.contains("h=70"));
        let (parsed, dim) = decode_share_link(&format!("<Steve> {encoded}")).unwrap();
        assert_eq!(parsed.label, "A&B=C%:*");
        assert_eq!(parsed.glyph, "H!");
        assert_eq!(parsed.pos, [4, 70, -9]);
        assert!(parsed.use_level);
        assert_eq!(parsed.tint, PIN_SWATCHES[12]);
        assert!(parsed.turn_on_arrival);
        assert_eq!(parsed.heading, 45);
        assert_eq!(dim.as_deref(), Some("minecraft:overworld"));

        // Older colon-delimited protocol must be rejected.
        let legacy = format!("{}-wp:Base:B:1:2:3:0:false:0:overworld", "wayfinder");
        assert!(decode_share_link(&legacy).is_none());
    }

    #[test]
    fn share_link_v2_handles_empty_level_and_custom_dim() {
        let line = "wayfinder-wp2?dim=mod%3Aabyss&e=-120&n=44&h=&label=Cavern&glyph=CV&tint=1E7E85&turn=0&face=0";
        let (pin, dim) = decode_share_link(line).unwrap();
        assert!(!pin.use_level);
        assert_eq!(pin.pos, [-120, 0, 44]);
        assert_eq!(pin.tint, 0x1E_7E85);
        assert_eq!(dim.as_deref(), Some("mod:abyss"));
    }

    #[test]
    fn share_link_v2_handles_malformed_utf8_and_long_labels() {
        let (pin, dim) =
            decode_share_link("wayfinder-wp2?dim=&e=0&n=0&h=0&label=%FF%FE&glyph=A&tint=E05656&turn=0&face=0")
                .unwrap();
        assert!(!pin.label.is_empty());
        assert_eq!(pin.glyph, "A");
        assert_eq!(dim, None);

        let long_pin = Pin::new(&"ą".repeat(400), 1, 2, 3, PIN_SWATCHES[0]);
        let encoded = encode_share_link(&long_pin, "minecraft:overworld");
        assert!(encoded.len() <= 255, "len={}", encoded.len());
        assert!(decode_share_link(&encoded).is_some());

        let (trimmed, _) =
            decode_share_link("wayfinder-wp2?e=1&n=2&h=3&label=Base&glyph=%20%20&tint=123456&turn=0&face=0")
                .unwrap();
        assert_eq!(trimmed.glyph, "B");

        let (_, dim_bad) =
            decode_share_link("wayfinder-wp2?dim=mod%3Aa%3Ab&e=1&n=2&h=3&label=X&glyph=X&tint=123456&turn=0&face=0")
                .unwrap();
        assert_eq!(dim_bad, None);
    }

    #[test]
    fn share_link_stays_bounded_with_long_dimension_and_strips_formatting() {
        let mut pin = Pin::new("Base", 10, 64, -20, PIN_SWATCHES[3]);
        pin.glyph = "ABCDEFGH".to_owned();
        let long_dim = format!("a:{}", "/".repeat(120));
        let link = encode_share_link(&pin, &long_dim);
        assert!(link.len() <= 255, "len={}", link.len());
        // The over-long dimension cannot fit, so it is omitted instead of overflowing chat.
        assert!(!link.contains("dim="));
        let (back, dim) = decode_share_link(&link).unwrap();
        assert_eq!(dim, None);
        assert_eq!(back.glyph, "ABC");

        let line = "wayfinder-wp2?dim=minecraft%3Aoverworld&e=1&n=2&h=3&label=%C2%A7cBase&glyph=A&tint=123456&turn=0&face=-90";
        let (parsed, dim) = decode_share_link(line).unwrap();
        assert!(!parsed.label.contains('§'));
        assert_eq!(parsed.label, "Base");
        assert_eq!(parsed.heading, 270);
        assert_eq!(dim.as_deref(), Some("minecraft:overworld"));
    }
}
