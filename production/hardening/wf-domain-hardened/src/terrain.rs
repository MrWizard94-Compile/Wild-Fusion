use std::collections::BTreeMap;
use wf_world_core::{validate_local_edit, GENERATOR_VERSION, global_height_mm};

pub const CUMULATIVE_EDIT_CAP_MM: i32 = 2_000;
const REGION_EDGE_M: i32 = 256;
const SAMPLE_STEP_M: i32 = 4;

/// Hardened LOCAL_EDIT map enforcing both per-edit bounds AND cumulative per-coordinate cap
/// while synchronizing shared x=256m seam vertices across R(0,0) and R(1,0).
pub struct HardenedLocalEditMap {
    side: usize,
    r0: Vec<i32>,
    r1: Vec<i32>,
    deltas: BTreeMap<(i32, i32), i32>,
}

impl HardenedLocalEditMap {
    pub fn new(seed: u64) -> Self {
        let side = (REGION_EDGE_M / SAMPLE_STEP_M + 1) as usize;
        let mut r0 = vec![0i32; side * side];
        let mut r1 = vec![0i32; side * side];
        for iy in 0..side {
            for ix in 0..side {
                let wx0 = ix as i32 * SAMPLE_STEP_M;
                let wy = iy as i32 * SAMPLE_STEP_M;
                let wx1 = REGION_EDGE_M + ix as i32 * SAMPLE_STEP_M;
                r0[iy * side + ix] = global_height_mm(seed, GENERATOR_VERSION, wx0, wy);
                r1[iy * side + ix] = global_height_mm(seed, GENERATOR_VERSION, wx1, wy);
            }
        }
        Self { side, r0, r1, deltas: BTreeMap::new() }
    }

    pub fn delta_at(&self, wx: i32, wy: i32) -> i32 {
        self.deltas.get(&(wx, wy)).copied().unwrap_or(0)
    }

    pub fn apply_edit(&mut self, wx: i32, wy: i32, delta_mm: i32) -> Result<i32, String> {
        let valid = validate_local_edit(delta_mm)?;
        let prev = self.delta_at(wx, wy);
        let next = prev
            .checked_add(valid)
            .ok_or_else(|| "CUMULATIVE_EDIT_OVERFLOW".to_string())?;
        if next.abs() > CUMULATIVE_EDIT_CAP_MM {
            return Err(format!("CUMULATIVE_EDIT_DEPTH_EXCEEDED:{}mm", next.abs()));
        }
        self.deltas.insert((wx, wy), next);
        let iy = (wy / SAMPLE_STEP_M) as usize;
        if iy < self.side {
            if wx <= REGION_EDGE_M && wx >= 0 {
                let ix = (wx / SAMPLE_STEP_M) as usize;
                if ix < self.side {
                    self.r0[iy * self.side + ix] += valid;
                }
            }
            if wx >= REGION_EDGE_M && wx <= REGION_EDGE_M * 2 {
                let ix = ((wx - REGION_EDGE_M) / SAMPLE_STEP_M) as usize;
                if ix < self.side {
                    self.r1[iy * self.side + ix] += valid;
                }
            }
        }
        Ok(next)
    }

    pub fn seam_mismatch_count(&self) -> usize {
        let mut mismatches = 0usize;
        for iy in 0..self.side {
            if self.r0[iy * self.side + (self.side - 1)] != self.r1[iy * self.side] {
                mismatches += 1;
            }
        }
        mismatches
    }
}
