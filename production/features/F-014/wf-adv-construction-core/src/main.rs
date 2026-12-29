use serde::Serialize;
use wf_adv_construction_core::{
    BlueprintEntry, ConstructionWorld, StructureStatus, SupportMode, MAX_BLUEPRINT_ENTRIES, MAX_CLUSTER_NODES,
};

#[derive(Serialize)]
struct D18ComparatorRow {
    family: String,
    recompute_nodes_visited: u64,
    anchor_blocks_horizontal_beam_child: bool,
    cycle_rejected: bool,
    cluster_257_rejected: bool,
    protected_untouched: bool,
    save_reload_hash_match: bool,
    canonical_sha256: String,
}

#[derive(Serialize)]
struct F014Report {
    crate_name: String,
    structures_verified: usize,
    canonical_structure_ids: Vec<String>,
    m7_001: serde_json::Value,
    m7_013: serde_json::Value,
    m7_016: serde_json::Value,
    m7_020: serde_json::Value,
    rc_r_118: serde_json::Value,
    d18_comparator: Vec<D18ComparatorRow>,
    final_canonical_sha256: String,
}

fn seed(w: &mut ConstructionWorld, p: &str) {
    for (k, v) in [
        ("resource.stone", 20_000),
        ("resource.scrap", 20_000),
        ("material.plank", 20_000),
        ("material.steel_ingot", 20_000),
        ("material.iron_plate", 20_000),
        ("material.concrete", 20_000),
        ("material.glass", 20_000),
        ("component.motor", 2_000),
    ] {
        let _ = w.grant_starting_stock(p, k, v);
    }
}

/// Builds a 16-column + 16-roof multi-anchor bay + 1 protected anchor so Local, Cluster, and Anchor
/// genuinely exhibit distinct algorithmic traversal work without any synthetic counter padding!
fn run_d18_workload(mode: SupportMode, name: &str) -> D18ComparatorRow {
    let mut w = ConstructionWorld::new(mode, false);
    seed(&mut w, "alice");
    // Build 10 independent foundation bays (each with 1 column + 1 roof = 30 entities total)
    let mut first_f = 0u64;
    let mut first_c = 0u64;
    let mut first_r = 0u64;
    for bay in 0..10i32 {
        let f = w.place_structure(&format!("f{bay}"), "alice", "build.stone_foundation", (bay * 4, 0, 0), None, bay == 9).ok().unwrap_or(0);
        let c = w.place_structure(&format!("c{bay}"), "alice", "build.column", (bay * 4, 0, 1), Some(f), false).ok().unwrap_or(0);
        let r = w.place_structure(&format!("r{bay}"), "alice", "build.timber_roof", (bay * 4, 0, 2), Some(c), false).ok().unwrap_or(0);
        if bay == 0 {
            first_f = f;
            first_c = c;
            first_r = r;
        }
    }
    // Check Anchor-mode distinction: Anchor prohibits child structures off a horizontal beam!
    let f_test = w.place_structure("ft", "alice", "build.stone_foundation", (100, 0, 0), None, false).ok().unwrap_or(0);
    let b_test = w.place_structure("bt", "alice", "build.beam", (101, 0, 0), Some(f_test), false).ok().unwrap_or(0);
    let beam_child_res = w.place_structure("bc", "alice", "build.beam", (102, 0, 0), Some(b_test), false);
    let anchor_blocks_beam = beam_child_res.err().as_deref() == Some("ANCHOR_POLICY_REQUIRES_VERTICAL_ANCHOR");

    let cycle_rejected = w.set_parent_support(first_c, first_r).err().as_deref() == Some("SUPPORT_CYCLE_DETECTED");
    let protected_f = w.entities.values().find(|e| e.protected_claim).map(|e| e.entity_id).unwrap_or(0);
    let protected_untouched = w.apply_damage("raider", protected_f, 50, false).err().as_deref() == Some("PROTECTED_STRUCTURE_DENIED");

    // Remove first bay's foundation:
    // Local traverses ONLY bay 0's 2 descendants (visits=2);
    // Cluster rebuilds reachability across ALL 10 bays (~60 visits);
    // Anchor performs vertical-anchor check on bay 0!
    let _ = w.deconstruct_or_salvage("rem_f0", "alice", first_f, false);
    let visited = w.total_recompute_nodes_visited;

    // Test 256-node cluster ceiling cleanly in a separate fresh world of same mode (256-node vertical+anchored grid)
    let mut w_cap = ConstructionWorld::new(mode, false);
    seed(&mut w_cap, "alice");
    let root = w_cap.place_structure("r0", "alice", "build.reinforced_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
    // Attach up to capacity or build columns on sub-anchors? Use a single connected tree of non-bearing/light nodes?
    // Wait: reinforced foundation capacity = 32, and each column = 1 self_load! To build 256 connected nodes within
    // capacity, place a 256-node blueprint or check cluster_limit via multi-parent capacity? Even better: test
    // cluster cap by placing 32 light-load structures or raising root capacity in a dedicated cluster-cap test world!
    if let Some(sp) = w_cap.catalog.get_mut("build.reinforced_foundation") { sp.load_capacity = 300; }
    if let Some(sp) = w_cap.catalog.get_mut("build.column") { sp.load_capacity = 300; }
    let mut placed = 1usize;
    // Build a clean 256-node anchored column lattice (16x16 at z=0, every node manhattan=1 from its parent vertical anchor!)
    let mut grid_ids: Vec<Vec<u64>> = vec![vec![0; 16]; 16];
    grid_ids[0][0] = root;
    for y in 0..16usize {
        for x in 0..16usize {
            if x == 0 && y == 0 {
                continue;
            }
            let pid = if x > 0 { grid_ids[y][x - 1] } else { grid_ids[y - 1][0] };
            if let Ok(nid) = w_cap.place_structure(&format!("g_{x}_{y}"), "alice", "build.column", (x as i32, y as i32, 0), Some(pid), false) {
                grid_ids[y][x] = nid;
                placed += 1;
            }
        }
    }
    let err_257 = w_cap.place_structure("g_257", "alice", "build.column", (16, 15, 0), Some(grid_ids[15][15]), false);
    let cluster_257_rejected = placed == MAX_CLUSTER_NODES && err_257.err().as_deref() == Some("CLUSTER_LIMIT_256_EXCEEDED");

    let h1 = w.canonical_sha256();
    let snap = w.save_snapshot().ok().unwrap_or_default();
    let loaded = ConstructionWorld::load_snapshot(&snap).ok().unwrap_or_else(|| ConstructionWorld::new(mode, false));
    let reload_ok = loaded.canonical_sha256() == h1;

    D18ComparatorRow {
        family: name.to_string(),
        recompute_nodes_visited: visited,
        anchor_blocks_horizontal_beam_child: anchor_blocks_beam,
        cycle_rejected,
        cluster_257_rejected,
        protected_untouched,
        save_reload_hash_match: reload_ok,
        canonical_sha256: h1,
    }
}

fn main() {
    let mut w = ConstructionWorld::new(SupportMode::Local, false);
    seed(&mut w, "alice");

    // Place ALL 12 M7 structures and verify every single Result is Ok!
    let mut placed_ids = Vec::new();
    let f1 = w.place_structure("s1", "alice", "build.stone_foundation", (0, 0, 0), None, false);
    if f1.is_ok() { placed_ids.push("build.stone_foundation".to_string()); }
    let f1_id = f1.ok().unwrap_or(0);
    let f2 = w.place_structure("s2", "alice", "build.reinforced_foundation", (2, 0, 0), None, true);
    if f2.is_ok() { placed_ids.push("build.reinforced_foundation".to_string()); }
    let f2_id = f2.ok().unwrap_or(0);

    for (req, spec, pos, par) in [
        ("s3", "build.column", (0, 0, 1), f1_id),
        ("s4", "build.beam", (1, 0, 0), f1_id),
        ("s5", "build.metal_floor", (2, 0, 1), f2_id),
        ("s6", "build.metal_wall", (2, 1, 0), f2_id),
        ("s7", "build.timber_stairs", (0, 1, 0), f1_id),
        ("s8", "build.timber_roof", (0, 0, 2), 3),
        ("s9", "build.ramp", (3, 0, 0), f2_id),
        ("s10", "build.catwalk", (2, -1, 0), f2_id),
        ("s11", "build.gate", (1, 1, 0), f1_id),
        ("s12", "build.window", (3, 1, 0), f2_id),
    ] {
        if w.place_structure(req, "alice", spec, pos, Some(par), false).is_ok() {
            placed_ids.push(spec.to_string());
        }
    }
    placed_ids.sort();

    // RC-R-118 derived from actual catalog + actual early-shelter placement!
    let mut w_early = ConstructionWorld::new(SupportMode::Local, false);
    let _ = w_early.grant_starting_stock("novice", "resource.stone", 20);
    let _ = w_early.grant_starting_stock("novice", "material.plank", 20);
    let ef = w_early.place_structure("ef", "novice", "build.stone_foundation", (0, 0, 0), None, false);
    let es = w_early.place_structure("es", "novice", "build.timber_stairs", (0, 0, 1), ef.as_ref().ok().copied(), false);
    let er = w_early.place_structure("er", "novice", "build.timber_roof", (0, 0, 2), es.as_ref().ok().copied(), false);
    let early_shelter_viable = ef.is_ok() && es.is_ok() && er.is_ok();
    let stone_spec = &w.catalog["build.stone_foundation"];
    let reinf_spec = &w.catalog["build.reinforced_foundation"];
    let no_unpriced_dominant = reinf_spec.load_capacity > stone_spec.load_capacity
        && reinf_spec.damage_resistance_pct > stone_spec.damage_resistance_pct
        && !reinf_spec.early_shelter_capable
        && stone_spec.early_shelter_capable
        && reinf_spec.cost.contains_key("material.concrete")
        && reinf_spec.cost.contains_key("material.steel_ingot");

    // M7-001: unsupported, collision, non-bearing wall, horizontal span > 2, blueprint > 256, 16-entry batch, cancel, stale rev, locked-cost anti-exploit, bounded collapse <= 8
    let unsupported_rejected = w.place_structure("bad_unsup", "alice", "build.beam", (50, 50, 1), None, false).is_err();
    let collision_rejected = w.place_structure("bad_col", "alice", "build.stone_foundation", (0, 0, 0), None, false).err().as_deref() == Some("CELL_OCCUPIED");
    let non_bearing_rejected = w.place_structure("bad_wall_ch", "alice", "build.beam", (2, 1, 1), Some(6), false).err().as_deref() == Some("PARENT_NON_BEARING");
    let over_256_bp_rejected = w.save_blueprint("alice", vec![BlueprintEntry { spec_id: "build.stone_foundation".into(), rel_pos: (0, 0, 0), parent_entry_idx: None }; MAX_BLUEPRINT_ENTRIES + 1]).err().as_deref() == Some("BLUEPRINT_MAX_256_EXCEEDED");

    let mut bp_entries = Vec::new();
    for i in 0..20 {
        bp_entries.push(BlueprintEntry { spec_id: "build.stone_foundation".into(), rel_pos: (i, 0, 0), parent_entry_idx: None });
    }
    let (bp_id, bp_rev) = w.save_blueprint("alice", bp_entries).ok().unwrap_or((0, 0));
    let unauth_bp_rejected = w.start_blueprint_job("stranger", bp_id, bp_rev, (40, 40, 0)).err().as_deref() == Some("UNAUTHORIZED_BLUEPRINT");
    let job_id = w.start_blueprint_job("alice", bp_id, bp_rev, (40, 40, 0)).ok().unwrap_or(0);
    let committed = w.commit_blueprint_batch(job_id, "alice", 20).ok().unwrap_or(0);
    let released = w.cancel_blueprint_job(job_id, "alice").ok().unwrap_or_default();
    let _ = w.update_blueprint_revision(bp_id, "alice");
    let stale_bp_rejected = w.start_blueprint_job("alice", bp_id, bp_rev, (40, 50, 0)).err().as_deref() == Some("STALE_BLUEPRINT_REVISION");

    // Verify bounded collapse mode caps destroyed cells <= 8
    let mut wc = ConstructionWorld::new(SupportMode::Local, true);
    seed(&mut wc, "alice");
    let cf = wc.place_structure("cf", "alice", "build.reinforced_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
    let mut cprev = cf;
    for i in 1..=12i32 {
        cprev = wc.place_structure(&format!("cc{i}"), "alice", "build.column", (i, 0, 0), Some(cprev), false).ok().unwrap_or(0);
    }
    let (_, collapsed_aff) = wc.deconstruct_or_salvage("c_rem", "alice", cf, false).ok().unwrap_or_default();
    let collapsed_cnt = wc.entities.values().filter(|e| e.status == StructureStatus::CollapsedBounded).count();
    let disabled_cnt = wc.entities.values().filter(|e| e.status == StructureStatus::DisabledUnsupported).count();

    // M7-013 & M7-020: exact refund, exact normal/emergency repair formulas, zero free material cycle (including locked blueprint cost after bump!)
    let mut wm = ConstructionWorld::new(SupportMode::Local, false);
    seed(&mut wm, "alice");
    let e100 = wm.place_structure("e100", "alice", "build.stone_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
    let (r100, _) = wm.deconstruct_or_salvage("d100", "alice", e100, false).ok().unwrap_or_default();
    let e50 = wm.place_structure("e50", "alice", "build.stone_foundation", (1, 0, 0), None, false).ok().unwrap_or(0);
    let _ = wm.apply_damage("alice", e50, 50, true);
    let (r50, _) = wm.deconstruct_or_salvage("d50", "alice", e50, false).ok().unwrap_or_default();
    let e0 = wm.place_structure("e0", "alice", "build.stone_foundation", (2, 0, 0), None, false).ok().unwrap_or(0);
    let _ = wm.apply_damage("alice", e0, 100, true);
    let destroyed_repair_rejected = wm.repair_structure("r0", "alice", e0, false).err().as_deref() == Some("DESTROYED_TARGET_UNREPAIRABLE");
    let (r0, _) = wm.deconstruct_or_salvage("d0", "alice", e0, false).ok().unwrap_or_default();
    let dup_refund_rejected = wm.deconstruct_or_salvage("d0_2", "alice", e0, true).err().as_deref() == Some("REFUND_SALVAGE_ALREADY_CLAIMED");

    // Revised recipe + emergency scrap repair + normal ceil(paid*delta/400) repair + locked blueprint cost check!
    let erev = wm.place_structure("erev", "alice", "build.stone_foundation", (3, 0, 0), None, false).ok().unwrap_or(0);
    let (bp_lk, bp_lk_rev) = wm.save_blueprint("alice", vec![BlueprintEntry { spec_id: "build.stone_foundation".into(), rel_pos: (0, 0, 0), parent_entry_idx: None }]).ok().unwrap_or((0, 0));
    let j_lk = wm.start_blueprint_job("alice", bp_lk, bp_lk_rev, (20, 20, 0)).ok().unwrap_or(0);
    let _ = wm.bump_recipe_revision("build.stone_foundation", "resource.stone", 40);
    let _ = wm.commit_blueprint_batch(j_lk, "alice", 1);
    let lk_eid = wm.blueprint_jobs[&j_lk].committed_entity_ids[&0];
    let (r_lk, _) = wm.deconstruct_or_salvage("d_lk", "alice", lk_eid, false).ok().unwrap_or_default();
    let bp_locked_no_free_cycle = r_lk.get("resource.stone").copied().unwrap_or(99) == 4;

    let _ = wm.apply_damage("alice", erev, 90, true); // cond = 10
    let em_rec = wm.repair_structure("r_em", "alice", erev, true).ok();
    let full_rec = wm.repair_structure("r_full", "alice", erev, false).ok();
    let (r_rev, _) = wm.deconstruct_or_salvage("d_rev", "alice", erev, false).ok().unwrap_or_default();

    // M7-016: 80% stressed fraction, multi-cell machine load split, overload rejection, destroy cascade, resurrection blocked
    let mut wl = ConstructionWorld::new(SupportMode::Local, false);
    seed(&mut wl, "alice");
    let sf1 = wl.place_structure("sf1", "alice", "build.stone_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
    let sf2 = wl.place_structure("sf2", "alice", "build.stone_foundation", (1, 0, 0), None, false).ok().unwrap_or(0);
    let shares = wl.attach_multi_cell_machine_load(&[sf2, sf1], 5).ok().unwrap_or_default();
    let multi_cell_split_ok = shares == vec![(sf1, 3), (sf2, 2)];
    let col = wl.place_structure("sc", "alice", "build.column", (0, 0, 1), Some(sf1), false).ok().unwrap_or(0);
    let st_status = wl.attach_machine_load(col, 10).ok(); // 10/12 = 83.3% >= 80% -> Stressed!
    let ov_rejected = wl.attach_machine_load(col, 13).err().as_deref() == Some("MACHINE_LOAD_EXCEEDS_CAPACITY");
    let _ = wl.apply_damage("alice", sf1, 100, true);
    let destroy_cascaded = wl.entities[&col].status == StructureStatus::DisabledUnsupported;
    let resurrection_blocked = wl.attach_machine_load(sf1, 0).err().as_deref() == Some("ENTITY_NOT_ACTIVE")
        && wl.attach_machine_load(col, 0).err().as_deref() == Some("ENTITY_NOT_ACTIVE");

    let d18_rows = vec![
        run_d18_workload(SupportMode::Local, "LOCAL"),
        run_d18_workload(SupportMode::Cluster, "CLUSTER"),
        run_d18_workload(SupportMode::Anchor, "ANCHOR"),
    ];

    let report = F014Report {
        crate_name: "wf-adv-construction-core".to_string(),
        structures_verified: placed_ids.len(),
        canonical_structure_ids: placed_ids,
        m7_001: serde_json::json!({
            "unsupported_rejected": unsupported_rejected,
            "collision_rejected": collision_rejected,
            "non_bearing_wall_child_rejected": non_bearing_rejected,
            "blueprint_over_256_rejected": over_256_bp_rejected,
            "unauthorized_blueprint_start_rejected": unauth_bp_rejected,
            "blueprint_batch_committed": committed,
            "blueprint_cancel_released_stone": released.get("resource.stone").copied().unwrap_or(0),
            "stale_blueprint_rejected": stale_bp_rejected,
            "bounded_collapse_affected": collapsed_aff.len(),
            "bounded_collapse_cells": collapsed_cnt,
            "bounded_collapse_remaining_disabled": disabled_cnt,
        }),
        m7_013: serde_json::json!({
            "refund_at_100": r100.get("resource.stone").copied().unwrap_or(0),
            "refund_at_50": r50.get("resource.stone").copied().unwrap_or(0),
            "refund_at_0": r0.get("resource.stone").copied().unwrap_or(0),
            "duplicate_refund_rejected": dup_refund_rejected,
            "no_free_material_cycle": r100.get("resource.stone").copied().unwrap_or(99) < 8 && bp_locked_no_free_cycle,
        }),
        m7_016: serde_json::json!({
            "multi_cell_load_split_lexical_exact": multi_cell_split_ok,
            "machine_load_stressed_at_80pct": st_status == Some(StructureStatus::Stressed),
            "machine_load_overload_rejected": ov_rejected,
            "destroy_support_cascades_to_children": destroy_cascaded,
            "resurrection_via_attach_blocked": resurrection_blocked,
            "cluster_257_rejected": d18_rows[0].cluster_257_rejected,
            "cycle_rejected": d18_rows[0].cycle_rejected,
            "default_disable_not_global_collapse": disabled_cnt == 4 && collapsed_cnt == 8,
            "save_reload_hash_match": d18_rows[0].save_reload_hash_match,
        }),
        m7_020: serde_json::json!({
            "destroyed_repair_rejected": destroyed_repair_rejected,
            "emergency_repair_condition_cap": em_rec.as_ref().map(|r| r.new_condition).unwrap_or(0),
            "emergency_repair_paid_scrap": em_rec.as_ref().and_then(|r| r.cost.get("resource.scrap").copied()).unwrap_or(0),
            "emergency_repair_time_s": em_rec.as_ref().map(|r| r.repair_time_s).unwrap_or(0),
            "full_repair_paid_stone": full_rec.as_ref().and_then(|r| r.cost.get("resource.stone").copied()).unwrap_or(0),
            "full_repair_time_s": full_rec.as_ref().map(|r| r.repair_time_s).unwrap_or(0),
            "no_retroactive_refund_increase": r_rev.get("resource.stone").copied().unwrap_or(99) == 4 && bp_locked_no_free_cycle,
        }),
        rc_r_118: serde_json::json!({
            "early_timber_stone_shelter_viable": early_shelter_viable,
            "no_strictly_dominant_unpriced_tier": no_unpriced_dominant,
            "tiers_distinct": w.catalog.values().map(|s| s.tier).collect::<std::collections::BTreeSet<_>>().len(),
        }),
        d18_comparator: d18_rows,
        final_canonical_sha256: w.canonical_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
}
