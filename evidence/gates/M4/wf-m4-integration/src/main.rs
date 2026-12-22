use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process;
use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};
use wf_content_core::catalog::{load_and_validate, AliasMode};
use wf_content_core::inventory::{
    CapacityModel, Container, InventoryLedger, ReservationRequest, TransferLine,
};
use wf_content_core::load_catalog_file;
use wf_content_core::schema::Unit;
use wf_handoff_core::{
    recover_escrow, run_active_oracle, run_dormant_policy, run_escrow_crash_step, AuthorityState,
    AuthorityStore, DormantPolicy,
};
use wf_industry_core::{BeltLane, BeltMode, EventScheduler, MachineInstance, MachineKind};
use wf_persistence_core::{
    hash_dir_files, migrate_staged, read_snapshot, recover_layout, run_crash_step, StorageLayout,
    EXPECTED_CATALOG_SHA256,
};
use wf_power_core::{
    allocate_component, FuelLedger, PowerGraph, PowerNode, PowerNodeKind, SheddingPolicy,
};
use wf_world_core::{
    compare_terrain_families, run_pot04_boundary_scenario, TerrainFamily, GENERATOR_VERSION,
};

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegratedWorldReport {
    pub schema_version: String,
    pub output_id: String,
    pub gate: String,
    pub rendering_free: bool,
    pub canonical_catalog_sha256: String,
    pub generator_version: String,
    pub authority_role_verified: String,
    pub authority_owner_allowed: bool,
    pub authority_unauthorized_denied: bool,
    pub fuel_coal_consumed: u64,
    pub fuel_energy_delivered_mj: String,
    pub fuel_conserved: bool,
    pub chain_mechanical_parts_output: u64,
    pub inventory_conserved: bool,
    pub adjacent_regions_seam_holes: usize,
    pub load_order_digest_match: bool,
    pub cross_region_items_conserved: bool,
    pub local_edit_objectives_passed: usize,
    pub local_edit_seam_mismatches: usize,
    pub persistence_layout: String,
    pub corrupt_copy_rejected_code: String,
    pub corrupt_copy_mutated: bool,
    pub failed_migration_rejected_code: String,
    pub failed_migration_mutated: bool,
    pub authority_e1: u64,
    pub authority_e2: u64,
    pub authority_e3_after_restart: u64,
    pub duplicate_dormant_load_code: String,
    pub stale_epoch_code: String,
    pub unauthorized_wake_code: String,
    pub escrow_conserved: bool,
    pub escrow_orphaned: bool,
    pub escrow_double_settlement: bool,
    pub dormant_capped_conserved: bool,
    pub dormant_capped_steps: u64,
    pub dormant_oracle_86400_ingots: u64,
    pub dormant_capped_86400_ingots: u64,
    pub hidden_parallel_budget_usd: u64,
    pub unvalidated_launch_player_claim: bool,
    pub all_invariants_passed: bool,
    pub report_digest_sha256: String,
}

fn run_integrated_proof(catalog_path: &Path, work_dir: &Path) -> Result<IntegratedWorldReport, String> {
    fs::create_dir_all(work_dir).map_err(|e| e.to_string())?;

    // 1. Content catalog validation (wf-content-core + wf-persistence-core pin parity)
    let c_rep = load_and_validate(catalog_path, AliasMode::Strict).map_err(|e| format!("{:?}", e))?;
    if c_rep.canonical_sha256 != EXPECTED_CATALOG_SHA256 {
        return Err(format!(
            "catalog_sha_mismatch:got={}:want={}",
            c_rep.canonical_sha256, EXPECTED_CATALOG_SHA256
        ));
    }
    let catalog = load_catalog_file(catalog_path).map_err(|e| format!("{:?}", e))?;
    let item_ids: Vec<String> = catalog.items.iter().map(|i| i.id.clone()).collect();

    // 1b. Authority permission registry enforcement (wf-authority-core)
    let mut perms = PermissionRegistry::default();
    perms.set_role("owner-1", RoleTier::Owner);
    perms.set_role("visitor-1", RoleTier::Visitor);
    let owner_role = perms.role_of("owner-1");
    let owner_allowed = owner_role == RoleTier::Owner
        && perms.check("owner-1", Capability::MachineConfigure)
        && perms.check("owner-1", Capability::StructureBuild);
    let unauth_denied = !perms.check("visitor-1", Capability::MachineConfigure)
        && !perms.check("intruder-9", Capability::InventoryWithdraw);

    // 2. Adjacent 256 m world regions R(0,0) & R(1,0) + LOCAL_EDIT terrain seam (wf-world-core)
    let pot04 = run_pot04_boundary_scenario(&item_ids, &c_rep.canonical_sha256);
    if pot04.verdict != "PASS" || pot04.rc_r163_verdict != "PASS" {
        return Err("pot04_or_rc_r163_failed".into());
    }
    let terrain = compare_terrain_families(1);
    let local_edit = terrain
        .modes
        .iter()
        .find(|m| m.family_id == TerrainFamily::LocalEdit)
        .ok_or_else(|| "missing_local_edit".to_string())?;

    // 3. Cross-boundary power + industry + catalog-validated inventory chain
    //    (wf-power-core + wf-industry-core + wf-content-core)
    let mut grid = PowerGraph::new();
    grid.add_node(PowerNode { id: "gen-r0".into(), spec: PowerNodeKind::Generator { capacity_kw: 10 } }).map_err(|e| e.message)?;
    grid.add_node(PowerNode { id: "ext-r0".into(), spec: PowerNodeKind::Consumer { demand_kw: 2, priority_tier: 1 } }).map_err(|e| e.message)?;
    grid.add_node(PowerNode { id: "asm-r1".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } }).map_err(|e| e.message)?;
    grid.add_edge("gen-r0", "ext-r0").map_err(|e| e.message)?;
    grid.add_edge("gen-r0", "asm-r1").map_err(|e| e.message)?;
    let comps = grid.ensure_components().map_err(|e| e.message)?.to_vec();
    let alloc = allocate_component(&grid, &comps[0], SheddingPolicy::Priority);
    let alloc_map: BTreeMap<String, u64> = alloc.consumers.iter().map(|c| (c.node_id.clone(), c.supplied_kw)).collect();
    let coal_init = 5u64;
    let mut fuel = FuelLedger::new("gen-r0", coal_init);
    fuel.register_job("ext-r0", 2);
    fuel.register_job("asm-r1", 4);
    fuel.step_active_ms(1, 50_000, &alloc_map).map_err(|e| e.message)?;
    let fuel_conserved = fuel.invariant_conserved(coal_init) && fuel.generator.coal_consumed_total == 1;

    let mut sched = EventScheduler::new();
    let mut ext = MachineInstance::new("ext-r0", MachineKind::Extractor, 8, 8);
    let mut belt_ore = BeltLane::new("belt-ore", BeltMode::Passive, 2, 8);
    let mut sml = MachineInstance::new("sml-r0", MachineKind::Smelter, 16, 8);
    let mut belt_seam = BeltLane::new("belt-seam", BeltMode::Passive, 2, 8);
    let mut asm = MachineInstance::new("asm-r1", MachineKind::Assembler, 8, 8);
    let mut inv = InventoryLedger::from_catalog(&catalog);
    inv.add_container(Container::new("output_staging", CapacityModel::Slots, 8, 100_000, 100_000));
    inv.add_container(Container::new("r1_store", CapacityModel::Slots, 8, 100_000, 100_000));

    // Extract 4 resource.iron_ore in R(0,0) -> belt-ore -> smelter
    sml.deposit_input("resource.coal", 1).map_err(|e| e.message)?;
    for i in 1..=4u64 {
        let ev = ext.start_job(&mut sched, &format!("m4-ext-{}", i), "extract.iron_ore", &BTreeMap::new(), (i - 1) * 3000, 3000).map_err(|e| e.message)?;
        ext.handle_completion(&ev, &BTreeMap::from([("resource.iron_ore".to_string(), 1)])).map_err(|e| e.message)?;
        ext.withdraw_output("resource.iron_ore", 1).map_err(|e| e.message)?;
        belt_ore.push_item("resource.iron_ore", 1, i * 3000).map_err(|e| e.message)?;
    }
    while let Some(slot) = belt_ore.pop_ready(30_000, false) {
        sml.deposit_input(&slot.item_id, slot.qty).map_err(|e| e.message)?;
    }

    // Smelt 4 resource.iron_ore + 1 resource.coal -> 4 material.iron_ingot -> belt-seam -> R(1,0) assembler
    let ev_sml = sml.start_job(
        &mut sched,
        "m4-sml-1",
        "recipe.iron_ingot",
        &BTreeMap::from([("resource.iron_ore".to_string(), 4), ("resource.coal".to_string(), 1)]),
        15_000,
        20_000,
    ).map_err(|e| e.message)?;
    sml.handle_completion(&ev_sml, &BTreeMap::from([("material.iron_ingot".to_string(), 4)])).map_err(|e| e.message)?;
    sml.withdraw_output("material.iron_ingot", 4).map_err(|e| e.message)?;
    belt_seam.push_item("material.iron_ingot", 4, 35_000).map_err(|e| e.message)?;
    while let Some(slot) = belt_seam.pop_ready(50_000, false) {
        asm.deposit_input(&slot.item_id, slot.qty).map_err(|e| e.message)?;
    }

    // Assemble 2 batches using canonical catalog recipe.mechanical_parts (2 material.iron_ingot -> 1 component.mechanical_parts, 6000ms)
    // and reserve/commit each output through InventoryLedger into r1_store
    let mut mech_out = 0u64;
    for i in 1..=2u64 {
        let asm_ev = asm.start_job(
            &mut sched,
            &format!("m4-asm-{}", i),
            "recipe.mechanical_parts",
            &BTreeMap::from([("material.iron_ingot".to_string(), 2)]),
            36_000 + (i - 1) * 6_000,
            6_000,
        ).map_err(|e| e.message)?;
        asm.handle_completion(&asm_ev, &BTreeMap::from([("component.mechanical_parts".to_string(), 1)])).map_err(|e| e.message)?;
        asm.withdraw_output("component.mechanical_parts", 1).map_err(|e| e.message)?;
        inv.mint_from_source("output_staging", "component.mechanical_parts", 1, Unit::Item).map_err(|e| e.code)?;
        let res_op = format!("m4-inv-res-{}", i);
        inv.reserve(ReservationRequest {
            op_id: res_op.clone(),
            source_id: "output_staging".into(),
            sink_id: "r1_store".into(),
            lines: vec![TransferLine { item_id: "component.mechanical_parts".into(), qty: 1, unit: Unit::Item }],
        }).map_err(|e| e.code)?;
        inv.commit(&res_op).map_err(|e| e.code)?;
        mech_out += 1;
    }
    let inv_conserved = inv.all_conserved() && mech_out == 2;

    // 4. Persistence: corrupt-copy refusal & failed-migration non-mutating preservation (wf-persistence-core)
    let p_src = work_dir.join("p_src");
    let p_bak_fail = work_dir.join("p_bak_fail");
    let p_corr = work_dir.join("p_corr");
    let p_bak_corr = work_dir.join("p_bak_corr");
    run_crash_step(StorageLayout::RegionShardedWal, &p_src, "after_ack", false).map_err(|e| e.message)?;
    let orig_hashes = hash_dir_files(&p_src).map_err(|e| e.message)?;
    let fail_err = migrate_staged(&p_src, &p_bak_fail, StorageLayout::RegionShardedWal, "1.1", true)
        .err()
        .ok_or_else(|| "expected_failed_migration_error".to_string())?;
    let fail_mutated = hash_dir_files(&p_src).map_err(|e| e.message)? != orig_hashes;

    fs::create_dir_all(&p_corr).map_err(|e| e.to_string())?;
    for ent in fs::read_dir(&p_src).map_err(|e| e.to_string())? {
        let ent = ent.map_err(|e| e.to_string())?;
        fs::copy(ent.path(), p_corr.join(ent.file_name())).map_err(|e| e.to_string())?;
    }
    let mut snap_bytes = fs::read(p_corr.join("snapshot.json")).map_err(|e| e.to_string())?;
    let mid = snap_bytes.len() / 2;
    snap_bytes[mid] ^= 0x55;
    fs::write(p_corr.join("snapshot.json"), &snap_bytes).map_err(|e| e.to_string())?;
    let corr_before = hash_dir_files(&p_corr).map_err(|e| e.message)?;
    let corr_err = migrate_staged(&p_corr, &p_bak_corr, StorageLayout::RegionShardedWal, "1.1", false)
        .err()
        .ok_or_else(|| "expected_corrupt_copy_error".to_string())?;
    let corr_mutated = hash_dir_files(&p_corr).map_err(|e| e.message)? != corr_before;

    // 5. Authority lifecycle, monotonic epochs across restart, stale-epoch/unauth-wake refusals, escrow, dormant (wf-handoff-core)
    let auth_path = work_dir.join("auth.json");
    let mut auth = AuthorityStore::new();
    let e1 = auth.load_region("reg:0_0", "node-a", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).map_err(|e| e.message)?;
    auth.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).map_err(|e| e.message)?;
    let dup_dormant = auth.load_region("reg:0_0", "node-b", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap_err().code;
    let unauth_wake = auth.transition_state("reg:0_0", e1, "mallory", AuthorityState::Active).unwrap_err().code;
    auth.transition_state("reg:0_0", e1, "system", AuthorityState::Active).map_err(|e| e.message)?;
    let e2 = auth.handoff_region("reg:0_0", e1, "node-b", "system").map_err(|e| e.message)?;
    let stale_e1 = auth.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).unwrap_err().code;
    auth.transition_state("reg:0_0", e2, "system", AuthorityState::Unloaded).map_err(|e| e.message)?;
    auth.save_to_file(&auth_path).map_err(|e| e.message)?;
    let mut auth2 = AuthorityStore::load_from_file(&auth_path).map_err(|e| e.message)?;
    let e3 = auth2.load_region("reg:0_0", "node-c", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).map_err(|e| e.message)?;

    let escrow_dir = work_dir.join("escrow");
    run_escrow_crash_step(&escrow_dir, "mid_in_transit", false).map_err(|e| e.message)?;
    let esc_rec = recover_escrow(&escrow_dir).map_err(|e| e.message)?;

    let oracle_86400 = run_active_oracle(86_400);
    let capped_86400 = run_dormant_policy(DormantPolicy::Capped, 86_400);
    let capped_conserved = capped_86400.ore_conserved() && capped_86400.fuel_conserved();

    let all_ok = owner_allowed
        && unauth_denied
        && fuel_conserved
        && inv_conserved
        && pot04.seam_collision_holes == 0
        && pot04.load_order_digest_match
        && pot04.duplicated_or_lost_items == 0
        && local_edit.objectives_passed == local_edit.objectives_total
        && local_edit.seam_vertex_mismatches == 0
        && corr_err.code == "CORRUPT_SNAPSHOT"
        && !corr_mutated
        && fail_err.code == "MIGRATION_INJECTED_FAILURE"
        && !fail_mutated
        && e3 > e2 && e2 > e1
        && dup_dormant == "DUPLICATE_LOAD_REJECTED"
        && stale_e1 == "STALE_OWNER_EPOCH"
        && unauth_wake == "UNAUTHORIZED_TRANSITION_MUTATION"
        && esc_rec.conserved && !esc_rec.orphaned_escrow && !esc_rec.double_settlement
        && capped_conserved;

    let mut report = IntegratedWorldReport {
        schema_version: "1.0".into(),
        output_id: "G-M4/OUT-01".into(),
        gate: "G-M4".into(),
        rendering_free: true,
        canonical_catalog_sha256: c_rep.canonical_sha256,
        generator_version: GENERATOR_VERSION.into(),
        authority_role_verified: format!("{:?}", owner_role),
        authority_owner_allowed: owner_allowed,
        authority_unauthorized_denied: unauth_denied,
        fuel_coal_consumed: fuel.generator.coal_consumed_total,
        fuel_energy_delivered_mj: fuel.generator.total_energy_delivered_mj.to_string(),
        fuel_conserved,
        chain_mechanical_parts_output: mech_out,
        inventory_conserved: inv_conserved,
        adjacent_regions_seam_holes: pot04.seam_collision_holes,
        load_order_digest_match: pot04.load_order_digest_match,
        cross_region_items_conserved: pot04.duplicated_or_lost_items == 0,
        local_edit_objectives_passed: local_edit.objectives_passed,
        local_edit_seam_mismatches: local_edit.seam_vertex_mismatches,
        persistence_layout: "REGION_SHARDED_WAL".into(),
        corrupt_copy_rejected_code: corr_err.code,
        corrupt_copy_mutated: corr_mutated,
        failed_migration_rejected_code: fail_err.code,
        failed_migration_mutated: fail_mutated,
        authority_e1: e1,
        authority_e2: e2,
        authority_e3_after_restart: e3,
        duplicate_dormant_load_code: dup_dormant,
        stale_epoch_code: stale_e1,
        unauthorized_wake_code: unauth_wake,
        escrow_conserved: esc_rec.conserved,
        escrow_orphaned: esc_rec.orphaned_escrow,
        escrow_double_settlement: esc_rec.double_settlement,
        dormant_capped_conserved: capped_conserved,
        dormant_capped_steps: capped_86400.sim_steps_executed,
        dormant_oracle_86400_ingots: oracle_86400.ingots_produced,
        dormant_capped_86400_ingots: capped_86400.ingots_produced,
        hidden_parallel_budget_usd: 0,
        unvalidated_launch_player_claim: false,
        all_invariants_passed: all_ok,
        report_digest_sha256: String::new(),
    };
    let core_json = serde_json::to_vec(&report).map_err(|e| e.to_string())?;
    report.report_digest_sha256 = sha256_hex(&core_json);
    Ok(report)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: m4_integration_cli <run|crash-step|recover|verify-snapshot> ...");
        process::exit(2);
    }
    match args[1].as_str() {
        "run" => {
            let catalog_path = Path::new(&args[2]);
            let work_dir = Path::new(&args[3]);
            match run_integrated_proof(catalog_path, work_dir) {
                Ok(rep) => println!("{}", serde_json::to_string_pretty(&rep).unwrap()),
                Err(e) => {
                    eprintln!("{{\"error\":\"{}\"}}", e);
                    process::exit(1);
                }
            }
        }
        "crash-step" => {
            let dir = Path::new(&args[2]);
            let pt = &args[3];
            let block = args.get(4).map(|s| s == "--block").unwrap_or(false);
            if let Err(e) = run_crash_step(StorageLayout::RegionShardedWal, dir, pt, block) {
                eprintln!("{}", serde_json::to_string(&e).unwrap());
                process::exit(3);
            }
        }
        "recover" => {
            let dir = Path::new(&args[2]);
            match recover_layout(StorageLayout::RegionShardedWal, dir) {
                Ok((_, rep)) => println!("{}", serde_json::to_string(&rep).unwrap()),
                Err(e) => {
                    eprintln!("{}", serde_json::to_string(&e).unwrap());
                    process::exit(3);
                }
            }
        }
        "verify-snapshot" => {
            let p = Path::new(&args[2]);
            match read_snapshot(p) {
                Ok(s) => println!("{}", serde_json::to_string(&s.state_sha256).unwrap()),
                Err(e) => {
                    eprintln!("{}", serde_json::to_string(&e).unwrap());
                    process::exit(3);
                }
            }
        }
        other => {
            eprintln!("{{\"error\":\"UNKNOWN_SUBCOMMAND\",\"subcommand\":\"{}\"}}", other);
            process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn integrated_seven_crate_workflow_passes() {
        let cat = PathBuf::from("../../../../prototypes/content/fp-catalog.v1.0.json");
        let dir = std::env::temp_dir().join(format!("wf-m4-int-ut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let rep = run_integrated_proof(&cat, &dir).unwrap();
        assert!(rep.all_invariants_passed);
        assert!(rep.rendering_free);
        assert!(rep.authority_owner_allowed && rep.authority_unauthorized_denied);
        assert!(rep.fuel_conserved && rep.fuel_coal_consumed == 1);
        assert!(rep.inventory_conserved && rep.chain_mechanical_parts_output == 2);
        assert_eq!(rep.corrupt_copy_rejected_code, "CORRUPT_SNAPSHOT");
        assert_eq!(rep.failed_migration_rejected_code, "MIGRATION_INJECTED_FAILURE");
        assert!(rep.authority_e3_after_restart > rep.authority_e2);
        let _ = fs::remove_dir_all(&dir);
    }
}
