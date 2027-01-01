//! Spatial coordinate mapping between blocks, chunks, regions, and underground strata.

/// Blocks along one edge of a chunk.
pub const CHUNK_SPAN: i32 = 16;
/// Chunks along one edge of a region (32 × 32 chunks = 512 × 512 blocks).
pub const REGION_SPAN_CHUNKS: i32 = 32;
/// Vertical height of one underground storage stratum (32 blocks).
pub const CAVE_BAND_HEIGHT: i32 = 32;

/// Chunk index containing block coordinate `b`.
pub fn chunk_of(b: i32) -> i32 {
    b.div_euclid(CHUNK_SPAN)
}

/// Region index containing chunk coordinate `c`.
pub fn region_of_chunk(c: i32) -> i32 {
    c.div_euclid(REGION_SPAN_CHUNKS)
}

/// Local chunk coordinate (`0..32`) inside its parent region.
pub fn local_chunk(c: i32) -> i32 {
    c.rem_euclid(REGION_SPAN_CHUNKS)
}

/// Maps an underground ceiling Y onto a 32-block storage stratum key.
/// Surface (`i32::MAX`) and full-column underground (`i32::MIN`) stay sentinel values.
pub fn cave_layer_key(layer: i32) -> i32 {
    if layer == i32::MAX || layer == i32::MIN {
        layer
    } else {
        layer.div_euclid(CAVE_BAND_HEIGHT)
    }
}

/// Lowest and highest Y values covered by a 32-block underground stratum key.
pub fn cave_band_bounds(band_key: i32) -> (i32, i32) {
    let low = band_key.saturating_mul(CAVE_BAND_HEIGHT);
    let high = low.saturating_add(CAVE_BAND_HEIGHT - 1);
    (low, high)
}

/// Identifies a cached region file by stratum key and region coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionKey {
    pub layer: i32,
    pub x: i32,
    pub z: i32,
}

impl RegionKey {
    pub fn new(layer: i32, x: i32, z: i32) -> Self {
        Self { layer, x, z }
    }
}

/// Linear slot (`0..1024`) of a chunk within a region, row-major along Z.
pub fn chunk_slot(local_x: i32, local_z: i32) -> u16 {
    (local_z as u16) * (REGION_SPAN_CHUNKS as u16) + local_x as u16
}

/// Inverse of [`chunk_slot`].
pub fn slot_local(slot: u16) -> (i32, i32) {
    let idx = slot as i32;
    (idx % REGION_SPAN_CHUNKS, idx / REGION_SPAN_CHUNKS)
}

/// Resolves a block position into its region key, chunk slot, and intra-chunk cell index.
pub fn block_in_region(layer: i32, bx: i32, bz: i32) -> (RegionKey, u16, usize) {
    let cx = chunk_of(bx);
    let cz = chunk_of(bz);
    let rx = region_of_chunk(cx);
    let rz = region_of_chunk(cz);
    let lx = local_chunk(cx);
    let lz = local_chunk(cz);
    let slot = chunk_slot(lx, lz);
    let cell = (bz.rem_euclid(CHUNK_SPAN) * CHUNK_SPAN + bx.rem_euclid(CHUNK_SPAN)) as usize;
    (RegionKey::new(layer, rx, rz), slot, cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_coordinates_floor() {
        assert_eq!(chunk_of(-1), -1);
        assert_eq!(chunk_of(-16), -1);
        assert_eq!(chunk_of(-17), -2);
        assert_eq!(region_of_chunk(-1), -1);
        assert_eq!(local_chunk(-1), 31);
        assert_eq!(chunk_of(16), 1);
        assert_eq!(local_chunk(32), 0);
    }

    #[test]
    fn cave_bands_use_32_block_strata() {
        assert_eq!(cave_layer_key(i32::MAX), i32::MAX);
        assert_eq!(cave_layer_key(i32::MIN), i32::MIN);
        assert_eq!(cave_layer_key(0), 0);
        assert_eq!(cave_layer_key(31), 0);
        assert_eq!(cave_layer_key(32), 1);
        assert_eq!(cave_layer_key(-1), -1);
        assert_eq!(cave_layer_key(-32), -1);
        assert_eq!(cave_layer_key(-33), -2);
        assert_eq!(cave_band_bounds(2), (64, 95));
        assert_eq!(cave_band_bounds(-1), (-32, -1));
    }

    #[test]
    fn slots_round_trip() {
        for lz in 0..REGION_SPAN_CHUNKS {
            for lx in 0..REGION_SPAN_CHUNKS {
                let s = chunk_slot(lx, lz);
                assert_eq!(slot_local(s), (lx, lz));
            }
        }
    }

    #[test]
    fn block_maps_to_region_slot_and_cell() {
        let (key, slot, cell) = block_in_region(i32::MAX, -1, 511);
        assert_eq!(key, RegionKey::new(i32::MAX, -1, 0));
        assert_eq!(slot, 1023);
        assert_eq!(cell, 255);
    }
}
