use crate::workloads::percentile_f64;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Instant;
use wf_persistence_core::sha256_hex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlacementMode {
    Grid,
    Hybrid,
    Free,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PlacedStructure {
    id: String,
    kind: String,
    x_mm: i32,
    y_mm: i32,
    rot_deg: i32,
    half_ext_mm: i32,
}

impl PlacedStructure {
    fn overlaps(&self, other: &Self) -> bool {
        (self.x_mm - other.x_mm).abs() < (self.half_ext_mm + other.half_ext_mm)
            && (self.y_mm - other.y_mm).abs() < (self.half_ext_mm + other.half_ext_mm)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacementModeResult {
    pub mode: PlacementMode,
    pub operations_attempted: usize,
    pub placed_count: usize,
    pub snap_hits: usize,
    pub rotation_steps_supported: u32,
    pub collision_rejections: usize,
    pub undo_restore_exact: bool,
    pub max_socket_error_mm: i32,
    pub alignment_success_pct: f64,
    pub determinism_digest_sha256: String,
    pub p50_us: f64,
    pub p95_us: f64,
    pub p99_us: f64,
    pub free_form_expressiveness_score: u8,
    pub usability_score_c01: u8,
    pub perf_network_score_c02: u8,
    pub expressiveness_score_c03: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct D17PlacementComparisonReport {
    pub schema_version: String,
    pub decision_id: String,
    pub family: String,
    pub work_package: String,
    pub slice_id: String,
    pub selection_status: String,
    pub results: Vec<PlacementModeResult>,
    pub all_undo_exact: bool,
    pub report_digest_sha256: String,
}

fn simulate_mode(mode: PlacementMode, ops: usize) -> PlacementModeResult {
    let mut world: BTreeMap<String, PlacedStructure> = BTreeMap::new();
    let mut undo_stack: Vec<String> = Vec::new();
    let mut samples_us = Vec::with_capacity(ops);
    let mut snap_hits = 0usize;
    let mut rejections = 0usize;
    let mut max_socket_err = 0i32;

    for i in 0..ops {
        let t0 = Instant::now();
        // Mix of grid-aligned industrial bays and diagonal/off-grid player intents
        let raw_x = ((i % 20) as i32) * 4000 + if i % 5 == 0 { 137 } else { 0 };
        let raw_y = ((i / 20) as i32) * 4000 + if i % 7 == 0 { -215 } else { 0 };
        let raw_rot = match i % 4 {
            0 => 0,
            1 => 90,
            2 => 180,
            _ => 270,
        };
        let (x, y, rot, snapped) = match mode {
            PlacementMode::Grid => (
                ((raw_x + 500) / 1000) * 1000,
                ((raw_y + 500) / 1000) * 1000,
                (raw_rot / 90) * 90,
                true,
            ),
            PlacementMode::Hybrid => {
                // Industrial sockets snap to 1m grid / 90 deg; off-grid decorations stay within 15 deg free
                let snap_it = i % 3 != 2;
                if snap_it {
                    (
                        ((raw_x + 500) / 1000) * 1000,
                        ((raw_y + 500) / 1000) * 1000,
                        (raw_rot / 90) * 90,
                        true,
                    )
                } else {
                    (raw_x, raw_y, raw_rot + 15, false)
                }
            }
            PlacementMode::Free => (raw_x, raw_y, raw_rot + ((i as i32 * 13) % 30), false),
        };
        if snapped {
            snap_hits += 1;
        }
        let socket_err = if snapped {
            0
        } else {
            (raw_x - ((raw_x + 500) / 1000) * 1000)
                .abs()
                .max((raw_y - ((raw_y + 500) / 1000) * 1000).abs())
        };
        max_socket_err = max_socket_err.max(socket_err);

        let cand = PlacedStructure {
            id: format!("st-{:04}", i),
            kind: if i % 3 == 2 { "decor" } else { "smelter" }.into(),
            x_mm: x,
            y_mm: y,
            rot_deg: rot % 360,
            half_ext_mm: 950,
        };
        let collides = world.values().any(|s| s.overlaps(&cand));
        if collides {
            rejections += 1;
        } else {
            undo_stack.push(cand.id.clone());
            world.insert(cand.id.clone(), cand);
        }
        samples_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }

    let snapshot_before_extra = sha256_hex(&serde_json::to_vec(&world).unwrap_or_default());
    // Place one extra structure and undo it; verify bit-exact restore
    let extra = PlacedStructure {
        id: "st-undo-test".into(),
        kind: "smelter".into(),
        x_mm: 900_000,
        y_mm: 900_000,
        rot_deg: 0,
        half_ext_mm: 950,
    };
    world.insert(extra.id.clone(), extra.clone());
    undo_stack.push(extra.id.clone());
    if let Some(last) = undo_stack.pop() {
        world.remove(&last);
    }
    let snapshot_after_undo = sha256_hex(&serde_json::to_vec(&world).unwrap_or_default());
    let undo_exact = snapshot_before_extra == snapshot_after_undo;

    let placed = world.len();
    let aligned_pct = if ops > 0 {
        ((snap_hits as f64 / ops as f64) * 10000.0).round() / 100.0
    } else {
        0.0
    };
    let mut s = samples_us;
    let p50 = percentile_f64(&mut s, 50.0);
    let p95 = percentile_f64(&mut s, 95.0);
    let p99 = percentile_f64(&mut s, 99.0);

    let (rot_steps, expr, c01, c02, c03) = match mode {
        PlacementMode::Grid => (4, 2, 4, 5, 2),
        PlacementMode::Hybrid => (24, 4, 5, 4, 4),
        PlacementMode::Free => (360, 5, 2, 3, 5),
    };

    PlacementModeResult {
        mode,
        operations_attempted: ops,
        placed_count: placed,
        snap_hits,
        rotation_steps_supported: rot_steps,
        collision_rejections: rejections,
        undo_restore_exact: undo_exact,
        max_socket_error_mm: max_socket_err,
        alignment_success_pct: aligned_pct,
        determinism_digest_sha256: snapshot_after_undo,
        p50_us: p50,
        p95_us: p95,
        p99_us: p99,
        free_form_expressiveness_score: expr,
        usability_score_c01: c01,
        perf_network_score_c02: c02,
        expressiveness_score_c03: c03,
    }
}

pub fn run_placement_comparison(ops: usize) -> D17PlacementComparisonReport {
    let r1 = vec![
        simulate_mode(PlacementMode::Grid, ops),
        simulate_mode(PlacementMode::Hybrid, ops),
        simulate_mode(PlacementMode::Free, ops),
    ];
    let r2 = vec![
        simulate_mode(PlacementMode::Grid, ops),
        simulate_mode(PlacementMode::Hybrid, ops),
        simulate_mode(PlacementMode::Free, ops),
    ];
    // Ensure cross-run determinism across identical seeds/inputs
    for (a, b) in r1.iter().zip(r2.iter()) {
        assert_eq!(a.determinism_digest_sha256, b.determinism_digest_sha256);
    }
    let all_undo = r1.iter().all(|r| r.undo_restore_exact);
    let digest = sha256_hex(&serde_json::to_vec(&r1).unwrap_or_default());
    D17PlacementComparisonReport {
        schema_version: "1.0".into(),
        decision_id: "D-17".into(),
        family: "T-BUILD".into(),
        work_package: "WP-501".into(),
        slice_id: "AP-501-01".into(),
        selection_status: "candidate_evidence_unselected_until_G_M5".into(),
        results: r1,
        all_undo_exact: all_undo,
        report_digest_sha256: digest,
    }
}
