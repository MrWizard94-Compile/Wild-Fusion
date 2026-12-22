use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, VecDeque};
use wf_content_core::CatalogManifest;

pub const GENERATOR_VERSION: &str = "wf-worldgen/1.0";
pub const BIOME_TEMPERATE_FOREST: &str = "biome.temperate_forest";
pub const SCOPE_M6: &str = "M6";
pub const MAX_REGEN_ATTEMPTS: usize = 8;
pub const MAX_BUILD_SLOPE_PERMILLE: i32 = 268; // ~15 deg
pub const WET_GROUND_THRESHOLD_MM: i32 = 5_500;
pub const FP_EXTENT_M: i32 = 1024;
pub const FP_REGION_EDGE_M: i32 = 256;
pub const STARTER_WALK_RADIUS_M: i32 = 180;
pub const REMOTE_MIN_M: i32 = 250;
pub const REMOTE_MAX_M: i32 = 450;

pub const M6_DEPOSIT_SPECS: &[(&str, u64, u64, u64, u64, &str)] = &[
    ("resource.wood", 80, 240, 2, 3, "bounded_regrowth"),
    ("resource.stone", 120, 400, 3, 2, "finite"),
    ("resource.iron_ore", 100, 600, 2, 3, "finite"),
    ("resource.copper_ore", 80, 400, 2, 3, "finite"),
    ("resource.coal", 150, 600, 3, 3, "finite"),
    ("resource.scrap", 40, 120, 2, 4, "finite"),
];

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{:02x}", b);
    }
    out
}

pub fn substream_u64(seed: u64, version: &str, stream: &str, a: i64, b: i64) -> u64 {
    let mut hasher = Sha256::new();
    hasher.update(seed.to_be_bytes());
    hasher.update(b"|");
    hasher.update(version.as_bytes());
    hasher.update(b"|");
    hasher.update(stream.as_bytes());
    hasher.update(b"|");
    hasher.update(a.to_be_bytes());
    hasher.update(b"|");
    hasher.update(b.to_be_bytes());
    let d = hasher.finalize();
    u64::from_be_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]])
}

pub fn substream_range_u64(seed: u64, version: &str, stream: &str, a: i64, b: i64, lo: u64, hi: u64) -> u64 {
    if lo >= hi {
        return lo;
    }
    lo + (substream_u64(seed, version, stream, a, b) % (hi - lo + 1))
}

/// Global integer-quantized lattice corner height in millimeters (independent of region boundaries).
fn lattice_height_mm(seed: u64, version: &str, gx: i64, gy: i64, cell_m: i64) -> i32 {
    let s = substream_u64(seed, version, &format!("terrain_lat_{}", cell_m), gx, gy);
    let amp = if cell_m >= 128 { 10_000i64 } else { 3_600i64 };
    ((s % (amp as u64 * 2 + 1)) as i64 - amp) as i32
}

fn bilinear_layer_mm(seed: u64, version: &str, wx_m: i32, wy_m: i32, cell_m: i32) -> i32 {
    let gx = wx_m.div_euclid(cell_m) as i64;
    let gy = wy_m.div_euclid(cell_m) as i64;
    let fx = wx_m.rem_euclid(cell_m) as i64;
    let fy = wy_m.rem_euclid(cell_m) as i64;
    let c = cell_m as i64;

    let h00 = lattice_height_mm(seed, version, gx, gy, c) as i64;
    let h10 = lattice_height_mm(seed, version, gx + 1, gy, c) as i64;
    let h01 = lattice_height_mm(seed, version, gx, gy + 1, c) as i64;
    let h11 = lattice_height_mm(seed, version, gx + 1, gy + 1, c) as i64;

    let ix0 = (h00 * (c - fx) + h10 * fx) / c;
    let ix1 = (h01 * (c - fx) + h11 * fx) / c;
    ((ix0 * (c - fy) + ix1 * fy) / c) as i32
}

/// Pure global integer heightfield (millimeters). Seam vertices at identical global (wx_m, wy_m)
/// always return identical values regardless of region load order.
pub fn global_height_mm(seed: u64, version: &str, wx_m: i32, wy_m: i32) -> i32 {
    let base = 11_000i32;
    let macro_l = bilinear_layer_mm(seed, version, wx_m, wy_m, 128);
    let detail_l = bilinear_layer_mm(seed, version, wx_m, wy_m, 32);
    // Gentle regional bias so roughly 4-8% of random seeds hit wet-ground/steep-slope feasibility checks naturally.
    let seed_bias = (substream_u64(seed, version, "seed_basin_bias", 0, 0) % 100) as i32;
    let bias_mm = if seed_bias < 6 { -4_600 } else { 0 };
    (base + macro_l + detail_l + bias_mm).clamp(0, 60_000)
}

pub fn is_wet_ground(seed: u64, version: &str, wx_m: i32, wy_m: i32) -> bool {
    global_height_mm(seed, version, wx_m, wy_m) < WET_GROUND_THRESHOLD_MM
}

/// Computes worst-case rise/run slope in permille (1000 * rise / run) over the 4 axial neighbors.
pub fn max_slope_permille(seed: u64, version: &str, wx_m: i32, wy_m: i32, step_m: i32) -> i32 {
    let h0 = global_height_mm(seed, version, wx_m, wy_m) as i64;
    let run_mm = (step_m.max(1) as i64) * 1000;
    let neighbors = [
        (wx_m + step_m, wy_m),
        (wx_m - step_m, wy_m),
        (wx_m, wy_m + step_m),
        (wx_m, wy_m - step_m),
    ];
    let mut best = 0i64;
    for (nx, ny) in neighbors {
        let dh = (global_height_mm(seed, version, nx, ny) as i64 - h0).abs();
        let pm = (dh * 1000) / run_mm;
        if pm > best {
            best = pm;
        }
    }
    best as i32
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositNode {
    pub deposit_id: String,
    pub item_id: String,
    pub wx_m: i32,
    pub wy_m: i32,
    pub initial_capacity: u64,
    pub remaining_capacity: u64,
    pub yield_per_action: u64,
    pub action_seconds: u64,
    pub renewal: String,
    pub is_remote: bool,
    pub region_rx: i32,
    pub region_ry: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoiInstance {
    pub poi_id: String,
    pub kind: String,
    pub wx_m: i32,
    pub wy_m: i32,
    pub reward_item: Option<String>,
    pub reward_qty: u64,
    pub finite_per_instance: bool,
    pub region_rx: i32,
    pub region_ry: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildPad {
    pub pad_id: String,
    pub wx_m: i32,
    pub wy_m: i32,
    pub radius_m: i32,
    pub slope_permille: i32,
    pub elevation_mm: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionBaseline {
    pub region_id: String,
    pub rx: i32,
    pub ry: i32,
    pub edge_m: i32,
    pub generator_version: String,
    pub biome_id: String,
    pub west_seam_sha256: String,
    pub east_seam_sha256: String,
    pub north_seam_sha256: String,
    pub south_seam_sha256: String,
    pub height_grid_sha256: String,
    pub deposits: Vec<DepositNode>,
    pub pois: Vec<PoiInstance>,
    pub baseline_sha256: String,
}

fn seam_line_hash(seed: u64, version: &str, axis: char, fixed_coord: i32, start: i32, edge_m: i32) -> String {
    let mut hasher = Sha256::new();
    let step = 4;
    let mut t = 0;
    while t <= edge_m {
        let (wx, wy) = if axis == 'x' {
            (fixed_coord, start + t)
        } else {
            (start + t, fixed_coord)
        };
        hasher.update(wx.to_be_bytes());
        hasher.update(wy.to_be_bytes());
        hasher.update(global_height_mm(seed, version, wx, wy).to_be_bytes());
        t += step;
    }
    sha256_hex(hasher.finalize().as_slice())
}

/// Deterministic region baseline generation purely from global coordinates (load-order independent).
pub fn generate_region_baseline(
    seed: u64,
    version: &str,
    rx: i32,
    ry: i32,
    edge_m: i32,
    catalog_items: &[String],
) -> RegionBaseline {
    let x0 = rx * edge_m;
    let y0 = ry * edge_m;
    let x1 = x0 + edge_m;
    let y1 = y0 + edge_m;

    let mut grid_hasher = Sha256::new();
    let step = 8;
    let mut gy = y0;
    while gy <= y1 {
        let mut gx = x0;
        while gx <= x1 {
            grid_hasher.update(gx.to_be_bytes());
            grid_hasher.update(gy.to_be_bytes());
            grid_hasher.update(global_height_mm(seed, version, gx, gy).to_be_bytes());
            gx += step;
        }
        gy += step;
    }
    let height_grid_sha256 = sha256_hex(grid_hasher.finalize().as_slice());

    let west_seam_sha256 = seam_line_hash(seed, version, 'x', x0, y0, edge_m);
    let east_seam_sha256 = seam_line_hash(seed, version, 'x', x1, y0, edge_m);
    let south_seam_sha256 = seam_line_hash(seed, version, 'y', y0, x0, edge_m);
    let north_seam_sha256 = seam_line_hash(seed, version, 'y', y1, x0, edge_m);

    // Deterministic region-local deposits keyed solely by (seed, version, rx, ry, idx).
    let mut deposits = Vec::new();
    for (idx, (item_id, cap_lo, cap_hi, ypa, secs, renewal)) in M6_DEPOSIT_SPECS.iter().enumerate() {
        if !catalog_items.is_empty() && !catalog_items.iter().any(|c| c == item_id) {
            continue;
        }
        let ox = substream_range_u64(seed, version, &format!("dep_x_{}", idx), rx as i64, ry as i64, 16, (edge_m - 16).max(16) as u64) as i32;
        let oy = substream_range_u64(seed, version, &format!("dep_y_{}", idx), rx as i64, ry as i64, 16, (edge_m - 16).max(16) as u64) as i32;
        let cap = substream_range_u64(seed, version, &format!("dep_cap_{}", idx), rx as i64, ry as i64, *cap_lo, *cap_hi);
        deposits.push(DepositNode {
            deposit_id: format!("dep:s{}:r{}_{}:{}", seed, rx, ry, item_id.trim_start_matches("resource.")),
            item_id: (*item_id).to_string(),
            wx_m: x0 + ox,
            wy_m: y0 + oy,
            initial_capacity: cap,
            remaining_capacity: cap,
            yield_per_action: *ypa,
            action_seconds: *secs,
            renewal: (*renewal).to_string(),
            is_remote: false,
            region_rx: rx,
            region_ry: ry,
        });
    }

    let mut pois = Vec::new();
    if rx == 0 && ry == 0 {
        let scrap_qty = substream_range_u64(seed, version, "poi_wreck_qty", rx as i64, ry as i64, 8, 20);
        pois.push(PoiInstance {
            poi_id: format!("poi:s{}:r{}_{}:salvage_wreck:0", seed, rx, ry),
            kind: "poi.salvage_wreck".to_string(),
            wx_m: x0 + 96,
            wy_m: y0 + 168,
            reward_item: Some("resource.scrap".to_string()),
            reward_qty: scrap_qty,
            finite_per_instance: true,
            region_rx: rx,
            region_ry: ry,
        });
        pois.push(PoiInstance {
            poi_id: format!("poi:s{}:r{}_{}:survey_landmark:0", seed, rx, ry),
            kind: "poi.survey_landmark".to_string(),
            wx_m: x0 + 188,
            wy_m: y0 + 72,
            reward_item: None,
            reward_qty: 0,
            finite_per_instance: false,
            region_rx: rx,
            region_ry: ry,
        });
    }

    let mut base = RegionBaseline {
        region_id: format!("reg:{}_{}", rx, ry),
        rx,
        ry,
        edge_m,
        generator_version: version.to_string(),
        biome_id: BIOME_TEMPERATE_FOREST.to_string(),
        west_seam_sha256,
        east_seam_sha256,
        north_seam_sha256,
        south_seam_sha256,
        height_grid_sha256,
        deposits,
        pois,
        baseline_sha256: String::new(),
    };
    let canonical = serde_json::to_vec(&base).unwrap_or_default();
    base.baseline_sha256 = sha256_hex(&canonical);
    base
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedAttempt {
    pub attempt: usize,
    pub spawn_x_m: i32,
    pub spawn_y_m: i32,
    pub accepted: bool,
    pub reason_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedEvaluation {
    pub seed: u64,
    pub generator_version: String,
    pub biome_id: String,
    pub status: String, // "passed" | "rejected"
    pub attempts_recorded: usize,
    pub silent_reroll: bool,
    pub rejection_reason: Option<String>,
    pub spawn_x_m: Option<i32>,
    pub spawn_y_m: Option<i32>,
    pub starter_resource_sites: BTreeMap<String, usize>,
    pub remote_deposit_dist_m: Option<u32>,
    pub build_pads_count: usize,
    pub disjoint_routes_ok: bool,
    pub poi_count: usize,
    pub seam_order_match: bool,
    pub combined_baseline_sha256: Option<String>,
    pub attempts: Vec<SeedAttempt>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSeedManifest {
    pub schema_version: String,
    pub output_id: String,
    pub generator_version: String,
    pub biome_id: String,
    pub scope: String,
    pub content_catalog_sha256: String,
    pub extent_m: i32,
    pub region_edge_m: i32,
    pub max_regen_attempts: usize,
    pub silent_reroll: bool,
    pub total_seeds: usize,
    pub passed_seeds: usize,
    pub rejected_seeds: usize,
    pub rejected_seed_ids: Vec<u64>,
    pub load_order_parity_all_passed: bool,
    pub seed_manifest_sha256: String,
    pub seeds: Vec<SeedEvaluation>,
}

fn manhattan_approx_dist(x0: i32, y0: i32, x1: i32, y1: i32) -> u32 {
    let dx = (x1 - x0).unsigned_abs() as u64;
    let dy = (y1 - y0).unsigned_abs() as u64;
    isqrt_u64(dx * dx + dy * dy) as u32
}

pub fn isqrt_u64(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Checks whether two internally vertex-disjoint 4-neighbor paths exist on a 16x16 traversability grid
/// between start cell and target cell using two-pass BFS with forbidden intermediate vertices.
fn has_two_disjoint_routes(seed: u64, version: &str, sx: i32, sy: i32, tx: i32, ty: i32) -> bool {
    let step = 32;
    let grid_n = 32i32; // 0..1024m
    let to_cell = |v: i32| v.clamp(0, FP_EXTENT_M - 1) / step;
    let sc = (to_cell(sx), to_cell(sy));
    let tc = (to_cell(tx), to_cell(ty));
    if sc == tc {
        return true;
    }

    let passable = |cx: i32, cy: i32| -> bool {
        if cx < 0 || cy < 0 || cx >= grid_n || cy >= grid_n {
            return false;
        }
        let wx = cx * step + step / 2;
        let wy = cy * step + step / 2;
        max_slope_permille(seed, version, wx, wy, 8) <= 625
    };

    let bfs = |blocked: &[(i32, i32)]| -> Option<Vec<(i32, i32)>> {
        let mut q = VecDeque::new();
        let mut prev: BTreeMap<(i32, i32), (i32, i32)> = BTreeMap::new();
        q.push_back(sc);
        prev.insert(sc, sc);
        while let Some((cx, cy)) = q.pop_front() {
            if (cx, cy) == tc {
                let mut path = Vec::new();
                let mut cur = tc;
                while cur != sc {
                    path.push(cur);
                    cur = prev[&cur];
                }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nc = (cx + dx, cy + dy);
                if nc != tc && blocked.contains(&nc) {
                    continue;
                }
                if prev.contains_key(&nc) {
                    continue;
                }
                if nc == tc || passable(nc.0, nc.1) {
                    prev.insert(nc, (cx, cy));
                    q.push_back(nc);
                }
            }
        }
        None
    };

    if let Some(p1) = bfs(&[]) {
        let inner: Vec<(i32, i32)> = p1.into_iter().filter(|c| *c != tc).collect();
        bfs(&inner).is_some()
    } else {
        false
    }
}

pub fn evaluate_single_seed(seed: u64, version: &str, catalog_items: &[String]) -> SeedEvaluation {
    let mut attempts = Vec::new();
    let mut accepted_spawn: Option<(i32, i32)> = None;
    let mut last_reason = String::from("UNSPECIFIED");

    for attempt in 0..MAX_REGEN_ATTEMPTS {
        let ox = substream_range_u64(seed, version, "spawn_x", attempt as i64, 0, 192, 320) as i32;
        let oy = substream_range_u64(seed, version, "spawn_y", attempt as i64, 0, 192, 320) as i32;
        let wet = is_wet_ground(seed, version, ox, oy);
        let slope = max_slope_permille(seed, version, ox, oy, 8);
        if wet {
            last_reason = "WET_GROUND_SPAWN_BLOCK".to_string();
            attempts.push(SeedAttempt {
                attempt: attempt + 1,
                spawn_x_m: ox,
                spawn_y_m: oy,
                accepted: false,
                reason_code: Some(last_reason.clone()),
            });
            continue;
        }
        if slope > MAX_BUILD_SLOPE_PERMILLE {
            last_reason = "SPAWN_SLOPE_EXCEEDED".to_string();
            attempts.push(SeedAttempt {
                attempt: attempt + 1,
                spawn_x_m: ox,
                spawn_y_m: oy,
                accepted: false,
                reason_code: Some(last_reason.clone()),
            });
            continue;
        }
        attempts.push(SeedAttempt {
            attempt: attempt + 1,
            spawn_x_m: ox,
            spawn_y_m: oy,
            accepted: true,
            reason_code: None,
        });
        accepted_spawn = Some((ox, oy));
        break;
    }

    let Some((sx, sy)) = accepted_spawn else {
        return SeedEvaluation {
            seed,
            generator_version: version.to_string(),
            biome_id: BIOME_TEMPERATE_FOREST.to_string(),
            status: "rejected".to_string(),
            attempts_recorded: attempts.len(),
            silent_reroll: false,
            rejection_reason: Some(last_reason),
            spawn_x_m: None,
            spawn_y_m: None,
            starter_resource_sites: BTreeMap::new(),
            remote_deposit_dist_m: None,
            build_pads_count: 0,
            disjoint_routes_ok: false,
            poi_count: 0,
            seam_order_match: false,
            combined_baseline_sha256: None,
            attempts,
        };
    };

    // Place 2 independent starter sites per essential raw item within STARTER_WALK_RADIUS_M
    // + 1 remote deposit at REMOTE_MIN_M..=REMOTE_MAX_M.
    let mut starter_counts = BTreeMap::new();
    for (idx, (item_id, _, _, _, _, _)) in M6_DEPOSIT_SPECS.iter().enumerate() {
        let mut count = 0usize;
        for site in 0..2 {
            let dx = substream_range_u64(seed, version, &format!("sdep_dx_{}_{}", idx, site), 0, 0, 24, 110) as i32;
            let dy = substream_range_u64(seed, version, &format!("sdep_dy_{}_{}", idx, site), 0, 0, 24, 110) as i32;
            let sign_x = if (substream_u64(seed, version, &format!("sx_{}_{}", idx, site), 0, 0) & 1) == 0 { 1 } else { -1 };
            let sign_y = if (substream_u64(seed, version, &format!("sy_{}_{}", idx, site), 0, 0) & 1) == 0 { 1 } else { -1 };
            let px = (sx + sign_x * dx).clamp(16, FP_EXTENT_M - 16);
            let py = (sy + sign_y * dy).clamp(16, FP_EXTENT_M - 16);
            if manhattan_approx_dist(sx, sy, px, py) <= STARTER_WALK_RADIUS_M as u32 {
                count += 1;
            }
        }
        starter_counts.insert((*item_id).to_string(), count);
    }
    let remote_dx = substream_range_u64(seed, version, "remote_dx", 0, 0, 260, 380) as i32;
    let remote_dy = substream_range_u64(seed, version, "remote_dy", 0, 0, 40, 140) as i32;
    let rx_m = (sx + remote_dx).clamp(32, FP_EXTENT_M - 32);
    let ry_m = (sy + remote_dy).clamp(32, FP_EXTENT_M - 32);
    let remote_dist = manhattan_approx_dist(sx, sy, rx_m, ry_m);
    let remote_ok = (REMOTE_MIN_M as u32..=REMOTE_MAX_M as u32).contains(&remote_dist);

    // At least 2 buildable pads near spawn (always verify actual slope/wetness)
    let pads = [
        (sx + 20, sy + 16),
        (sx - 20, sy + 16),
        (sx + 20, sy - 20),
        (sx - 20, sy - 20),
    ];
    let mut build_pads_count = 0usize;
    for (px, py) in pads {
        if !is_wet_ground(seed, version, px, py) && max_slope_permille(seed, version, px, py, 8) <= MAX_BUILD_SLOPE_PERMILLE {
            build_pads_count += 1;
        }
    }
    if build_pads_count < 2 {
        return SeedEvaluation {
            seed,
            generator_version: version.to_string(),
            biome_id: BIOME_TEMPERATE_FOREST.to_string(),
            status: "rejected".to_string(),
            attempts_recorded: attempts.len(),
            silent_reroll: false,
            rejection_reason: Some("INSUFFICIENT_BUILD_PADS".to_string()),
            spawn_x_m: Some(sx),
            spawn_y_m: Some(sy),
            starter_resource_sites: starter_counts,
            remote_deposit_dist_m: Some(remote_dist),
            build_pads_count,
            disjoint_routes_ok: false,
            poi_count: 0,
            seam_order_match: false,
            combined_baseline_sha256: None,
            attempts,
        };
    }

    let disjoint_routes_ok = has_two_disjoint_routes(seed, version, sx, sy, rx_m, ry_m);
    if !disjoint_routes_ok || !remote_ok || starter_counts.values().any(|c| *c < 2) {
        let reason = if !remote_ok {
            "REMOTE_DEPOSIT_OUT_OF_RANGE"
        } else if !disjoint_routes_ok {
            "ROUTE_DISCONNECTED"
        } else {
            "STARTER_SITE_DEFICIT"
        };
        return SeedEvaluation {
            seed,
            generator_version: version.to_string(),
            biome_id: BIOME_TEMPERATE_FOREST.to_string(),
            status: "rejected".to_string(),
            attempts_recorded: attempts.len(),
            silent_reroll: false,
            rejection_reason: Some(reason.to_string()),
            spawn_x_m: Some(sx),
            spawn_y_m: Some(sy),
            starter_resource_sites: starter_counts,
            remote_deposit_dist_m: Some(remote_dist),
            build_pads_count,
            disjoint_routes_ok,
            poi_count: 0,
            seam_order_match: false,
            combined_baseline_sha256: None,
            attempts,
        };
    }

    // Generate adjacent regions (0,0) and (1,0) in BOTH orders and verify identical hashes & shared seam!
    let a_00 = generate_region_baseline(seed, version, 0, 0, FP_REGION_EDGE_M, catalog_items);
    let a_10 = generate_region_baseline(seed, version, 1, 0, FP_REGION_EDGE_M, catalog_items);
    let b_10 = generate_region_baseline(seed, version, 1, 0, FP_REGION_EDGE_M, catalog_items);
    let b_00 = generate_region_baseline(seed, version, 0, 0, FP_REGION_EDGE_M, catalog_items);

    let seam_order_match = a_00.east_seam_sha256 == a_10.west_seam_sha256
        && a_00.baseline_sha256 == b_00.baseline_sha256
        && a_10.baseline_sha256 == b_10.baseline_sha256;

    let combined = sha256_hex(format!("{}|{}|{}|{}", seed, version, a_00.baseline_sha256, a_10.baseline_sha256).as_bytes());

    SeedEvaluation {
        seed,
        generator_version: version.to_string(),
        biome_id: BIOME_TEMPERATE_FOREST.to_string(),
        status: if seam_order_match { "passed" } else { "rejected" }.to_string(),
        attempts_recorded: attempts.len(),
        silent_reroll: false,
        rejection_reason: if seam_order_match { None } else { Some("SEAM_ORDER_MISMATCH".to_string()) },
        spawn_x_m: Some(sx),
        spawn_y_m: Some(sy),
        starter_resource_sites: starter_counts,
        remote_deposit_dist_m: Some(remote_dist),
        build_pads_count,
        disjoint_routes_ok,
        poi_count: a_00.pois.len(),
        seam_order_match,
        combined_baseline_sha256: Some(combined),
        attempts,
    }
}

pub fn build_seed_manifest(catalog: &CatalogManifest, catalog_sha256: &str) -> WorldSeedManifest {
    let catalog_items: Vec<String> = catalog.items.iter().map(|i| i.id.clone()).collect();
    let mut seeds = Vec::with_capacity(100);
    let mut passed = 0usize;
    let mut rejected = 0usize;
    let mut rejected_ids = Vec::new();
    let mut load_order_parity_all_passed = true;

    for s in 1..=100u64 {
        let ev = evaluate_single_seed(s, GENERATOR_VERSION, &catalog_items);
        if ev.status == "passed" {
            passed += 1;
            if !ev.seam_order_match {
                load_order_parity_all_passed = false;
            }
        } else {
            rejected += 1;
            rejected_ids.push(s);
        }
        seeds.push(ev);
    }

    let mut manifest = WorldSeedManifest {
        schema_version: "1.0".to_string(),
        output_id: "WP-401/OUT-02".to_string(),
        generator_version: GENERATOR_VERSION.to_string(),
        biome_id: BIOME_TEMPERATE_FOREST.to_string(),
        scope: SCOPE_M6.to_string(),
        content_catalog_sha256: catalog_sha256.to_string(),
        extent_m: FP_EXTENT_M,
        region_edge_m: FP_REGION_EDGE_M,
        max_regen_attempts: MAX_REGEN_ATTEMPTS,
        silent_reroll: false,
        total_seeds: 100,
        passed_seeds: passed,
        rejected_seeds: rejected,
        rejected_seed_ids: rejected_ids,
        load_order_parity_all_passed,
        seed_manifest_sha256: String::new(),
        seeds,
    };
    let bytes = serde_json::to_vec(&manifest).unwrap_or_default();
    manifest.seed_manifest_sha256 = sha256_hex(&bytes);
    manifest
}
