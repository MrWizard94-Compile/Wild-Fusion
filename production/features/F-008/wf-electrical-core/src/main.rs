use serde::Serialize;
use wf_authority_core::permissions::{PermissionRegistry, RoleTier};
use wf_electrical_core::{
    coal_energy_mj_fixture, StarterElectricalNetwork, ASSEMBLER_KW, BELT_KW, COAL_CYCLE_SECONDS,
    EXTRACTOR_KW, GENERATOR_KW,
};
use wf_power_core::{PowerNodeKind, PowerReason};

#[derive(Serialize)]
struct F008ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    generator_kw_fixture: u64,
    coal_cycle_seconds_fixture: u64,
    coal_energy_mj_fixture: String,
    extractor_kw_fixture: u64,
    assembler_kw_fixture: u64,
    belt_kw_fixture: u64,
    base_load_6kw_all_supplied: bool,
    overload_14kw_capped_at_10kw_priority_stable: bool,
    priority_inversion_negative_control_caught: bool,
    breaker_isolate_zeroes_target_and_feeds_tier3: bool,
    breaker_reconnect_restores_priority_order: bool,
    unauthorized_mutation_denied_unchanged: bool,
    mid_cycle_30s_snapshot_and_tamper_rejected: bool,
    snapshot_map_key_rename_tamper_rejected: bool,
    restart_preserved_exact_remaining_fuel_mj: String,
    restart_bit_exact_sha256_match: bool,
    mixed_load_residual_fuel_drains_zero_free_power: bool,
    post_depletion_zero_free_power_enforced: bool,
    multi_generator_component_rejected: bool,
    m7_features_rejected_count: usize,
    gratuitous_cable_prerequisite_rejected: bool,
    remote_span_m7_guard_rejected: bool,
    fuel_conserved_exact: bool,
    final_topology_revision: u64,
    electrical_sha256: String,
}

fn main() {
    let mut perms = PermissionRegistry::default();
    perms.set_role("player_alpha", RoleTier::Owner);
    perms.set_role("player_intruder", RoleTier::Unauthorized);

    let mut net = StarterElectricalNetwork::new(perms.clone());
    net.add_node("player_alpha", "gen.01", "build.generator", 0, 0, PowerNodeKind::Generator { capacity_kw: GENERATOR_KW }, 1).unwrap();
    net.add_node("player_alpha", "relay.01", "build.power_node", 4_000, 0, PowerNodeKind::Relay, 0).unwrap();
    net.add_node("player_alpha", "ext.01", "build.extractor", 8_000, 0, PowerNodeKind::Consumer { demand_kw: EXTRACTOR_KW, priority_tier: 1 }, 0).unwrap();
    net.add_node("player_alpha", "asm.a", "build.assembler", 8_000, 2_000, PowerNodeKind::Consumer { demand_kw: ASSEMBLER_KW, priority_tier: 2 }, 0).unwrap();

    // Negative control: gratuitous unsupported cable prerequisite MUST fail
    let gratuitous_cable_prerequisite_rejected = net
        .connect_nodes("player_alpha", "gen.01", "relay.01", Some("item.insulated_hv_cable"))
        .err()
        .map(|e| e.code == "GRATUITOUS_CABLE_PREREQUISITE_REJECTED")
        .unwrap_or(false);

    // Connect M6 base setup: 10 kW generator + 2 kW extractor + 4 kW assembler = 6 kW
    net.connect_nodes("player_alpha", "gen.01", "relay.01", None).unwrap();
    net.connect_nodes("player_alpha", "relay.01", "ext.01", None).unwrap();
    net.connect_nodes("player_alpha", "relay.01", "asm.a", None).unwrap();
    let s_base = net.solve().unwrap();
    let base_load_6kw_all_supplied = s_base.never_over_allocated
        && s_base.priority_invariant_holds
        && s_base.total_generation_kw == 10
        && s_base.total_demand_kw == 6
        && s_base.total_supplied_kw == 6
        && s_base.allocation_by_node["ext.01"].supplied_kw == 2
        && s_base.allocation_by_node["asm.a"].supplied_kw == 4;

    // Add overload: asm.b (4 kW, tier 2) + asm.c (4 kW, tier 3) => 14 kW demand vs 10 kW supply
    net.add_node("player_alpha", "asm.b", "build.assembler", 8_000, 4_000, PowerNodeKind::Consumer { demand_kw: ASSEMBLER_KW, priority_tier: 2 }, 0).unwrap();
    net.add_node("player_alpha", "asm.c", "build.assembler", 8_000, 6_000, PowerNodeKind::Consumer { demand_kw: ASSEMBLER_KW, priority_tier: 3 }, 0).unwrap();
    net.connect_nodes("player_alpha", "relay.01", "asm.b", None).unwrap();
    net.connect_nodes("player_alpha", "relay.01", "asm.c", None).unwrap();
    let s_over = net.solve().unwrap();
    let overload_14kw_capped_at_10kw_priority_stable = s_over.never_over_allocated
        && s_over.priority_invariant_holds
        && s_over.total_demand_kw == 14
        && s_over.total_supplied_kw == 10
        && s_over.allocation_by_node["ext.01"].supplied_kw == 2
        && s_over.allocation_by_node["asm.a"].supplied_kw == 4
        && s_over.allocation_by_node["asm.b"].supplied_kw == 4
        && s_over.allocation_by_node["asm.c"].supplied_kw == 0
        && s_over.allocation_by_node["asm.c"].reason == PowerReason::StarvedPriorityShed;

    // Negative control: forged priority inversion is caught cleanly
    let mut forged = s_over.components[0].clone();
    for c in &mut forged.consumers {
        if c.node_id == "asm.b" { c.supplied_kw = 0; }
        if c.node_id == "asm.c" { c.supplied_kw = 4; }
    }
    let priority_inversion_negative_control_caught =
        !StarterElectricalNetwork::verify_no_priority_inversion(&forged);

    // Isolate asm.b via breaker -> asm.b gets 0 kW DisconnectedNoGenerator, freeing 4 kW for asm.c!
    let rev_before_iso = net.topology_revision;
    net.set_breaker("player_alpha", "asm.b", false).unwrap();
    let s_iso = net.solve().unwrap();
    let breaker_isolate_zeroes_target_and_feeds_tier3 = net.topology_revision == rev_before_iso + 1
        && s_iso.never_over_allocated
        && s_iso.priority_invariant_holds
        && s_iso.allocation_by_node["asm.b"].supplied_kw == 0
        && s_iso.allocation_by_node["asm.b"].reason == PowerReason::DisconnectedNoGenerator
        && s_iso.allocation_by_node["asm.c"].supplied_kw == 4
        && s_iso.allocation_by_node["asm.c"].reason == PowerReason::SuppliedFull;

    // Reconnect asm.b -> increments topology_revision and restores priority order deterministically!
    let rev_before_reconn = net.topology_revision;
    net.set_breaker("player_alpha", "asm.b", true).unwrap();
    let s_reconn = net.solve().unwrap();
    let breaker_reconnect_restores_priority_order = net.topology_revision == rev_before_reconn + 1
        && s_reconn.never_over_allocated
        && s_reconn.priority_invariant_holds
        && s_reconn.allocation_by_node["asm.b"].supplied_kw == 4
        && s_reconn.allocation_by_node["asm.b"].reason == PowerReason::SuppliedFull
        && s_reconn.allocation_by_node["asm.c"].supplied_kw == 0
        && s_reconn.allocation_by_node["asm.c"].reason == PowerReason::StarvedPriorityShed;

    // Unauthorized mutation guard (IF-01) leaves revision and hash unchanged!
    let pre_unauth_rev = net.topology_revision;
    let pre_unauth_sha = net.electrical_sha256();
    let unauth_brk = net.set_breaker("player_intruder", "gen.01", false).err().map(|e| e.code == "PERMISSION_DENIED").unwrap_or(false);
    let unauth_disc = net.disconnect_nodes("player_intruder", "gen.01", "relay.01").err().map(|e| e.code == "PERMISSION_DENIED").unwrap_or(false);
    let unauthorized_mutation_denied_unchanged =
        unauth_brk && unauth_disc && net.topology_revision == pre_unauth_rev && net.electrical_sha256() == pre_unauth_sha;

    // Multi-generator component rejection (M6 single-generator-per-network scope)
    net.add_node("player_alpha", "gen.02", "build.generator", 2_000, 2_000, PowerNodeKind::Generator { capacity_kw: GENERATOR_KW }, 1).unwrap();
    let multi_generator_component_rejected = net
        .connect_nodes("player_alpha", "gen.02", "relay.01", None)
        .err()
        .map(|e| e.code == "M7_MULTI_GENERATOR_COMPONENT_DISALLOWED_IN_M6")
        .unwrap_or(false);

    // M7+ power feature guards (RC-R-104 M6 bounded)
    let mut m7_features_rejected_count = 0usize;
    for bad in ["power.battery_storage", "power.solar_panel", "power.wind_turbine", "power.hv_inter_region_line"] {
        if net
            .add_node("player_alpha", "m7.node", bad, 2_000, 2_000, PowerNodeKind::Relay, 0)
            .err()
            .map(|e| e.code == "M7_POWER_FEATURE_DISALLOWED_IN_M6")
            .unwrap_or(false)
        {
            m7_features_rejected_count += 1;
        }
    }
    if net
        .set_custom_priority_m7_guard("asm.c", 1)
        .err()
        .map(|e| e.code == "M7_POWER_FEATURE_DISALLOWED_IN_M6")
        .unwrap_or(false)
    {
        m7_features_rejected_count += 1;
    }

    // Remote span guard (> 24_000 mm rejected as M7 remote network)
    net.add_node("player_alpha", "relay.far", "build.power_node", 100_000, 0, PowerNodeKind::Relay, 0).unwrap();
    let remote_span_m7_guard_rejected = net
        .connect_nodes("player_alpha", "relay.01", "relay.far", None)
        .err()
        .map(|e| e.code == "M7_REMOTE_NETWORK_DISALLOWED_IN_M6")
        .unwrap_or(false);

    // Exact 60s coal cycle + mid-cycle restart preservation + snapshot key-rename tamper rejection!
    net.register_consumer_job("gen.01", "ext.01").unwrap();
    net.register_consumer_job("gen.01", "asm.a").unwrap();
    net.register_consumer_job("gen.01", "asm.b").unwrap();
    net.register_consumer_job("gen.01", "asm.c").unwrap();
    let d1 = net.step_generator_ms("gen.01", 1, 30_000).unwrap();
    assert_eq!(d1, 300_000_000);

    let snap = net.export_snapshot();
    let snap_json = serde_json::to_string(&snap).unwrap();
    let parsed: wf_electrical_core::NetworkSnapshot = serde_json::from_str(&snap_json).unwrap();

    // Tamper A: fuel reset
    let mut tampered = parsed.clone();
    tampered.fuel_ledgers.get_mut("gen.01").unwrap().generator.remaining_fuel_mj = coal_energy_mj_fixture();
    let tamper_rejected = StarterElectricalNetwork::restore_snapshot(perms.clone(), &tampered)
        .err()
        .map(|e| e.code == "SNAPSHOT_DIGEST_MISMATCH")
        .unwrap_or(false);

    // Tamper B: map-key rename (preserving sort order & rec.node_id) + extra initial_coal_by_gen entry!
    let mut key_tampered = parsed.clone();
    let rec_b = key_tampered.nodes.remove("asm.b").unwrap();
    key_tampered.nodes.insert("asm.b_tampered".to_string(), rec_b);
    let key_tamper_digest = StarterElectricalNetwork::restore_snapshot(perms.clone(), &key_tampered)
        .err()
        .map(|e| e.code == "SNAPSHOT_DIGEST_MISMATCH")
        .unwrap_or(false);
    let mut extra_init = parsed.clone();
    extra_init.initial_coal_by_gen.insert("ghost.gen".to_string(), 10);
    let extra_init_digest = StarterElectricalNetwork::restore_snapshot(perms.clone(), &extra_init)
        .err()
        .map(|e| e.code == "SNAPSHOT_DIGEST_MISMATCH")
        .unwrap_or(false);
    let snapshot_map_key_rename_tamper_rejected = key_tamper_digest && extra_init_digest;

    let mut restarted = StarterElectricalNetwork::restore_snapshot(perms.clone(), &parsed).unwrap();
    let restart_bit_exact_sha256_match = restarted.electrical_sha256() == net.electrical_sha256();
    let rem_after_restart = restarted.fuel_ledgers["gen.01"].generator.remaining_fuel_mj;
    let mid_cycle_30s_snapshot_and_tamper_rejected = tamper_rejected && rem_after_restart == 300_000_000;

    // Burn final 30s -> fuel hits 0; next step MUST deliver 0 kW and 0 mJ (zero free power!)
    let d2 = restarted.step_generator_ms("gen.01", 2, 30_000).unwrap();
    assert_eq!(d2, 300_000_000);
    let progress_before_empty = restarted.fuel_ledgers["gen.01"].jobs["ext.01"].progress_ms_whole;
    let s_empty = restarted.solve().unwrap();
    let d_empty = restarted.step_generator_ms("gen.01", 3, 15_000).unwrap();
    let progress_after_empty = restarted.fuel_ledgers["gen.01"].jobs["ext.01"].progress_ms_whole;
    let post_depletion_zero_free_power_enforced = s_empty.allocation_by_node["ext.01"].supplied_kw == 0
        && s_empty.allocation_by_node["asm.a"].supplied_kw == 0
        && s_empty.allocation_by_node["asm.b"].supplied_kw == 0
        && d_empty == 0
        && progress_before_empty == 60_000
        && progress_after_empty == 60_000;

    // Mixed-load residual-dust test on isolated second network: 1 ms @ 6 kW -> 60_000 ms @ 10 kW -> drains 4_000 mJ to 0!
    let mut mixed = StarterElectricalNetwork::new(perms);
    mixed.add_node("player_alpha", "gen.m", "build.generator", 0, 0, PowerNodeKind::Generator { capacity_kw: GENERATOR_KW }, 1).unwrap();
    mixed.add_node("player_alpha", "ext.m", "build.extractor", 2_000, 0, PowerNodeKind::Consumer { demand_kw: EXTRACTOR_KW, priority_tier: 1 }, 0).unwrap();
    mixed.add_node("player_alpha", "asm.m1", "build.assembler", 4_000, 0, PowerNodeKind::Consumer { demand_kw: ASSEMBLER_KW, priority_tier: 2 }, 0).unwrap();
    mixed.add_node("player_alpha", "asm.m2", "build.assembler", 6_000, 0, PowerNodeKind::Consumer { demand_kw: ASSEMBLER_KW, priority_tier: 2 }, 0).unwrap();
    mixed.connect_nodes("player_alpha", "gen.m", "ext.m", None).unwrap();
    mixed.connect_nodes("player_alpha", "gen.m", "asm.m1", None).unwrap();
    mixed.register_consumer_job("gen.m", "ext.m").unwrap();
    let m1 = mixed.step_generator_ms("gen.m", 1, 1).unwrap();
    mixed.connect_nodes("player_alpha", "gen.m", "asm.m2", None).unwrap();
    let m2 = mixed.step_generator_ms("gen.m", 2, 60_000).unwrap();
    let s_tail = mixed.solve().unwrap();
    let m3 = mixed.step_generator_ms("gen.m", 3, 2).unwrap();
    let s_mixed_done = mixed.solve().unwrap();
    let m4 = mixed.step_generator_ms("gen.m", 4, 5_000).unwrap();
    let mixed_load_residual_fuel_drains_zero_free_power = m1 == 6_000
        && m2 == 599_990_000
        && s_tail.total_generation_kw == 4
        && m3 == 4_000
        && s_mixed_done.total_generation_kw == 0
        && s_mixed_done.total_supplied_kw == 0
        && m4 == 0
        && mixed.fuel_conserved_all();

    let report = F008ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-008",
        generator_kw_fixture: GENERATOR_KW,
        coal_cycle_seconds_fixture: COAL_CYCLE_SECONDS,
        coal_energy_mj_fixture: coal_energy_mj_fixture().to_string(),
        extractor_kw_fixture: EXTRACTOR_KW,
        assembler_kw_fixture: ASSEMBLER_KW,
        belt_kw_fixture: BELT_KW,
        base_load_6kw_all_supplied,
        overload_14kw_capped_at_10kw_priority_stable,
        priority_inversion_negative_control_caught,
        breaker_isolate_zeroes_target_and_feeds_tier3,
        breaker_reconnect_restores_priority_order,
        unauthorized_mutation_denied_unchanged,
        mid_cycle_30s_snapshot_and_tamper_rejected,
        snapshot_map_key_rename_tamper_rejected,
        restart_preserved_exact_remaining_fuel_mj: rem_after_restart.to_string(),
        restart_bit_exact_sha256_match,
        mixed_load_residual_fuel_drains_zero_free_power,
        post_depletion_zero_free_power_enforced,
        multi_generator_component_rejected,
        m7_features_rejected_count,
        gratuitous_cable_prerequisite_rejected,
        remote_span_m7_guard_rejected,
        fuel_conserved_exact: restarted.fuel_conserved_all(),
        final_topology_revision: restarted.topology_revision,
        electrical_sha256: restarted.electrical_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
