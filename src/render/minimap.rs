//! Corner minimap HUD rendering: backdrop, clipped terrain, radar, pins, compass, and readouts.

use mod_api::{ClientHost, DrawContext, GuiVertex, LightLayer};

use crate::model::waypoint::{Pin, PinAnchor};
use crate::settings::Preferences;
use crate::state::{AtlasState, effective_hud_size, gui_size};
use crate::ui::{marker, nav_arrow};

/// Independently tuned 8-entry pointer palette matching the UX color order.
const POINTER_HUES: [[u8; 3]; 8] = [
    [217, 72, 72],   // crimson
    [63, 166, 92],   // emerald
    [59, 143, 227],  // azure
    [239, 211, 78],  // gold
    [181, 106, 216], // orchid
    [244, 245, 250], // frost
    [21, 22, 28],    // obsidian
    [124, 51, 43],   // rust
];

/// Returns the RGB triple for a pointer hue index (`0..=7`).
pub fn pointer_hue_rgb(index: u8) -> [u8; 3] {
    POINTER_HUES[index.min(7) as usize]
}

pub fn apply_circle_mask(rgba: &mut [u8], size: u32) {
    let Some(pixels) = (size as usize).checked_mul(size as usize) else {
        return;
    };
    let Some(bytes) = pixels.checked_mul(4) else {
        return;
    };
    if size == 0 || rgba.len() < bytes {
        return;
    }
    thread_local! {
        static CACHE: std::cell::RefCell<(u32, Vec<u8>)> = const { std::cell::RefCell::new((0, Vec::new())) };
    }
    CACHE.with(|cell| {
        let mut guard = cell.borrow_mut();
        if guard.0 != size {
            let s = size as f32;
            let r = s * 0.5;
            let mut mask = vec![0u8; (size as usize) * (size as usize)];
            for py in 0..size {
                let dy = py as f32 + 0.5 - r;
                let row = (py as usize) * (size as usize);
                for px in 0..size {
                    let dx = px as f32 + 0.5 - r;
                    let dist = (dx * dx + dy * dy).sqrt();
                    mask[row + px as usize] = if dist > r {
                        0
                    } else if dist > r - 1.0 {
                        ((r - dist).clamp(0.0, 1.0) * 255.0).round() as u8
                    } else {
                        255
                    };
                }
            }
            guard.0 = size;
            guard.1 = mask;
        }
        for (i, &m) in guard.1.iter().enumerate() {
            let a_idx = i * 4 + 3;
            if m == 0 {
                rgba[a_idx] = 0;
            } else if m < 255 {
                rgba[a_idx] = ((rgba[a_idx] as u16 * m as u16 + 127) / 255) as u8;
            }
        }
    });
}

fn rect_fits_circle(rect: [f32; 4], center: [f32; 2], radius: f32) -> bool {
    let limit = (radius - 1.0).max(0.0);
    let limit2 = limit * limit;
    [
        [rect[0], rect[1]],
        [rect[0] + rect[2], rect[1]],
        [rect[0], rect[1] + rect[3]],
        [rect[0] + rect[2], rect[1] + rect[3]],
    ]
    .into_iter()
    .all(|corner| {
        let dx = corner[0] - center[0];
        let dy = corner[1] - center[1];
        dx * dx + dy * dy <= limit2
    })
}

pub fn clamp_to_minimap_scaled(
    pt: [f32; 2],
    center: [f32; 2],
    radius: f32,
    circle: bool,
    scale: f32,
) -> ([f32; 2], bool) {
    let limit = (radius - 4.5 * scale.max(0.5)).max(1.0);
    let dx = pt[0] - center[0];
    let dy = pt[1] - center[1];
    if circle {
        let dist = dx.hypot(dy);
        if dist <= limit {
            (pt, false)
        } else {
            let s = limit / dist;
            ([center[0] + dx * s, center[1] + dy * s], true)
        }
    } else {
        let max = dx.abs().max(dy.abs());
        if max <= limit {
            (pt, false)
        } else {
            let s = limit / max;
            ([center[0] + dx * s, center[1] + dy * s], true)
        }
    }
}

#[cfg(test)]
pub fn clamp_to_minimap(
    pt: [f32; 2],
    center: [f32; 2],
    radius: f32,
    circle: bool,
) -> ([f32; 2], bool) {
    clamp_to_minimap_scaled(pt, center, radius, circle, 1.0)
}

pub fn hud_corner_enum(anchor: u8) -> mod_api::Corner {
    match anchor {
        0 => mod_api::Corner::TopLeft,
        1 => mod_api::Corner::TopRight,
        2 => mod_api::Corner::BottomLeft,
        _ => mod_api::Corner::BottomRight,
    }
}

pub fn hidden_by_f3(host: &dyn ClientHost, prefs: &Preferences, enlarged: bool) -> bool {
    prefs.hud_hide_on_debug
        && host.debug_overlay_visible()
        && (enlarged || !host.native_corner_shown(hud_corner_enum(prefs.hud_anchor)))
}

pub fn hud_visible(host: &dyn ClientHost, st: &AtlasState) -> bool {
    let prefs = &st.settings;
    prefs.hud_visible
        && host.playing()
        && st.source.is_some()
        && host.hud_mode() == mod_api::HudMode::AllVisible
        && st.has_minimap_item(host)
        && host.mod_screen().is_none()
        && (!prefs.hud_hide_on_menu || host.current_screen().is_none())
        && !hidden_by_f3(host, prefs, st.minimap_enlarged)
}

pub fn draw_minimap(host: &dyn ClientHost, draw: &mut dyn DrawContext, st: &AtlasState) {
    if !hud_visible(host, st) {
        return;
    }
    let prefs = &st.settings;
    let Some((track, partial)) = st.capture.interpolated_player(host) else {
        return;
    };
    let [gw, gh] = gui_size(host);
    let size_px = effective_hud_size(prefs.hud_dimension_px, st.minimap_enlarged, gw, gh);
    let size = size_px as f32;
    let [sw, sh] = draw.size();

    let margin = 6.0f32;
    let mut x = match prefs.hud_anchor {
        0 | 2 => margin,
        _ => sw - margin - size,
    };
    let mut y = match prefs.hud_anchor {
        0 | 1 => margin,
        _ => sh - margin - size,
    };
    if st.minimap_enlarged && prefs.hud_center_expanded {
        x = (sw - size) / 2.0;
        y = (sh - size) / 2.0;
    } else {
        x += prefs.hud_shift[0];
        y += prefs.hud_shift[1];
    }
    x = x.clamp((-size).min(sw), sw.max(-size));
    y = y.clamp((-size).min(sh), sh.max(-size));

    let border_style = prefs.hud_border_style.min(3) as u32;
    if border_style != 3 {
        if !prefs.hud_disc {
            draw_box_border(draw, x, y, size, border_style, prefs.hud_border_tint);
        } else {
            draw_disc_border(
                draw,
                x + size / 2.0,
                y + size / 2.0,
                size / 2.0,
                border_style,
                prefs.hud_border_tint,
            );
        }
    }

    let circle = prefs.hud_disc;
    let center = [x + size / 2.0, y + size / 2.0];
    let radius = size / 2.0;
    let zoom = st.minimap_zoom_cur.max(0.05);
    let bpp = 1.0 / zoom.clamp(0.05, 16.0) as f64;
    let undisc_alpha = (prefs.hud_unseen_alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    if undisc_alpha > 0 {
        let backdrop = (undisc_alpha << 24) | 0x000B_0D12;
        if circle {
            fill_circle(draw, center[0], center[1], radius, backdrop);
        } else {
            draw.fill([x, y, size, size], backdrop);
        }
    }
    let layer = crate::model::coords::cave_layer_key(st.layer);
    let rot_deg = if prefs.hud_lock_north {
        0.0
    } else {
        track.yaw + 180.0
    };
    if prefs.hud_distant_lod
        && st.layer == crate::model::selection::SURFACE_LAYER
        && st.far_minimap_ready
    {
        draw.sprite(
            crate::render::texture::FAR_MINIMAP_TEXTURE_ID,
            [0.0, 0.0, 128.0, 128.0],
            [x, y, size, size],
            None,
        );
    }
    st.active_minimap_gpu().draw_view_transformed(
        draw,
        crate::render::region_gpu::RegionDrawView {
            layer,
            center: [track.pos[0], track.pos[2]],
            bpp,
            rotation_deg: rot_deg,
            view_rect: [x, y, size, size],
            circle,
            opacity: prefs.hud_alpha,
        },
    );
    let theta = if prefs.hud_lock_north {
        0.0f64
    } else {
        track.yaw as f64 + 180.0
    }
    .to_radians();
    let (cos, sin) = (theta.cos(), theta.sin());
    let to_screen = |wx: f64, wz: f64| -> [f32; 2] {
        let dx = wx - track.pos[0];
        let dz = wz - track.pos[2];
        let sx = (dx * cos + dz * sin) / bpp;
        let sy = (-dx * sin + dz * cos) / bpp;
        [center[0] + sx as f32, center[1] + sy as f32]
    };
    let marker_half = if prefs.ent_mob_sprites == 2 || prefs.ent_player_sprites == 2 {
        (9.0 * prefs.ent_sprite_scale.clamp(0.5, 2.0)).max(6.0) * 0.5
    } else {
        (4.5 * prefs.ent_sprite_scale.clamp(0.5, 2.0)).max(3.0) * 0.5
    };
    let inside = |pt: [f32; 2]| -> bool {
        let dx = pt[0] - center[0];
        let dy = pt[1] - center[1];
        if circle {
            dx * dx + dy * dy <= (radius - marker_half).max(1.0).powi(2)
        } else {
            dx.abs() <= radius && dy.abs() <= radius
        }
    };

    let clipped = draw.push_clip([x, y, size, size]).is_ok();
    if prefs.hud_chunks {
        crate::render::region_gpu::draw_chunk_grid_transformed(
            draw,
            [track.pos[0], track.pos[2]],
            bpp,
            rot_deg,
            [x, y, size, size],
            circle,
        );
    }
    let compass_on_rim = prefs.hud_cardinal_placement == 2;
    if !prefs.hud_cardinals_on_top && !compass_on_rim {
        draw_cardinals(draw, center, radius, circle, theta, prefs);
    }

    if prefs.show_trail && !st.capture.footprints.is_empty() {
        for point in &st.capture.footprints {
            let pt = to_screen(point[0], point[1]);
            if inside(pt) {
                draw.fill([pt[0] - 1.0, pt[1] - 1.0, 2.0, 2.0], 0xAAEE_F2FA);
            }
        }
    }

    if prefs.hud_draw_entities {
        let is_cave = st.layer != crate::model::selection::SURFACE_LAYER;
        let params = crate::render::radar::RadarDrawParams::minimap(
            track.pos,
            partial,
            is_cave,
            prefs.ent_labels,
        );
        crate::render::radar::draw_radar(
            host,
            draw,
            crate::render::radar::RadarInput {
                dots: &st.capture.radar,
                settings: prefs,
                params: &params,
            },
            to_screen,
            inside,
            |label_rect| !circle || rect_fits_circle(label_rect, center, radius),
        );
    }

    thread_local! {
        static OCCUPIED_PIN_LABELS: std::cell::RefCell<Vec<[f32; 4]>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    if prefs.pins_active && prefs.hud_draw_pins {
        OCCUPIED_PIN_LABELS.with(|cell| {
            let mut occupied = cell.borrow_mut();
            occupied.clear();
            for (wx, wz, pin, cross_tag) in st.scaled_pins_iter() {
                let raw_pt = to_screen(wx, wz);
                let base_scale = prefs.pin_hud_scale;
                let (pt, clamped) =
                    clamp_to_minimap_scaled(raw_pt, center, radius, circle, base_scale);
                let label_owned = if !clamped && prefs.pin_display_label {
                    match (cross_tag, pin.label.is_empty()) {
                        (Some(tag), false) => Some(format!("{tag} {}", pin.label)),
                        (Some(tag), true) => Some(tag.to_owned()),
                        (None, false) => Some(pin.label.clone()),
                        (None, true) => None,
                    }
                } else {
                    None
                };
                let scale = base_scale * if clamped { 0.84 } else { 1.0 };
                let label_ok = match &label_owned {
                    Some(label) if circle => {
                        let tw = draw.text_width(label) * 0.75;
                        let label_rect = [
                            pt[0] - tw / 2.0 - 2.0,
                            pt[1] - 4.5 * scale - 13.0,
                            tw + 4.0,
                            10.0,
                        ];
                        let collides = occupied.iter().any(|r| {
                            r[0] < label_rect[0] + label_rect[2]
                                && label_rect[0] < r[0] + r[2]
                                && r[1] < label_rect[1] + label_rect[3]
                                && label_rect[1] < r[1] + r[3]
                        });
                        let ok = rect_fits_circle(label_rect, center, radius) && !collides;
                        if ok {
                            occupied.push(label_rect);
                        }
                        ok
                    }
                    _ => true,
                };
                let label = if label_ok {
                    label_owned.as_deref()
                } else {
                    None
                };
                let clamp_fade = if clamped { 0.72 } else { 1.0 };
                let muted_fade = if pin.muted { 0.45 } else { 1.0 };
                let a = (prefs.pin_hud_alpha * clamp_fade * muted_fade * 255.0).round() as u32;
                marker(
                    draw,
                    pt,
                    crate::ui::MarkerStyle {
                        color: (a << 24) | (pin.tint & 0x00FF_FFFF),
                        initials: &pin.glyph,
                        scale,
                        death: pin.kind.is_grave(),
                        label,
                        label_background: true,
                    },
                );
            }
        });
    }

    let self_mode = prefs.ent_self_indicator.min(2);
    let self_rgb = prefs.ent_tint_players & 0x00FF_FFFF;
    let yaw_rad = track.yaw.to_radians();
    let dir = if prefs.hud_lock_north {
        [-yaw_rad.sin(), yaw_rad.cos()]
    } else {
        [0.0, -1.0]
    };
    let show_cross = self_mode == 0 && !prefs.hud_lock_north;
    let show_blip = self_mode == 1 && !prefs.hud_lock_north;
    let show_pointer = prefs.hud_lock_north || self_mode == 2;
    if show_cross {
        let arms = [
            [center[0] + 1.0, center[1] - 1.0, 2.0, 2.0],
            [center[0] - 3.0, center[1] - 1.0, 2.0, 2.0],
            [center[0] - 1.0, center[1] - 3.0, 2.0, 2.0],
            [center[0] - 1.0, center[1] + 1.0, 2.0, 2.0],
        ];
        for arm in arms {
            draw.fill(
                [arm[0] - 0.5, arm[1] - 0.5, arm[2] + 1.0, arm[3] + 1.0],
                0xCC0B_0D12,
            );
        }
        for arm in arms {
            draw.fill(arm, 0xFF00_0000 | self_rgb);
        }
    }
    if show_blip {
        let tier = prefs.ent_self_blip_tier.clamp(1, 4);
        let (src, px) = match tier {
            1 => (crate::embedded_sheets::BLIP_D8, 3.6f32),
            2 => (crate::embedded_sheets::BLIP_D10, 4.4f32),
            3 => (crate::embedded_sheets::BLIP_D13, 5.8f32),
            _ => (crate::embedded_sheets::BLIP_D17, 7.2f32),
        };
        draw.sprite(
            crate::render::texture::MARKERS_TEXTURE_ID,
            src,
            [center[0] - px / 2.0, center[1] - px / 2.0, px, px],
            Some(0xFF00_0000 | self_rgb),
        );
    }
    if show_pointer {
        let p_scale = prefs.hud_pointer_scale.clamp(0.25, 4.0);
        let p_rgb = pointer_hue_rgb(prefs.hud_pointer_hue);
        let p_alpha = prefs.hud_pointer_alpha.clamp(0.1, 1.0);
        let shade_col = |a: f32| -> u32 {
            let alpha_byte = (a.clamp(0.0, 1.0) * 255.0).round() as u32;
            (alpha_byte << 24) | 0x000D_1118
        };
        let fill_col = (((p_alpha * 255.0).round() as u32) << 24)
            | ((p_rgb[0] as u32) << 16)
            | ((p_rgb[1] as u32) << 8)
            | p_rgb[2] as u32;
        let scaled = p_scale * 0.5;
        nav_arrow(
            draw,
            [center[0] + 0.5, center[1] + 1.2],
            dir,
            scaled,
            shade_col(p_alpha * 0.45),
        );
        nav_arrow(draw, center, dir, scaled, fill_col);
    }

    if prefs.hud_cardinals_on_top && !compass_on_rim {
        draw_cardinals(draw, center, radius, circle, theta, prefs);
    }

    if clipped {
        let _ = draw.pop_clip();
    }

    if compass_on_rim {
        draw_cardinals(draw, center, radius, circle, theta, prefs);
    }

    let lines = &st.minimap_info_lines;
    if !lines.is_empty() {
        let line_h = 10.0;
        let below = y + size / 2.0 < sh / 2.0;
        let frame_pad = match border_style {
            3 => 2.0,
            2 => 3.0,
            _ => 6.0,
        };
        let rim_pad = if compass_on_rim {
            5.0 * prefs.hud_cardinal_scale.clamp(0.5, 2.0)
        } else {
            0.0
        };
        let bg_a = (prefs.hud_readout_bg_alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
        let bg = (bg_a << 24) | (prefs.hud_readout_bg_tint & 0x00FF_FFFF);
        let paint_line = |draw: &mut dyn DrawContext, line: &str, ty: f32| {
            let width = draw.text_width(line);
            let raw_lx = match prefs.hud_readout_align {
                1 => x + 6.0,
                2 => x + size - 6.0 - width,
                _ => x + (size - width) / 2.0,
            };
            let lx = raw_lx.clamp(1.0, (sw - width - 1.0).max(1.0));
            if ty >= 0.0 && ty + 9.0 <= sh {
                if bg_a > 0 {
                    draw.fill([lx - 1.5, ty - 1.0, width + 3.0, 10.0], bg);
                }
                draw.text(line, [lx, ty], 0xFFF4_F5FA, true);
            }
        };
        let wrap_wide_coords = |draw: &mut dyn DrawContext, line: &str| -> Option<(String, String)> {
            if draw.text_width(line) <= size - 4.0 {
                return None;
            }
            let parts: Vec<&str> = line.split("  ").collect();
            if parts.len() == 3 {
                Some((format!("{}  {}", parts[0], parts[2]), parts[1].to_owned()))
            } else {
                None
            }
        };
        if below {
            let mut ty = y + size + frame_pad + rim_pad;
            for (idx, line) in lines.iter().enumerate() {
                if idx == 0
                    && prefs.hud_readout_pos
                    && let Some((a, b)) = wrap_wide_coords(draw, line)
                {
                    paint_line(draw, &a, ty);
                    ty += line_h;
                    paint_line(draw, &b, ty);
                } else {
                    paint_line(draw, line, ty);
                }
                ty += line_h;
            }
        } else {
            let mut ty = y - frame_pad - rim_pad - 9.0;
            for (idx, line) in lines.iter().enumerate() {
                if idx == 0
                    && prefs.hud_readout_pos
                    && let Some((a, b)) = wrap_wide_coords(draw, line)
                {
                    paint_line(draw, &b, ty);
                    ty -= line_h;
                    paint_line(draw, &a, ty);
                } else {
                    paint_line(draw, line, ty);
                }
                ty -= line_h;
            }
        }
    }
}

fn draw_rect_band(
    draw: &mut dyn DrawContext,
    x: f32,
    y: f32,
    size: f32,
    pad: f32,
    thick: f32,
    argb: u32,
) {
    let outer = size + pad * 2.0;
    let inner_h = (outer - thick * 2.0).max(0.0);
    draw.fill([x - pad, y - pad, outer, thick], argb);
    draw.fill([x - pad, y + size + pad - thick, outer, thick], argb);
    draw.fill([x - pad, y - pad + thick, thick, inner_h], argb);
    draw.fill(
        [x + size + pad - thick, y - pad + thick, thick, inner_h],
        argb,
    );
}

fn draw_box_border(
    draw: &mut dyn DrawContext,
    x: f32,
    y: f32,
    size: f32,
    style: u32,
    tint: u32,
) {
    match style {
        0 => {
            // New slate-steel 4-step bevel palette.
            draw_rect_band(draw, x, y, size, 4.0, 1.0, 0xFF0B_0D12);
            draw_rect_band(draw, x, y, size, 3.0, 1.0, 0xFFAE_B8C6);
            draw_rect_band(draw, x, y, size, 2.0, 1.0, 0xFF77_8190);
            draw_rect_band(draw, x, y, size, 1.0, 1.0, 0xFF0D_1118);
        }
        1 => {
            let c = 0xBA00_0000 | (tint & 0x00FF_FFFF);
            draw_rect_band(draw, x, y, size, 4.0, 4.0, c);
        }
        _ => {
            let c = 0xA400_0000 | (tint & 0x00FF_FFFF);
            draw_rect_band(draw, x, y, size, 1.0, 1.0, c);
        }
    }
}

#[allow(clippy::needless_update)]
fn fill_circle(draw: &mut dyn DrawContext, cx: f32, cy: f32, radius: f32, argb: u32) {
    const SEGMENTS: usize = 64;
    let center = GuiVertex {
        pos: [cx, cy],
        argb,
        ..Default::default()
    };
    let mut tris = [[GuiVertex::default(); 3]; SEGMENTS];
    for (i, tri) in tris.iter_mut().enumerate() {
        let a0 = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        *tri = [
            center,
            GuiVertex {
                pos: [cx + a0.cos() * radius, cy + a0.sin() * radius],
                argb,
                ..Default::default()
            },
            GuiVertex {
                pos: [cx + a1.cos() * radius, cy + a1.sin() * radius],
                argb,
                ..Default::default()
            },
        ];
    }
    draw.triangles(&tris);
}

#[allow(clippy::needless_update)]
fn draw_annulus(draw: &mut dyn DrawContext, cx: f32, cy: f32, r0: f32, r1: f32, argb: u32) {
    let segments = ((r1 * 1.2).ceil() as usize).clamp(48, 128);
    thread_local! {
        static RING_BUF: std::cell::RefCell<Vec<[GuiVertex; 3]>> =
            std::cell::RefCell::new(Vec::with_capacity(256));
    }
    RING_BUF.with(|cell| {
        let mut tris = cell.borrow_mut();
        tris.clear();
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let (s0, c0) = (a0.sin(), a0.cos());
            let (s1, c1) = (a1.sin(), a1.cos());
            let v = |r: f32, s: f32, c: f32| GuiVertex {
                pos: [cx + s * r, cy + c * r],
                argb,
                ..Default::default()
            };
            tris.push([v(r0, s0, c0), v(r1, s0, c0), v(r1, s1, c1)]);
            tris.push([v(r0, s0, c0), v(r1, s1, c1), v(r0, s1, c1)]);
        }
        draw.triangles(&tris);
    });
}

fn draw_disc_border(
    draw: &mut dyn DrawContext,
    cx: f32,
    cy: f32,
    radius: f32,
    style: u32,
    tint: u32,
) {
    match style {
        0 => {
            draw_annulus(draw, cx, cy, radius, radius + 1.0, 0xFF0D_1118);
            draw_annulus(draw, cx, cy, radius + 1.0, radius + 2.0, 0xFF77_8190);
            draw_annulus(draw, cx, cy, radius + 2.0, radius + 3.0, 0xFFAE_B8C6);
            draw_annulus(draw, cx, cy, radius + 3.0, radius + 4.0, 0xFF0B_0D12);
        }
        1 => {
            let c = 0xB8_000000 | (tint & 0x00FF_FFFF);
            draw_annulus(draw, cx, cy, radius, radius + 4.0, c);
        }
        _ => {
            let c = 0x8C_000000 | (tint & 0x00FF_FFFF);
            draw_annulus(draw, cx, cy, radius, radius + 1.0, c);
        }
    }
}

fn draw_cardinals(
    draw: &mut dyn DrawContext,
    center: [f32; 2],
    radius: f32,
    circle: bool,
    theta: f64,
    prefs: &Preferences,
) {
    let placement = prefs.hud_cardinal_placement.min(2);
    if placement == 0 {
        return;
    }
    let (cos, sin) = (theta.cos() as f32, theta.sin() as f32);
    let dirs = [
        ("N", -sin, -cos),
        ("E", cos, -sin),
        ("S", sin, cos),
        ("W", -cos, sin),
    ];
    let scale = prefs.hud_cardinal_scale.clamp(0.5, 2.0);
    let inset = if placement == 1 {
        7.5 * scale
    } else {
        -2.5 * scale
    };
    let edge_r = (radius - inset).max(0.0);
    let shade_std = prefs.hud_cardinal_shadow & 0x00FF_FFFF;
    let shade_north = prefs.hud_north_shadow & 0x00FF_FFFF;
    for (letter, vx, vy) in dirs {
        let pos = if circle {
            [center[0] + vx * edge_r, center[1] + vy * edge_r]
        } else {
            let max = vx.abs().max(vy.abs()).max(1e-3);
            let t = edge_r / max;
            [center[0] + vx * t, center[1] + vy * t]
        };
        let rgb = if letter == "N" { shade_north } else { shade_std };
        if placement == 1 {
            let box_sz = 9.0 * scale;
            draw.fill(
                [
                    pos[0] - box_sz / 2.0,
                    pos[1] - box_sz / 2.0,
                    box_sz,
                    box_sz,
                ],
                0x8C00_0000 | rgb,
            );
        }
        let w = draw.text_width(letter) * scale;
        let lx = pos[0] - w / 2.0;
        let ly = pos[1] - 3.8 * scale;
        draw.text_scaled(
            letter,
            [lx + 0.8 * scale, ly + 0.9 * scale],
            0xFF00_0000 | rgb,
            false,
            scale,
        );
        draw.text_scaled(letter, [lx, ly], 0xFFF4_F5FA, false, scale);
    }
}

pub fn build_info_lines(
    host: &dyn ClientHost,
    prefs: &Preferences,
    track: crate::capture::PlayerTrack,
    st: &AtlasState,
) -> Vec<String> {
    let mut lines = Vec::new();
    let bx = track.pos[0].floor() as i32;
    let by = track.pos[1].floor() as i32;
    let bz = track.pos[2].floor() as i32;
    if prefs.hud_readout_pos {
        lines.push(format!("{bx}  {by}  {bz}"));
    }
    let level = host.level(host.dimension());
    if prefs.hud_readout_biome
        && let Some(level) = level
        && let Some(biome) = level.client_biome(host, [bx, by, bz])
    {
        lines.push(crate::i18n::biome_name(host, &biome));
    }
    if prefs.hud_readout_light
        && let Some(level) = level
    {
        let block = level
            .brightness(host, LightLayer::Block, [bx, by, bz])
            .unwrap_or(0);
        let sky = level
            .brightness(host, LightLayer::Sky, [bx, by, bz])
            .unwrap_or(0);
        lines.push(format!("light block {block} / sky {sky}"));
    }
    if prefs.hud_readout_time
        && let Some(clock) = host.clock()
    {
        let day = clock.day_time.rem_euclid(24000) as f64;
        let hours = (day / 1000.0 + 6.0).rem_euclid(24.0);
        let h = hours.floor() as i32;
        let m = ((hours - hours.floor()) * 60.0).floor() as i32;
        lines.push(format!("time {h:02}:{m:02}"));
    }
    if st.layer != crate::model::selection::SURFACE_LAYER {
        if st.layer == crate::model::selection::FULL_CAVE_LAYER {
            lines.push(crate::i18n::tr(
                host,
                "wayfinder.ui.cave_full",
                "Underground: Full",
            ));
        } else {
            let ls = st.layer.to_string();
            lines.push(crate::i18n::tr_args(
                host,
                "wayfinder.ui.cave_top_y",
                "Ceiling: {0}",
                &[&ls],
            ));
        }
    }
    if prefs.hud_readout_angles {
        let wrap = |a: f32| -> f32 {
            let mut v = a % 360.0;
            if v >= 180.0 {
                v -= 360.0;
            } else if v < -180.0 {
                v += 360.0;
            }
            v
        };
        lines.push(format!(
            "yaw {:.0}° pitch {:.0}°",
            wrap(track.yaw),
            wrap(track.pitch)
        ));
    }
    if prefs.hud_visible
        && prefs.pins_active
        && prefs.hud_draw_pins
        && prefs.pin_display_distance
        && let Some((pin, distance)) = nearest_world_pin(st, track.pos[0], track.pos[2])
    {
        lines.push(format!(
            "{} {}",
            pin.display_text(),
            crate::i18n::format_distance(distance, prefs.km_threshold, prefs.km_decimals)
        ));
    }
    lines
}

fn nearest_world_pin(st: &AtlasState, x: f64, z: f64) -> Option<(&Pin, f32)> {
    let mut best: Option<(&Pin, f32)> = None;
    for pin in st.pins_for_render_iter() {
        if pin.muted || pin.anchor != PinAnchor::World {
            continue;
        }
        let dx = (pin.pos[0] as f64 + 0.5) - x;
        let dz = (pin.pos[2] as f64 + 0.5) - z;
        let dist = (dx * dx + dz * dz).sqrt() as f32;
        if best.as_ref().map(|b| dist < b.1).unwrap_or(true) {
            best = Some((pin, dist));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_mask_clears_corners_keeps_centre() {
        let size = 32u32;
        let mut rgba = vec![255u8; (size * size * 4) as usize];
        for px in rgba.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
        apply_circle_mask(&mut rgba, size);
        let alpha_at = |x: u32, y: u32| rgba[((y * size + x) * 4 + 3) as usize];
        assert_eq!(alpha_at(0, 0), 0);
        assert_eq!(alpha_at(31, 31), 0);
        assert_eq!(alpha_at(16, 16), 255);
        assert!(alpha_at(1, 16) > 0);
    }

    #[test]
    fn circle_mask_empty_buffer_does_not_panic() {
        let mut empty = Vec::new();
        apply_circle_mask(&mut empty, 16);
    }

    #[test]
    fn clamp_to_minimap_keeps_inside_and_projects_edge() {
        let center = [50.0, 50.0];
        let radius = 40.0;
        let (pt, clamped) = clamp_to_minimap([60.0, 40.0], center, radius, false);
        assert!(!clamped);
        assert_eq!(pt, [60.0, 40.0]);

        let (sq, sq_clamped) = clamp_to_minimap([150.0, 50.0], center, radius, false);
        assert!(sq_clamped);
        assert!((sq[0] - 85.5).abs() < 1e-3 && (sq[1] - 50.0).abs() < 1e-3);

        let (ci, ci_clamped) = clamp_to_minimap([150.0, 150.0], center, radius, true);
        assert!(ci_clamped);
        let dist = (ci[0] - center[0]).hypot(ci[1] - center[1]);
        assert!((dist - 35.5).abs() < 1e-3, "dist={dist}");
    }

    #[test]
    fn nearest_world_pin_ignores_distance_cull() {
        let mut st = AtlasState::new();
        let mut pin = Pin::new("Outpost", 1000, 64, 0, 0x00E0_5656);
        pin.anchor = PinAnchor::World;
        st.pin_archive.active_group_mut().pins.push(pin);
        let (found, dist) = nearest_world_pin(&st, 0.5, 0.5).expect("world pin must stay visible");
        assert_eq!(found.label, "Outpost");
        assert!((dist - 1000.0).abs() < 1e-3, "dist={dist}");
    }
}
