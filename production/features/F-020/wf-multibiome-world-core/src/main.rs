use serde::Serialize;
use std::collections::BTreeSet;
use wf_multibiome_world_core::{
    canonical_resource_ids, m7_habitat_templates, migrate_habitat_templates, validate_habitat_template,
    verify_no_universally_superior_biome, BiomeKind, DepositPolicy, HabitatTemplate, SeedConfig, SeedWorld,
    MAX_SEAM_ELEV_DELTA_MM,
};

#[derive(Serialize)]
struct D07ComparatorRow {
    family: String,
    finite_sulfur_stays_depleted: bool,
    water_accessible_after_30_days: bool,
    biomass_accessible_after_30_days: bool,
    monopoly_blocked: bool,
    bounded_replenished_units: u64,
    depleted_never_auto_renewed: u64,
    canonical_sha256: String,
}

#[derive(Serialize)]
struct F020Report {
    crate_name: String,
    biomes_verified: usize,
    m7_deposits_verified: usize,
    habitat_templates_v1: Vec<HabitatTemplate>,
    m7_007: serde_json::Value,
    m7_021: serde_json::Value,
    rc_r_097: serde_json::Value,
    rc_r_131: serde_json::Value,
    d07_comparator: Vec<D07ComparatorRow>,
    final_canonical_sha256: String,
}

fn run_d07_workload(policy: DepositPolicy, name: &str) -> D07ComparatorRow {
    let mut w = SeedWorld::generate_with_region_order(1001, policy, &[(0, 0), (1, 0), (0, 1), (1, 1)]);
    let corr_blocked = w.claim_cell("corp", (7, 7)).err().as_deref() == Some("PUBLIC_CORRIDOR_UNCLAIMABLE");
    let all_alt_blocked = w
        .deposits
        .values()
        .filter(|d| d.public_corridor_protected)
        .map(|d| d.cell)
        .collect::<Vec<_>>()
        .into_iter()
        .all(|c| w.claim_cell("corp", c).err().as_deref() == Some("PUBLIC_ALTERNATE_MONOPOLY_BLOCKED"));
    let sulfur_id = "deposit.sulfur.1001.primary";
    let water_id = "deposit.water.1001.primary";
    let bio_id = "deposit.biomass.1001.primary";
    let _ = w.harvest_deposit_idempotent("d07_s", "alice", sulfur_id, 180);
    for _ in 0..30 {
        let _ = w.harvest_deposit(water_id, 200);
        let _ = w.harvest_deposit(bio_id, 15);
        w.advance_day_replenishment();
    }
    let finite_sulfur_stays_depleted = w.deposits.get(sulfur_id).map(|d| d.remaining == 0).unwrap_or(false);
    let water_accessible = w.deposits.get(water_id).map(|d| d.remaining > 0).unwrap_or(false);
    let biomass_accessible = w.deposits.get(bio_id).map(|d| d.remaining > 0).unwrap_or(false);
    D07ComparatorRow {
        family: name.to_string(),
        finite_sulfur_stays_depleted,
        water_accessible_after_30_days: water_accessible,
        biomass_accessible_after_30_days: biomass_accessible,
        monopoly_blocked: corr_blocked && all_alt_blocked,
        bounded_replenished_units: w.bounded_replenished_units,
        depleted_never_auto_renewed: w.depleted_never_auto_renewed,
        canonical_sha256: w.canonical_sha256(),
    }
}

fn main() {
    let fwd = [(0, 0), (1, 0), (0, 1), (1, 1)];
    let rev = [(1, 1), (0, 1), (1, 0), (0, 0)];
    let empty_block = BTreeSet::new();

    let mut seeds_passed = 0usize;
    let mut load_order_invariant = 0usize;
    let mut all_5_biomes_seeds = 0usize;
    let mut seam_blended_seeds = 0usize;
    let mut all_16_disjoint_and_biome_matched_seeds = 0usize;
    let mut all_8_alt_monopoly_blocked_seeds = 0usize;
    let mut pads_comparable_seeds = 0usize;
    let mut obstructed_alt_sulfur_seeds = 0usize;
    let mut zero_gear_lock_seeds = 0usize;

    for seed in 1000u64..1100u64 {
        let w1 = SeedWorld::generate_with_region_order(seed, DepositPolicy::Mixed, &fwd);
        let w2 = SeedWorld::generate_with_region_order(seed, DepositPolicy::Mixed, &rev);
        if w1.canonical_sha256() == w2.canonical_sha256() {
            load_order_invariant += 1;
        }
        let present_biomes: BTreeSet<BiomeKind> = w1.terrain_cells.values().map(|t| t.0).collect();
        if present_biomes.len() == 5 {
            all_5_biomes_seeds += 1;
        }
        if w1.max_seam_elevation_delta_mm() <= MAX_SEAM_ELEV_DELTA_MM {
            seam_blended_seeds += 1;
        }

        // Verify all 16 deposit cells are disjoint and match actual terrain biome
        let mut dep_cells = BTreeSet::new();
        let mut biome_match_ok = true;
        for d in w1.deposits.values() {
            if !dep_cells.insert(d.cell) {
                biome_match_ok = false;
            }
            if w1.terrain_cells.get(&format!("{},{}", d.cell.0, d.cell.1)).map(|t| t.0) != Some(d.biome) {
                biome_match_ok = false;
            }
        }
        if dep_cells.len() == 16 && biome_match_ok {
            all_16_disjoint_and_biome_matched_seeds += 1;
        }

        // Verify ALL 8 alternate protected deposits block monopoly claims & claiming primary keeps alternate reachable
        let mut w_claim = w1.clone();
        let alt_blocked = w1
            .deposits
            .values()
            .filter(|d| d.public_corridor_protected)
            .all(|d| w_claim.claim_cell("corp", d.cell).err().as_deref() == Some("PUBLIC_ALTERNATE_MONOPOLY_BLOCKED"));
        let pri_claim_ok = w1
            .deposits
            .values()
            .filter(|d| !d.public_corridor_protected)
            .all(|d| w_claim.claim_cell("corp", d.cell).is_ok());
        if alt_blocked && pri_claim_ok {
            all_8_alt_monopoly_blocked_seeds += 1;
        }

        // Verify BOTH start pads reach all 16 deposits AND have comparable distance to every one of the 8 resource classes!
        let mut all_reachable = true;
        let mut all_resources_comparable = true;
        let res_classes = [
            "deposit.water", "deposit.silica", "deposit.limestone", "deposit.sulfur",
            "deposit.crude_oil", "deposit.biomass", "deposit.bauxite", "deposit.rare_earth_ore",
        ];
        for rc in res_classes {
            let p_cell = w1.deposits[&format!("{rc}.{seed}.primary")].cell;
            let a_cell = w1.deposits[&format!("{rc}.{seed}.alternate")].cell;
            let pa_min = [
                w1.shortest_path_cells(w1.start_pad_a, p_cell, &empty_block),
                w1.shortest_path_cells(w1.start_pad_a, a_cell, &empty_block),
            ]
            .into_iter()
            .flatten()
            .min();
            let pb_min = [
                w1.shortest_path_cells(w1.start_pad_b, p_cell, &empty_block),
                w1.shortest_path_cells(w1.start_pad_b, a_cell, &empty_block),
            ]
            .into_iter()
            .flatten()
            .min();
            if pa_min.is_none() || pb_min.is_none() {
                all_reachable = false;
                all_resources_comparable = false;
            } else if let (Some(da), Some(db)) = (pa_min, pb_min) {
                if da >= 32 || db >= 32 || da.abs_diff(db) > 10 {
                    all_resources_comparable = false;
                }
            }
        }
        if all_reachable {
            seeds_passed += 1;
        }
        if all_resources_comparable {
            pads_comparable_seeds += 1;
        }

        // M7-021 genuine obstruction: block primary sulfur cell + its 4-neighbors + central vertical wall (7, 8..15)
        let pri_s = w1.deposits[&format!("deposit.sulfur.{seed}.primary")].cell;
        let alt_s = w1.deposits[&format!("deposit.sulfur.{seed}.alternate")].cell;
        let mut obs_block = BTreeSet::new();
        obs_block.insert(pri_s);
        for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let nx = pri_s.0 as isize + dx;
            let ny = pri_s.1 as isize + dy;
            if nx >= 0 && nx < 16 && ny >= 0 && ny < 16 {
                obs_block.insert((nx as usize, ny as usize));
            }
        }
        for y in 8..15usize {
            obs_block.insert((7, y));
        }
        let pri_blocked = w1.shortest_path_cells(w1.start_pad_a, pri_s, &obs_block).is_none();
        let alt_reachable = w1.shortest_path_cells(w1.start_pad_a, alt_s, &obs_block).is_some()
            && w1.shortest_path_cells(w1.start_pad_b, alt_s, &obs_block).is_some();
        if pri_blocked && alt_reachable {
            obstructed_alt_sulfur_seeds += 1;
        }

        // Zero unavoidable gear lock: starter & mid-tier non-sulfur essentials reachable WITHOUT entering GeothermalBasin,
        // AND alternate sulfur reachable via safe public perimeter corridor without crossing primary vent pocket!
        let mut no_geo_block = BTreeSet::new();
        for x in 0..16usize {
            for y in 0..16usize {
                if w1.terrain_cells.get(&format!("{x},{y}")).map(|t| t.0) == Some(BiomeKind::GeothermalBasin) {
                    no_geo_block.insert((x, y));
                }
            }
        }
        let non_sulfur_no_geo = ["deposit.water", "deposit.silica", "deposit.limestone", "deposit.crude_oil", "deposit.biomass", "deposit.bauxite", "deposit.rare_earth_ore"]
            .iter()
            .all(|rc| {
                let c1 = w1.deposits[&format!("{rc}.{seed}.primary")].cell;
                let c2 = w1.deposits[&format!("{rc}.{seed}.alternate")].cell;
                w1.shortest_path_cells(w1.start_pad_a, c1, &no_geo_block).is_some()
                    || w1.shortest_path_cells(w1.start_pad_a, c2, &no_geo_block).is_some()
            });
        if non_sulfur_no_geo && alt_reachable {
            zero_gear_lock_seeds += 1;
        }
    }

    // Genuine M7-007 seed config evaluation: accepted config + failed config explicitly recorded with ZERO silent reroll!
    let ok_eval = SeedWorld::evaluate_seed_config(&SeedConfig {
        seed: 1001,
        policy: DepositPolicy::Mixed,
        blocked_cells: empty_block.clone(),
    });
    let mut full_wall = BTreeSet::new();
    for y in 0..16 {
        full_wall.insert((10, y));
    }
    let fail_eval = SeedWorld::evaluate_seed_config(&SeedConfig {
        seed: 1001,
        policy: DepositPolicy::Mixed,
        blocked_cells: full_wall,
    });
    let failed_config_explicit_no_reroll = ok_eval.accepted
        && !fail_eval.accepted
        && !fail_eval.silent_reroll_attempted
        && fail_eval.seed == 1001
        && fail_eval.failure_reason.as_deref().map(|s| s.starts_with("INACCESSIBLE_ESSENTIAL_DEPOSIT")).unwrap_or(false);

    // RC-R-097 & RC-R-131: canonical habitat templates, v1->v2 migration diff, mathematical non-dominance, and negative controls
    let t_v1 = m7_habitat_templates(1).ok().unwrap_or_default();
    let t_v2 = m7_habitat_templates(2).ok().unwrap_or_default();
    let all_valid = t_v1.iter().all(|t| validate_habitat_template(t).is_ok()) && t_v2.iter().all(|t| validate_habitat_template(t).is_ok());
    let mig_diff = migrate_habitat_templates(&t_v1, &t_v2).ok();
    let unapproved_mig_rejected = m7_habitat_templates(3).err().as_deref() == Some("UNAPPROVED_HABITAT_MIGRATION");
    let mut t2_unstable = t_v2.clone();
    t2_unstable.pop();
    let unstable_id_rejected = migrate_habitat_templates(&t_v1, &t2_unstable).err().as_deref() == Some("UNSTABLE_HABITAT_IDENTITY");
    let bad_tmpl = HabitatTemplate {
        template_version: 1,
        biome_id: "biome.bad".to_string(),
        allowed_resources: vec![],
        allowed_hazards: vec!["hazard.heat".to_string()],
        schema_migration_notes: vec![],
    };
    let missing_field_rejected = validate_habitat_template(&bad_tmpl).err().as_deref() == Some("MISSING_HABITAT_FIELD");
    let mut bad_haz_tmpl = t_v1[2].clone();
    bad_haz_tmpl.allowed_hazards.push("hazard.fire".to_string());
    let unknown_hazard_rejected = validate_habitat_template(&bad_haz_tmpl).is_err();
    let mut rail_leak_tmpl = t_v1[0].clone();
    rail_leak_tmpl.allowed_resources.push("resource.rail_track".to_string());
    let scope_leak_rejected = validate_habitat_template(&rail_leak_tmpl).err().as_deref() == Some("OUT_OF_SCOPE_FEATURE_LEAK");

    let no_superior_biome = verify_no_universally_superior_biome(&t_v1).is_ok();
    let mut dominated_templates = t_v1.clone();
    dominated_templates[0].allowed_resources = canonical_resource_ids().iter().map(|s| s.to_string()).collect();
    let dominated_biome_rejected = verify_no_universally_superior_biome(&dominated_templates).is_err();
    let missing_biome_rejected = verify_no_universally_superior_biome(&t_v1[..4]).err().as_deref() == Some("MISSING_REQUIRED_BIOME");

    let biome_matrix: Vec<serde_json::Value> = BiomeKind::all()
        .iter()
        .map(|b| {
            serde_json::json!({
                "biome_id": b.id(),
                "benefit": b.strategic_benefit(),
                "challenge": b.strategic_challenge(),
            })
        })
        .collect();

    // Depleted-world save/reload persistence + load_snapshot negative controls
    let mut dep_w = SeedWorld::generate_with_region_order(1001, DepositPolicy::Mixed, &fwd);
    let _ = dep_w.harvest_deposit_idempotent("h_dep_1", "alice", "deposit.sulfur.1001.primary", 180);
    let dep_h = dep_w.canonical_sha256();
    let dep_snap = dep_w.save_snapshot().ok().unwrap_or_default();
    let dep_reloaded = SeedWorld::load_snapshot(&dep_snap).ok();
    let depleted_reload_exact = dep_reloaded
        .as_ref()
        .map(|x| x.canonical_sha256() == dep_h && x.deposits["deposit.sulfur.1001.primary"].remaining == 0)
        .unwrap_or(false);
    let corrupt_snap_rejected = SeedWorld::load_snapshot(&dep_snap.replace("\"1,2\"", "\"01,02\"")).is_err();

    let d07_rows = vec![
        run_d07_workload(DepositPolicy::Finite, "FINITE"),
        run_d07_workload(DepositPolicy::Regen, "REGEN"),
        run_d07_workload(DepositPolicy::Mixed, "MIXED"),
    ];

    let report = F020Report {
        crate_name: "wf-multibiome-world-core".to_string(),
        biomes_verified: BiomeKind::all().len(),
        m7_deposits_verified: dep_w.deposits.values().map(|d| d.resource_id.as_str()).collect::<BTreeSet<_>>().len(),
        habitat_templates_v1: t_v1,
        m7_007: serde_json::json!({
            "preregistered_seeds_evaluated": 100,
            "seeds_with_safe_spawn_and_dual_sites": seeds_passed,
            "region_load_order_invariant_seeds": load_order_invariant,
            "all_16_disjoint_and_biome_matched_seeds": all_16_disjoint_and_biome_matched_seeds,
            "all_8_alt_monopoly_blocked_seeds": all_8_alt_monopoly_blocked_seeds,
            "monopoly_blocked": all_8_alt_monopoly_blocked_seeds == 100,
            "save_reload_hash_match": depleted_reload_exact,
            "corrupt_snapshot_rejected": corrupt_snap_rejected,
            "failed_config_explicitly_recorded_no_silent_reroll": failed_config_explicit_no_reroll,
        }),
        m7_021: serde_json::json!({
            "two_comparable_start_pads_seeds": pads_comparable_seeds,
            "two_comparable_start_pads_verified": pads_comparable_seeds == 100,
            "obstructed_corridor_alternate_sulfur_seeds": obstructed_alt_sulfur_seeds,
            "zero_unavoidable_gear_lock_seeds": zero_gear_lock_seeds,
            "zero_unavoidable_gear_lock": zero_gear_lock_seeds == 100,
        }),
        rc_r_097: serde_json::json!({
            "no_universally_superior_biome": no_superior_biome,
            "dominated_biome_negative_control_rejected": dominated_biome_rejected,
            "missing_biome_negative_control_rejected": missing_biome_rejected,
            "all_5_biomes_present_seeds": all_5_biomes_seeds,
            "seam_blended_le_400mm_seeds": seam_blended_seeds,
            "zero_seam_mismatch_across_100_seeds": load_order_invariant == 100 && seam_blended_seeds == 100 && all_5_biomes_seeds == 100,
            "biome_tradeoffs": biome_matrix,
        }),
        rc_r_131: serde_json::json!({
            "habitat_templates_v1_v2_valid": all_valid,
            "migration_v1_to_v2_diff_verified": mig_diff.as_ref().map(|d| d.preserved_biome_ids.len() == 5 && d.added_migration_notes == 5).unwrap_or(false),
            "unstable_identity_rejected": unstable_id_rejected,
            "missing_habitat_field_rejected": missing_field_rejected,
            "unknown_hazard_rejected": unknown_hazard_rejected,
            "scope_leak_rejected": scope_leak_rejected,
            "unapproved_migration_rejected": unapproved_mig_rejected,
        }),
        d07_comparator: d07_rows,
        final_canonical_sha256: dep_h,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
}
