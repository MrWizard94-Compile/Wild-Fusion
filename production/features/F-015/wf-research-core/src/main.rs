use serde::Serialize;
use std::collections::BTreeMap;
use wf_research_core::{
    lab_build_cost, m7_tech_catalog, validate_tech_dag, OwnershipPolicy, ResearchWorld, UnlockOwnerScope,
    RESEARCH_LAB_REQUIRED_KW,
};

#[derive(Serialize)]
struct D13ComparatorRow {
    family: String,
    group_member_shared_access: bool,
    retains_personal_unlock_on_group_leave: bool,
    retains_personal_unlock_on_group_delete: bool,
    private_intel_denied_after_leave: bool,
    absent_member_lock_avoided: bool,
    duplicate_debit_prevented: bool,
    single_ledger_no_dual_grant: bool,
    canonical_sha256: String,
}

#[derive(Serialize)]
struct F015Report {
    crate_name: String,
    m7_technologies_verified: usize,
    m7_002: serde_json::Value,
    rc_r_159: serde_json::Value,
    d13_comparator: Vec<D13ComparatorRow>,
    final_canonical_sha256: String,
}

fn seed_all_stock(w: &mut ResearchWorld, player: &str, qty: u64) {
    for item in [
        "material.iron_ingot",
        "component.wire",
        "component.basic_circuit",
        "resource.scrap",
        "component.mechanical_parts",
        "material.iron_plate",
        "material.iron_rod",
        "material.steel_ingot",
        "component.motor",
        "component.machine_frame",
        "component.pipe",
        "resource.crude_oil",
        "resource.sulfur",
        "material.glass",
        "material.plastic",
    ] {
        let _ = w.grant_stock(player, item, qty);
    }
}

fn run_d13_scenario(policy: OwnershipPolicy, name: &str) -> D13ComparatorRow {
    let mut w = ResearchWorld::new(policy);
    w.register_player("alice");
    w.register_player("bob");
    seed_all_stock(&mut w, "alice", 60);
    seed_all_stock(&mut w, "bob", 60);
    let _ = w.create_group("guild_1", "alice");
    let _ = w.join_group("guild_1", "bob");
    let _ = w.set_group_intel("guild_1", "alice", "sulfur_pin", "geothermal_01");

    let lid = w.place_research_lab("lab_1", "alice", (0, 0), Some("guild_1"), true).ok().unwrap_or(0);
    // Start fabrication with policy-appropriate default scope (for PersonalShared, test BOTH personal and shared single-ledger!)
    let first_scope = match policy {
        OwnershipPolicy::Personal => Some(UnlockOwnerScope::Personal),
        OwnershipPolicy::Group => Some(UnlockOwnerScope::Group),
        OwnershipPolicy::Settlement => Some(UnlockOwnerScope::Settlement),
        OwnershipPolicy::Server => Some(UnlockOwnerScope::Server),
        OwnershipPolicy::PersonalShared => Some(UnlockOwnerScope::Personal),
    };
    let _ = w.start_research_job_with_scope("j_fab", "alice", lid, "technology.fabrication", first_scope);
    let inv_after_first = w.player_inventories.get("alice").cloned().unwrap_or_default();
    let retry_ok = w.start_research_job_with_scope("j_fab", "alice", lid, "technology.fabrication", first_scope).is_ok();
    let inv_after_retry = w.player_inventories.get("alice").cloned().unwrap_or_default();
    let dup_ok = retry_ok && inv_after_first == inv_after_retry;
    let _ = w.advance_ticks(40);

    // Check strict single-ledger placement across ALL 4 ledgers for EVERY policy (zero hardcoded trues!)
    let in_personal = |w: &ResearchWorld, t: &str| w.personal_unlocks.get("alice").map(|s| s.contains(t)).unwrap_or(false);
    let in_group = |w: &ResearchWorld, t: &str| w.groups.get("guild_1").map(|g| g.shared_unlocks.contains(t)).unwrap_or(false);
    let in_settlement = |w: &ResearchWorld, t: &str| w.groups.get("guild_1").map(|g| g.settlement_charter_unlocks.contains(t)).unwrap_or(false);
    let in_server = |w: &ResearchWorld, t: &str| w.server_unlocks.contains(t);

    let (single_ledger_ok, shared_access) = match policy {
        OwnershipPolicy::Personal => (
            in_personal(&w, "technology.fabrication")
                && !in_group(&w, "technology.fabrication")
                && !in_settlement(&w, "technology.fabrication")
                && !in_server(&w, "technology.fabrication"),
            w.effective_unlocks("bob").contains("technology.fabrication"),
        ),
        OwnershipPolicy::Group => (
            !in_personal(&w, "technology.fabrication")
                && in_group(&w, "technology.fabrication")
                && !in_settlement(&w, "technology.fabrication")
                && !in_server(&w, "technology.fabrication"),
            w.effective_unlocks("bob").contains("technology.fabrication"),
        ),
        OwnershipPolicy::Settlement => (
            !in_personal(&w, "technology.fabrication")
                && !in_group(&w, "technology.fabrication")
                && in_settlement(&w, "technology.fabrication")
                && !in_server(&w, "technology.fabrication"),
            w.effective_unlocks("bob").contains("technology.fabrication"),
        ),
        OwnershipPolicy::Server => (
            !in_personal(&w, "technology.fabrication")
                && !in_group(&w, "technology.fabrication")
                && !in_settlement(&w, "technology.fabrication")
                && in_server(&w, "technology.fabrication"),
            w.effective_unlocks("bob").contains("technology.fabrication"),
        ),
        OwnershipPolicy::PersonalShared => {
            let fab_only_personal = in_personal(&w, "technology.fabrication")
                && !in_group(&w, "technology.fabrication")
                && !in_settlement(&w, "technology.fabrication")
                && !in_server(&w, "technology.fabrication");
            let _ = w.start_research_job_with_scope("j_met_grp", "alice", lid, "technology.metallurgy", Some(UnlockOwnerScope::Group));
            let _ = w.advance_ticks(60);
            let met_only_group = !in_personal(&w, "technology.metallurgy")
                && in_group(&w, "technology.metallurgy")
                && !in_settlement(&w, "technology.metallurgy")
                && !in_server(&w, "technology.metallurgy");
            (fab_only_personal && met_only_group, w.effective_unlocks("bob").contains("technology.metallurgy"))
        }
    };

    // Alice leaves group: check personal retention + private intel denial + bob (remaining member) not locked out
    let _ = w.leave_group("guild_1", "alice");
    let retains_on_leave = w.effective_unlocks("alice").contains("technology.fabrication");
    let intel_denied = w.read_group_intel("guild_1", "alice").err().as_deref() == Some("PRIVATE_INTEL_DENIED");
    let bob_can_still_act = w.effective_unlocks("bob").contains("technology.starter") && w.groups.get("guild_1").map(|g| g.owner_id == "bob").unwrap_or(false);

    // Bob does a personal/group unlock then deletes guild_1 -> check retention after group delete
    let lid_b = w.place_research_lab("lab_b", "bob", (10, 0), Some("guild_1"), true).ok().unwrap_or(0);
    let bob_scope = match policy {
        OwnershipPolicy::Personal | OwnershipPolicy::PersonalShared => Some(UnlockOwnerScope::Personal),
        OwnershipPolicy::Group => Some(UnlockOwnerScope::Group),
        OwnershipPolicy::Settlement => Some(UnlockOwnerScope::Settlement),
        OwnershipPolicy::Server => Some(UnlockOwnerScope::Server),
    };
    let _ = w.start_research_job_with_scope("j_bob_fab", "bob", lid_b, "technology.fabrication", bob_scope);
    let _ = w.advance_ticks(40);
    let _ = w.delete_group("guild_1", "bob");
    let retains_on_delete = w.effective_unlocks("bob").contains("technology.fabrication");

    D13ComparatorRow {
        family: name.to_string(),
        group_member_shared_access: shared_access,
        retains_personal_unlock_on_group_leave: retains_on_leave,
        retains_personal_unlock_on_group_delete: retains_on_delete,
        private_intel_denied_after_leave: intel_denied,
        absent_member_lock_avoided: bob_can_still_act,
        duplicate_debit_prevented: dup_ok,
        single_ledger_no_dual_grant: single_ledger_ok,
        canonical_sha256: w.canonical_sha256(),
    }
}

fn main() {
    let mut bad_cycle = m7_tech_catalog();
    if let Some(n) = bad_cycle.get_mut("technology.starter") {
        n.prerequisites.push("technology.precision".to_string());
    }
    let cyclic_rejected = validate_tech_dag(&bad_cycle).is_err();

    let mut bad_pvp = m7_tech_catalog();
    if let Some(n) = bad_pvp.get_mut("technology.grid") {
        n.requires_pvp_or_rare_loot = true;
    }
    let pvp_gate_rejected = validate_tech_dag(&bad_pvp).err().as_deref() == Some("FORBIDDEN_PVP_OR_RARE_LOOT_GATE");

    let mut w = ResearchWorld::new(OwnershipPolicy::PersonalShared);
    let dag_ok = validate_tech_dag(&w.tech_catalog).is_ok();
    let zero_pvp_in_catalog = w.tech_catalog.values().all(|n| !n.requires_pvp_or_rare_loot) && pvp_gate_rejected;

    w.register_player("solo");
    seed_all_stock(&mut w, "solo", 100);
    let initial_inv = w.player_inventories.get("solo").cloned().unwrap_or_default();

    let lid = w.place_research_lab("solo_lab", "solo", (0, 0), None, false).ok().unwrap_or(0);
    let clearance_rejected = w.place_research_lab("solo_lab2", "solo", (1, 1), None, false).err().as_deref() == Some("LAB_CLEARANCE_CONFLICT")
        && !w.applied_requests.contains_key("solo_lab2");
    let extreme_coord_safe = w.place_research_lab("solo_lab_far", "solo", (i32::MIN, 0), None, false).is_ok();
    let _ = w.remove_research_lab("solo", 2);
    // Refund extra lab build cost to keep exact single-lab inventory accounting clean
    let _ = lab_build_cost().iter().for_each(|(k, &v)| { let _ = w.grant_stock("solo", k, v); });

    // Rejection & negative-control checks BEFORE survey data is granted!
    let missing_survey_rejected = w.start_research_job("no_surv", "solo", lid, "technology.survey").err().as_deref() == Some("MISSING_SURVEY_DATA")
        && !w.applied_requests.contains_key("no_surv");
    let premature_rejected = w.start_research_job("bad_pre", "solo", lid, "technology.metallurgy").err().as_deref().map(|s| s.starts_with("MISSING_PREREQUISITE")).unwrap_or(false)
        && !w.applied_requests.contains_key("bad_pre");
    let m9_rejected = w.start_research_job("m9_rail", "solo", lid, "technology.rail").err().as_deref() == Some("M9_SCOPE_EXCLUDED")
        && w.start_research_job("m9_ctrl", "solo", lid, "technology.control").err().as_deref() == Some("M9_SCOPE_EXCLUDED")
        && w.start_research_job("m9_civ", "solo", lid, "technology.civilization").err().as_deref() == Some("M9_SCOPE_EXCLUDED")
        && !w.applied_requests.contains_key("m9_rail");
    let unauth_rejected = w.start_research_job("unauth_l", "stranger", lid, "technology.fabrication").err().as_deref() == Some("UNAUTHORIZED_LAB_ACCESS")
        && !w.player_inventories.contains_key("stranger")
        && !w.applied_requests.contains_key("unauth_l");
    let empty_req_rejected = w.start_research_job("", "solo", lid, "technology.fabrication").err().as_deref() == Some("EMPTY_REQUEST_ID");

    // Power-gating + cancel returns exact reserved inputs
    let _ = w.set_lab_power_kw("solo", lid, 0);
    let _ = w.start_research_job("cancel_job", "solo", lid, "technology.fabrication");
    let unpowered_stalled = w.advance_ticks(40).is_empty() && w.labs[&lid].active_job_remaining_ticks == 30;
    let idem_conflict_rejected = w.start_research_job("cancel_job", "solo", lid, "technology.survey").err().as_deref() == Some("IDEMPOTENCY_CONFLICT");
    let cancel_refund = w.cancel_research_job("solo", lid).ok().unwrap_or_default();
    let cancel_returned_inputs = cancel_refund.get("component.mechanical_parts").copied() == Some(6)
        && cancel_refund.get("component.basic_circuit").copied() == Some(2);
    let _ = w.set_lab_power_kw("solo", lid, RESEARCH_LAB_REQUIRED_KW);

    // Record survey data & execute all 8 M7 techs in topological order
    w.record_survey_data("solo", "site.uplands_01");
    let order = [
        "technology.fabrication", "technology.survey", "technology.metallurgy", "technology.grid",
        "technology.freight", "technology.fluids", "technology.chemistry", "technology.precision",
    ];
    let mut expected_spent: BTreeMap<String, u64> = lab_build_cost();
    let mut unlocked_count = 0usize;
    for (i, tech) in order.iter().enumerate() {
        if let Some(tn) = w.tech_catalog.get(*tech) {
            for (ck, &cv) in &tn.cost {
                *expected_spent.entry(ck.clone()).or_insert(0) += cv;
            }
        }
        if w.start_research_job(&format!("solo_t{i}"), "solo", lid, tech).is_ok() {
            let done = w.advance_ticks(100);
            unlocked_count += done.len();
        }
    }
    let replay_rejected = w.start_research_job("solo_dup", "solo", lid, "technology.precision").err().as_deref() == Some("ALREADY_UNLOCKED")
        && !w.applied_requests.contains_key("solo_dup");

    // Verify exact paid inventory reconciliation (zero free unlocks!)
    let final_inv = w.player_inventories.get("solo").cloned().unwrap_or_default();
    let exact_paid_reconciled = expected_spent.iter().all(|(k, &spent)| {
        let start = initial_inv.get(k).copied().unwrap_or(0);
        let end = final_inv.get(k).copied().unwrap_or(0);
        start.saturating_sub(end) == spent
    });

    let snap = w.save_snapshot().ok().unwrap_or_default();
    let loaded = ResearchWorld::load_snapshot(&snap).ok().unwrap_or_else(|| ResearchWorld::new(OwnershipPolicy::Personal));
    let reload_match = loaded.canonical_sha256() == w.canonical_sha256();
    let bad_snap_rejected = ResearchWorld::load_snapshot(&snap.replace("\"lab_id\":1", "\"lab_id\":999")).is_err();

    let comparator = vec![
        run_d13_scenario(OwnershipPolicy::Personal, "PERSONAL"),
        run_d13_scenario(OwnershipPolicy::Group, "GROUP"),
        run_d13_scenario(OwnershipPolicy::Settlement, "SETTLEMENT"),
        run_d13_scenario(OwnershipPolicy::Server, "SERVER"),
        run_d13_scenario(OwnershipPolicy::PersonalShared, "PERSONAL_SHARED"),
    ];

    let report = F015Report {
        crate_name: "wf-research-core".to_string(),
        m7_technologies_verified: unlocked_count,
        m7_002: serde_json::json!({
            "dag_acyclic": dag_ok,
            "cyclic_bootstrap_rejected": cyclic_rejected,
            "zero_forced_pvp_or_rare_loot": zero_pvp_in_catalog,
            "lab_clearance_conflict_rejected": clearance_rejected,
            "extreme_coord_abs_diff_safe": extreme_coord_safe,
            "missing_survey_data_rejected": missing_survey_rejected,
            "premature_unlock_rejected": premature_rejected,
            "replay_unlock_rejected": replay_rejected,
            "unauth_lab_access_rejected": unauth_rejected,
            "empty_req_id_rejected": empty_req_rejected,
            "idempotency_conflict_rejected": idem_conflict_rejected,
            "unpowered_lab_stalled_under_2kw": unpowered_stalled,
            "cancel_returned_reserved_inputs": cancel_returned_inputs,
            "survey_duration_canonical_25": w.tech_catalog["technology.survey"].lab_duration_ticks == 25,
            "fluids_duration_canonical_50": w.tech_catalog["technology.fluids"].lab_duration_ticks == 50,
            "lab_cost_includes_4_scrap": lab_build_cost().get("resource.scrap").copied() == Some(4),
            "manual_labor_ticks": w.total_manual_labor_ticks,
            "elapsed_ticks": w.total_elapsed_ticks,
            "save_reload_hash_match": reload_match,
            "corrupt_snapshot_rejected": bad_snap_rejected,
        }),
        rc_r_159: serde_json::json!({
            "paid_scope_specific_unlocks": exact_paid_reconciled,
            "m9_technologies_rejected": m9_rejected,
            "research_lab_footprint_and_power_verified": clearance_rejected && unpowered_stalled,
        }),
        d13_comparator: comparator,
        final_canonical_sha256: w.canonical_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
}
