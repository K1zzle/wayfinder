# Wayfinder

![Wayfinder icon](icon.png)

A client-side Rust mapping mod for Horizon (API 0.2, game 26.4.1) featuring a corner HUD map,
entity radar, fullscreen world chart, underground strata, pin archives, chat link sharing, and
incremental PNG export.

## Features

- **Corner Map (HUD)**: automatic or fixed panel sizes, square or circular silhouette, procedural
  slate-steel beveled / tinted / borderless rims, notched directional chevron, cardinal compass
  letters (`N`/`E`/`S`/`W`), optional readouts (position, biome, light level, formatted clock,
  rounded yaw/pitch, nearest world pin), entity radar with supersampled blips / player faces /
  mob portraits / optional 3D previews, chunk lines, slime-chunk shading, light highlight, and
  clamped pin badges. Automatically hides under F3 or menus when configured.
- **World Chart (`M`)**: default 3 px/block magnification with a wide zoom range (50 px/block to
  1/16 px/block, expandable via settings), smooth wheel zoom and `Ctrl`+wheel stepped ladder,
  panning, rotation, compass reset, chunk lines, slime chunks, light highlight, texture-sampled
  or classic palettes, underground modes (off / auto 5×5 majority roof detection / full column)
  stored in 32-block vertical strata, Nether/End switching, slide-out pin and player drawers,
  right-click context menu, distant LOD background, and cubic ease-out opening zoom.
- **Terrain Capture**: scans nearby client chunks into 512×512 region files (`.wfd` v4 with LZ4
  compression) using a perceptual 16-level light response LUT, smoothstep elevation curves,
  4-tap directional normal relief shading, emissive lift, and stacked fluid/ice/glass overlays.
- **Pins & Groups**: full create/edit/remove workflow with custom labels, glyphs, 16-swatch RGB
  hex palette, local/world scope, mute toggle, turn-on-arrival heading, groups, sorting/filtering,
  grave markers (with 5-second grace period and 4-block reach cleanup plus expired-grave history),
  ephemeral quick markers, 8:1 Overworld/Nether projection, teleport templates, and chat sharing
  via `wayfinder-wp2?` links with confirmation banners.
- **Settings**: grouped under Options → Mods (`hud`, `mapview`, `cave`, `pins`, `entities`,
  `overlay`, `archive`) with English and Polish translations.

## Controls

| Input | Action |
|---|---|
| `Z` | Enlarge corner map |
| `M` | Open / close world chart |
| `U` | Open pin manager |
| `B` | Create pin at current position |
| `N` | Drop quick ephemeral marker |
| `Y` | Open mod preferences |
| `I` / `O` | Zoom in / out |
| `H` | Toggle shortcut card on chart |
| `C` | Focus chart on player |
| `R` | Reset chart rotation to north |
| `Q` / `E` | Rotate chart view |
| Right click | Context actions menu (pin, teleport, copy coordinates) |

While the chart is open, `WASD` or arrow keys pan the view and `Ctrl`+scroll snaps along the zoom
ladder. Shared pins use the query format:

```text
wayfinder-wp2?dim=<encoded>&e=<x>&n=<z>&h=<y>&label=<encoded>&glyph=<encoded>&tint=RRGGBB&turn=0|1&face=<deg>
```

## Storage Layout

All saved data lives inside the mod's `data_files()` directory:

- `config.json` — optional slime seed, custom chart item id, and teleport templates
  (`tp_pos`, `tp_face`, `tp_dim` using `{east}`, `{level}`, `{south}`, `{heading}`, `{dimension}`).
- `worlds/<source>/<dimension>/dimension.json` — per-dimension chart strategy and underground
  preferences.
- `worlds/<source>/<dimension>/maps/<chart>/r.<x>.<z>.wfd` — compressed surface region files
  (and `caves/<stratum>/r.<x>.<z>.wfd` for 32-block underground strata).
- `worlds/<source>/source.json` — singleplayer world fingerprint; a deleted-and-recreated world
  that reuses the same save folder name gets a fresh archive under `worlds/<source>/__g<N>/`
  instead of merging with the old world's tiles.
- `pins/<source>/<chart>/<dimension>.json` — schema v2 pin groups using hex RGB tints.

PNG exports are written atomically to `screenshots/wayfinder_chart_<id>_<timestamp>.png`.

## Building

```sh
cargo horizon-mod check
cargo horizon-mod build
cargo test
```

## License

Released under the [MIT License](LICENSE). Translation strings live in
`assets/wayfinder/lang/en_us.json` and `assets/wayfinder/lang/pl_pl.json`.
