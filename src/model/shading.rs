//! Independent terrain shading model: LUT light curve, smoothstep elevation bias,
//! and gradient-normal directional relief.

/// Parameters governing how map terrain pixels are shaded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadeParams {
    /// Apply elevation-based brightness modulation.
    pub elevation_shade: bool,
    /// 0 flat, 1 stepped north/south contrast, 2 directional 4-tap normal, 3 north-south normal.
    pub relief_style: u8,
    /// Apply light attenuation (block/sky light + global floor).
    pub light_shading: bool,
    /// Keep underground maps bright and evenly readable.
    pub flat_caves: bool,
    /// Ambient shadow tint for the active dimension.
    pub shadow_tint: [f32; 3],
    /// Minimum light multiplier from sky/ambient dimension illumination.
    pub ambient_floor: f32,
}

impl Default for ShadeParams {
    fn default() -> Self {
        Self {
            elevation_shade: true,
            relief_style: 2,
            light_shading: true,
            flat_caves: true,
            shadow_tint: [0.58, 0.72, 0.98],
            ambient_floor: 1.0,
        }
    }
}

/// Perceptual 16-level light response lookup table (0 = deep darkness, 15 = full daylight).
const LIGHT_RESPONSE_LUT: [f32; 16] = [
    0.360, 0.388, 0.418, 0.451, 0.486, 0.524, 0.564, 0.606, 0.651, 0.697, 0.745, 0.794, 0.845,
    0.896, 0.948, 1.000,
];

/// Smooth Hermite interpolation clamped to `[0, 1]`.
#[inline]
pub fn smoothstep01(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Returns the light attenuation multiplier for a Minecraft light level (`0..=15`).
pub fn light_lookup(level: u8) -> f32 {
    LIGHT_RESPONSE_LUT[level.min(15) as usize]
}

/// Surface elevation brightness using a smoothstep curve across playable surface heights.
pub fn surface_elevation_gain(y: i32, relief_style: u8) -> f32 {
    let t = smoothstep01((y as f32 + 24.0) / 112.0);
    if relief_style >= 2 {
        0.87 + 0.15 * t
    } else {
        0.72 + 0.40 * t
    }
}

/// Underground elevation brightness for layered or full-column cave maps.
pub fn cave_elevation_gain(
    y: i32,
    floor_y: i32,
    ceiling_y: i32,
    full_column: bool,
    relief_style: u8,
) -> f32 {
    if full_column {
        // Gentle periodic cosine fold every 48 blocks so deep strata remain distinct.
        let phase = (y as f32 / 48.0) * std::f32::consts::PI;
        let wave = 0.5 + 0.5 * phase.cos();
        return 0.32 + 0.68 * wave;
    }
    let thickness = (ceiling_y - floor_y).max(1) as f32;
    let rel = smoothstep01((y - floor_y) as f32 / thickness);
    if relief_style >= 2 {
        0.48 + 0.52 * rel
    } else {
        0.38 + 0.72 * rel
    }
}

/// Height gradients around the sampled cell (`0` when the neighbor is unavailable).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlopeDeltas {
    /// Height difference relative to the north neighbor (`y_here - y_north`).
    pub vertical: i32,
    /// Height difference relative to the north-west neighbor (`y_here - y_nw`).
    pub diagonal: i32,
}

/// Computes directional RGB relief multipliers using a normalized sun vector.
pub fn relief_tint(
    deltas: SlopeDeltas,
    relief_style: u8,
    emissive: bool,
    shadow_tint: [f32; 3],
) -> [f32; 3] {
    match relief_style {
        0 => [1.0, 1.0, 1.0],
        1 => {
            if deltas.vertical > 0 {
                [1.13, 1.13, 1.13]
            } else if deltas.vertical < 0 {
                [0.87, 0.87, 0.87]
            } else {
                [1.0, 1.0, 1.0]
            }
        }
        style => {
            let dz = -(deltas.vertical as f32);
            let dx = if style == 2 {
                (deltas.vertical - deltas.diagonal) as f32
            } else {
                0.0
            };
            // Normalized surface normal pointing upward along +Y.
            let inv_len = 1.0 / (dx * dx + 1.44 + dz * dz).sqrt();
            let nx = dx * inv_len;
            let ny = 1.2 * inv_len;
            let nz = dz * inv_len;

            // Sun angled slightly from the north-west sky.
            const LX: f32 = -0.22;
            const LY: f32 = 0.77;
            const LZ: f32 = -0.61;
            let diffuse = (nx * LX + ny * LY + nz * LZ).clamp(0.0, 1.0);

            if emissive {
                let lift = 0.94 + 0.16 * diffuse;
                [lift, lift, lift]
            } else {
                let ambient = 0.20;
                let fill = 0.48;
                let direct = 0.64 * diffuse;
                [
                    shadow_tint[0] * ambient + fill + direct,
                    shadow_tint[1] * ambient + fill + direct,
                    shadow_tint[2] * ambient + fill + direct,
                ]
            }
        }
    }
}

/// Evaluates the full RGB shading multiplier for one terrain pixel.
pub fn shade_multiplier(
    params: &ShadeParams,
    light: u8,
    y: i32,
    deltas: SlopeDeltas,
    emissive: bool,
    cave_band: Option<(i32, i32, bool, i32)>,
) -> [f32; 3] {
    let mut rgb = [1.0f32; 3];
    if params.light_shading && !emissive {
        let local = if light == 0 { 0.0 } else { light_lookup(light) };
        let lum = if cave_band.is_some() && params.flat_caves {
            1.0
        } else {
            local.max(params.ambient_floor)
        };
        rgb = [rgb[0] * lum, rgb[1] * lum, rgb[2] * lum];
    }
    if params.elevation_shade {
        let gain = match cave_band {
            Some((floor_y, ceil_y, full, _)) => {
                cave_elevation_gain(y, floor_y, ceil_y, full, params.relief_style)
            }
            None => surface_elevation_gain(y, params.relief_style),
        };
        rgb = [rgb[0] * gain, rgb[1] * gain, rgb[2] * gain];
    }
    if params.relief_style > 0 {
        let r = relief_tint(deltas, params.relief_style, emissive, params.shadow_tint);
        rgb = [rgb[0] * r[0], rgb[1] * r[1], rgb[2] * r[2]];
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_lut_is_monotonic_with_expected_endpoints() {
        assert!((light_lookup(0) - 0.36).abs() < 1e-4);
        assert!((light_lookup(15) - 1.0).abs() < 1e-6);
        for lv in 0..15 {
            assert!(light_lookup(lv) < light_lookup(lv + 1));
        }
    }

    #[test]
    fn elevation_curve_brightens_higher_terrain() {
        let low = surface_elevation_gain(-24, 2);
        let mid = surface_elevation_gain(32, 2);
        let high = surface_elevation_gain(120, 2);
        assert!(low < mid && mid < high);
        assert!((low - 0.87).abs() < 1e-5);
        assert!((high - 1.02).abs() < 1e-5);

        let step_low = surface_elevation_gain(-24, 1);
        let step_high = surface_elevation_gain(120, 1);
        assert!((step_low - 0.72).abs() < 1e-5);
        assert!((step_high - 1.12).abs() < 1e-5);
    }

    #[test]
    fn zero_light_falls_back_to_ambient_floor() {
        let day = ShadeParams {
            light_shading: true,
            elevation_shade: false,
            relief_style: 0,
            ambient_floor: 1.0,
            ..ShadeParams::default()
        };
        let night = ShadeParams {
            ambient_floor: 0.36,
            ..day
        };
        assert!((shade_multiplier(&day, 0, 64, SlopeDeltas::default(), false, None)[0] - 1.0).abs() < 1e-5);
        assert!((shade_multiplier(&night, 0, 64, SlopeDeltas::default(), false, None)[0] - 0.36).abs() < 1e-5);
        assert!((shade_multiplier(&night, 15, 64, SlopeDeltas::default(), false, None)[0] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn directional_relief_tints_shadow_and_distinguishes_slopes() {
        let flat = relief_tint(SlopeDeltas::default(), 2, false, [0.58, 0.72, 0.98]);
        let sunlit = relief_tint(
            SlopeDeltas {
                vertical: 2,
                diagonal: 2,
            },
            2,
            false,
            [0.58, 0.72, 0.98],
        );
        let shaded = relief_tint(
            SlopeDeltas {
                vertical: -2,
                diagonal: -2,
            },
            2,
            false,
            [0.58, 0.72, 0.98],
        );
        assert!(flat[2] > flat[0]);
        assert!(sunlit[0] > flat[0] && flat[0] > shaded[0]);
    }

    #[test]
    fn cave_elevation_is_smooth_and_bounded() {
        let low = cave_elevation_gain(40, 40, 72, false, 2);
        let high = cave_elevation_gain(72, 40, 72, false, 2);
        assert!(low < high);
        assert!((low - 0.48).abs() < 1e-5);
        assert!((high - 1.0).abs() < 1e-5);

        let a = cave_elevation_gain(0, -64, 320, true, 2);
        let b = cave_elevation_gain(24, -64, 320, true, 2);
        assert!(a > b && b >= 0.31);
    }
}
