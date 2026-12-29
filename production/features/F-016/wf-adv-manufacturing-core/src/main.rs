use serde::Serialize;
use std::collections::BTreeMap;
use wf_adv_manufacturing_core::{
    build_canonical_m7_bundle, ContentBundle, ItemDef, MachineDef, ManufacturingWorld, QuantityUnit,
};

#[derive(Serialize)]
struct F016Report {
    crate_name: String,
    m7_items_verified: usize,
    m7_recipes_verified: usize,
    m7_machines_verified: usize,
    bundle: ContentBundle,
    m7_003: serde_json::Value,
    rc_r_157: serde_json::Value,
    final_canonical_sha256: String,
}

fn main() {
    let b1 = build_canonical_m7_bundle();
    let b2 = build_canonical_m7_bundle();
    let double_build_match = b1.canonical_sha256() == b2.canonical_sha256();
    let v2_mig = b1.migrate_v1_to_v2().is_ok();

    // Verify all 7 malformed mutations rejected with exact expected error codes!
    let mut m1 = b1.clone(); m1.items.insert(String::new(), ItemDef { id: String::new(), unit: QuantityUnit::Item, scope: "M7".into(), asset_ref: "a".into() });
    let mut m2 = b1.clone(); if let Some(r) = m2.recipes.get_mut("recipe.steel_ingot") { r.inputs.insert("resource.coal".into(), -1); }
    let mut m3 = b1.clone(); if let Some(r) = m3.recipes.get_mut("recipe.steel_ingot") { r.station = "machine.bogus".into(); }
    let mut m4 = b1.clone(); m4.tech_prereqs.insert("technology.starter".into(), vec!["technology.precision".into()]);
    let mut m5 = b1.clone(); m5.machines.insert("machine.rail_station".into(), MachineDef { id: "machine.rail_station".into(), scope: "M9".into(), tech_required: "technology.freight".into(), demand_kw: 8, output_capacity: 20, asset_ref: "a".into(), build_cost: BTreeMap::new() });
    let mut m6 = b1.clone(); if let Some(i) = m6.items.get_mut("material.steel_ingot") { i.asset_ref.clear(); }
    let mut m7 = b1.clone(); m7.bundle_version = 99;
    let mutations_ok = [
        m1.validate().err().as_deref() == Some("MISSING_ID"),
        m2.validate().err().as_deref() == Some("INVALID_QUANTITY"),
        m3.validate().err().as_deref().map(|s| s.starts_with("INVALID_STATION")).unwrap_or(false),
        m4.validate().err().as_deref() == Some("CYCLIC_UNLOCK"),
        m5.validate().err().as_deref().map(|s| s.starts_with("OUT_OF_SCOPE_LEAK")).unwrap_or(false),
        m6.validate().err().as_deref() == Some("MISSING_ASSET_REF"),
        m7.validate().err().as_deref() == Some("UNSUPPORTED_BUNDLE_VERSION"),
    ];
    let mutations_rejected = mutations_ok.iter().filter(|&&b| b).count();

    let mut w = match ManufacturingWorld::new() {
        Ok(v) => v,
        Err(_) => std::process::exit(1),
    };
    for tech in ["technology.starter", "technology.fabrication", "technology.metallurgy", "technology.chemistry", "technology.precision"] {
        w.grant_tech("alice", tech);
    }
    for (item, qty) in [
        ("resource.wood", 100), ("resource.stone", 100), ("resource.iron_ore", 100), ("resource.copper_ore", 100),
        ("resource.coal", 100), ("material.iron_ingot", 100), ("component.wire", 100), ("component.basic_circuit", 100),
        ("resource.water", 100), ("resource.silica", 100), ("resource.limestone", 100), ("resource.sulfur", 100),
        ("resource.crude_oil", 200), ("resource.biomass", 100), ("resource.bauxite", 100), ("resource.rare_earth_ore", 100),
    ] {
        if w.grant_stock("alice", item, qty).is_err() {
            std::process::exit(1);
        }
    }

    // Negative controls: wrong station, no power, missing tech, M9 exclusions, empty req id, insufficient inputs (atomic hash!)
    let wrong_station_rejected = w.start_job("bad_st", "alice", "machine.kiln", "recipe.steel_ingot", true).err().as_deref() == Some("WRONG_STATION");
    let no_power_rejected = w.start_job("bad_pw", "alice", "machine.alloy_furnace", "recipe.steel_ingot", false).err().as_deref() == Some("NO_POWER");
    let unauth_tech_rejected = w.start_job("bad_tk", "novice", "machine.alloy_furnace", "recipe.steel_ingot", true).err().as_deref() == Some("MISSING_TECH_UNLOCK");
    let m9_rejected = w.start_job("bad_m9a", "alice", "machine.rail_station", "recipe.steel_ingot", true).err().as_deref() == Some("M9_SCOPE_EXCLUDED")
        && w.start_job("bad_m9b", "alice", "machine.controller", "recipe.sensor", true).err().as_deref() == Some("M9_SCOPE_EXCLUDED");
    let empty_req_rejected = w.start_job("", "alice", "machine.sawmill", "recipe.plank", true).err().as_deref() == Some("EMPTY_REQUEST_ID");
    let h_pre_insuff = w.canonical_sha256();
    let insuff_inputs_atomic = w.start_job("bad_insuff", "alice", "machine.precision_assembler", "recipe.servo", true).err().as_deref() == Some("INSUFFICIENT_INPUTS")
        && w.canonical_sha256() == h_pre_insuff;

    // Non-vacuous cancel + idempotency + unauthorized cancel checks!
    let pre_wood = w.player_inventories.get("alice").and_then(|m| m.get("resource.wood").copied()).unwrap_or(0);
    let cj_res = w.start_job("cancel_j", "alice", "machine.sawmill", "recipe.plank", true);
    let wood_debited = cj_res.is_ok()
        && w.player_inventories.get("alice").and_then(|m| m.get("resource.wood").copied()).unwrap_or(0) == pre_wood.saturating_sub(2);
    let replay_same_jid = cj_res.as_ref().ok().copied() == w.start_job("cancel_j", "alice", "machine.sawmill", "recipe.plank", true).ok();
    let idem_conflict_rejected = w.start_job("cancel_j", "alice", "machine.press", "recipe.iron_plate", true).err().as_deref() == Some("IDEMPOTENCY_CONFLICT");
    let cj = cj_res.ok().unwrap_or(0);
    let unauth_cancel_rejected = w.cancel_job("intruder", cj).err().as_deref() == Some("UNAUTHORIZED_CANCEL");
    let cancel_ok = w.cancel_job("alice", cj).is_ok();
    let cancel_restored_inputs = wood_debited
        && cancel_ok
        && w.player_inventories.get("alice").and_then(|m| m.get("resource.wood").copied()).unwrap_or(0) == pre_wood;

    // Live OUTPUT_BUFFER_FULL backpressure test on machine.sawmill (capacity 20 = 5x4 planks)
    let mut bp_started = 0usize;
    for k in 0..5 {
        if w.start_job(&format!("bp_{k}"), "alice", "machine.sawmill", "recipe.plank", true).is_ok() {
            bp_started += 1;
        }
    }
    let output_buffer_full_rejected = bp_started == 5
        && w.start_job("bp_overflow", "alice", "machine.sawmill", "recipe.plank", true).err().as_deref() == Some("OUTPUT_BUFFER_FULL");
    let dur_not_early = w.advance_seconds(7).is_empty();
    let dur_exact_done = w.advance_seconds(1).len() == 5;
    let output_still_blocked_until_collect = w.start_job("bp_overflow2", "alice", "machine.sawmill", "recipe.plank", true).err().as_deref() == Some("OUTPUT_BUFFER_FULL");
    let collected_planks = w.collect_all_station_outputs("alice", "machine.sawmill").ok().and_then(|m| m.get("material.plank").copied()).unwrap_or(0);
    let backpressure_verified = output_buffer_full_rejected && dur_not_early && dur_exact_done && output_still_blocked_until_collect && collected_planks == 20;

    // Execute ALL 22 M7 recipes in topological production order, verifying exact durations & collecting station_outputs!
    let exec_order = [
        ("recipe.plank", "machine.sawmill"),
        ("recipe.iron_plate", "machine.press"),
        ("recipe.iron_plate", "machine.press"),
        ("recipe.iron_plate", "machine.press"),
        ("recipe.iron_plate", "machine.press"),
        ("recipe.iron_rod", "machine.lathe"),
        ("recipe.iron_rod", "machine.lathe"),
        ("recipe.iron_rod", "machine.lathe"),
        ("recipe.iron_rod", "machine.lathe"),
        ("recipe.gear", "machine.lathe"),
        ("recipe.mechanical_parts_advanced", "machine.assembler"),
        ("recipe.machine_frame", "machine.assembler"),
        ("recipe.steel_ingot", "machine.alloy_furnace"),
        ("recipe.steel_ingot", "machine.alloy_furnace"),
        ("recipe.motor", "machine.assembler"),
        ("recipe.pipe", "machine.press"),
        ("recipe.glass", "machine.kiln"),
        ("recipe.cement", "machine.kiln"),
        ("recipe.concrete", "machine.concrete_mixer"),
        ("recipe.iron_ingot_electric", "machine.electric_furnace"),
        ("recipe.copper_ingot_electric", "machine.electric_furnace"),
        ("recipe.plastic", "machine.refinery"),
        ("recipe.plastic", "machine.refinery"),
        ("recipe.plastic", "machine.refinery"),
        ("recipe.rubber", "machine.chemical_plant"),
        ("recipe.cable", "machine.assembler"),
        ("recipe.residue_reprocess", "machine.chemical_plant"),
        ("recipe.aluminum_ingot", "machine.electric_furnace"),
        ("recipe.rare_earth_concentrate", "machine.chemical_plant"),
        ("recipe.advanced_circuit", "machine.precision_assembler"),
        ("recipe.servo", "machine.precision_assembler"),
    ];
    let mut all_durations_exact = true;
    for (i, (rec, st)) in exec_order.iter().enumerate() {
        let dur = match w.bundle.recipes.get(*rec) {
            Some(r) => r.duration_s,
            None => std::process::exit(1),
        };
        if w.start_job(&format!("exec_{i}"), "alice", st, rec, true).is_err() {
            std::process::exit(1);
        }
        if dur > 1 && !w.advance_seconds(dur - 1).is_empty() {
            all_durations_exact = false;
        }
        let done = w.advance_seconds(1);
        if done.len() != 1 || done[0] != *rec {
            all_durations_exact = false;
        }
        if w.collect_all_station_outputs("alice", st).is_err() {
            std::process::exit(1);
        }
    }

    let held_residue = w.total_held_residue().ok().unwrap_or(u64::MAX);
    let residue_conserved_exact = w.residue_produced == 5
        && w.residue_reprocessed == 4
        && held_residue == 1
        && w.residue_produced == w.residue_reprocessed.saturating_add(held_residue);

    let m7_items_count = b1.items.values().filter(|i| i.scope == "M7").count();
    let m7_machines_count = b1.machines.values().filter(|m| m.scope == "M7").count();
    let h_pre = w.canonical_sha256();
    let snap = w.save_snapshot().ok().unwrap_or_default();
    let reload_hash_match = ManufacturingWorld::load_snapshot(&snap).map(|x| x.canonical_sha256() == h_pre).unwrap_or(false);
    let mut bad_snap_w = w.clone();
    bad_snap_w.residue_reprocessed = bad_snap_w.residue_produced + 1;
    let corrupt_snapshot_rejected = ManufacturingWorld::load_snapshot(&bad_snap_w.save_snapshot().ok().unwrap_or_default()).is_err();

    let report = F016Report {
        crate_name: "wf-adv-manufacturing-core".to_string(),
        m7_items_verified: m7_items_count,
        m7_recipes_verified: w.completed_recipes.len(),
        m7_machines_verified: m7_machines_count,
        bundle: b1.clone(),
        m7_003: serde_json::json!({
            "bundle_canonical_sha256": b1.canonical_sha256(),
            "double_build_hash_identical": double_build_match,
            "malformed_mutations_rejected": mutations_rejected,
            "v1_to_v2_migration_ok": v2_mig,
            "all_22_recipe_durations_exact": all_durations_exact,
            "residue_produced": w.residue_produced,
            "residue_reprocessed": w.residue_reprocessed,
            "residue_held_live": held_residue,
            "zero_hidden_residue_deletion": residue_conserved_exact,
            "save_reload_hash_match": reload_hash_match,
            "corrupt_snapshot_rejected": corrupt_snapshot_rejected,
        }),
        rc_r_157: serde_json::json!({
            "wrong_station_rejected": wrong_station_rejected,
            "no_power_rejected": no_power_rejected,
            "missing_tech_rejected": unauth_tech_rejected,
            "m9_scope_rejected": m9_rejected,
            "empty_req_and_idem_conflict_rejected": empty_req_rejected && replay_same_jid && idem_conflict_rejected,
            "insufficient_inputs_atomic": insuff_inputs_atomic,
            "unauthorized_cancel_rejected": unauth_cancel_rejected,
            "output_buffer_backpressure_verified": backpressure_verified,
            "interrupted_cancel_restored_inputs": cancel_restored_inputs,
        }),
        final_canonical_sha256: h_pre,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
}
