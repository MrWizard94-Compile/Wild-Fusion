use serde::Serialize;
use std::collections::BTreeMap;
use wf_adv_power_core::{
    f018_catalog_costs, f018_machine_power_ratings_kw, BatteryMode, LoadPriority, PowerGridWorld, PowerMedium, PowerNodeKind,
    BATTERY_CAPACITY_WS, BATTERY_MAX_RATE_W,
};

#[derive(Serialize)]
struct F018Report {
    crate_name: String,
    catalog_costs: BTreeMap<&'static str, BTreeMap<&'static str, u64>>,
    machine_power_ratings_kw: BTreeMap<&'static str, (u64, u64)>,
    m7_005: serde_json::Value,
    rc_r_104: serde_json::Value,
    rc_r_125: serde_json::Value,
    rc_r_158: serde_json::Value,
    final_canonical_sha256: String,
}

fn run() -> Result<F018Report, String> {
    let mut w = PowerGridWorld::new();
    let wind = w.add_node("alice", "machine.wind_generator", PowerNodeKind::WindGenerator, LoadPriority::Critical, 0)?;
    let sub = w.add_node("alice", "machine.substation", PowerNodeKind::Substation, LoadPriority::Critical, 0)?;
    let bat = w.add_node("alice", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0)?;
    let sw = w.add_node("alice", "build.switch", PowerNodeKind::Switch, LoadPriority::Critical, 0)?;
    let crit = w.add_node("alice", "machine.precision_assembler", PowerNodeKind::ConsumerLoad, LoadPriority::Critical, 4_000)?;
    let std_l = w.add_node("alice", "machine.kiln", PowerNodeKind::ConsumerLoad, LoadPriority::Standard, 3_000)?;
    let opt = w.add_node("alice", "build.light", PowerNodeKind::Light, LoadPriority::Optional, 2_000)?;

    let cross_fluid_rejected = w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::FluidPipe).err().as_deref() == Some("INCOMPATIBLE_PORT_TYPE");
    let cross_solid_rejected = w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::SolidItem).err().as_deref() == Some("INCOMPATIBLE_PORT_TYPE");
    let unauth_connect_rejected = w.connect("stranger", wind, sub, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).err().as_deref() == Some("UNAUTHORIZED_CONNECT");
    let unauth_switch_rejected = w.set_switch("stranger", sw, false).err().as_deref() == Some("UNAUTHORIZED_SWITCH");
    let scope_rejected = w.add_node("alice", "machine.rail_station", PowerNodeKind::ConsumerLoad, LoadPriority::Standard, 4_000).err().as_deref() == Some("OUT_OF_M7_SCOPE")
        && w.add_node("alice", "build.claim_marker", PowerNodeKind::Switch, LoadPriority::Critical, 0).err().as_deref() == Some("OUT_OF_M7_SCOPE");
    let over_12kw_rejected = w.set_wind_output_w(15_000).err().as_deref() == Some("WIND_EXCEEDS_12KW_CAP");

    w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire)?;
    w.connect("alice", sub, bat, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire)?;
    w.connect("alice", sub, sw, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire)?;
    w.connect("alice", sw, crit, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire)?;
    w.connect("alice", sw, std_l, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire)?;
    w.connect("alice", sw, opt, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire)?;

    // Phase 1a: Open switch so wind 12 kW gives 12 kW surplus -> verifies exact 4 kW charge-rate clamp!
    w.set_switch("alice", sw, false)?;
    w.set_wind_output_w(12_000)?;
    w.step_seconds(100)?;
    let charge_clamped_4kw = w.nodes.get(&bat).map(|b| b.battery_mode == BatteryMode::Charging && b.allocated_w == BATTERY_MAX_RATE_W && b.stored_ws == 360_000).unwrap_or(false);
    let loss_after_clamp_ws = w.total_round_trip_loss_ws;

    // Phase 1b: Charge all the way to exact 10 kWh (36_000_000 Ws) full capacity & confirm zero overcharge
    w.step_seconds(10_000)?;
    let stored_at_full_ws = w.nodes.get(&bat).map(|b| b.stored_ws).unwrap_or(0);
    let loss_at_full_ws = w.total_round_trip_loss_ws;
    w.step_seconds(10)?;
    let zero_overcharge_at_full = w.nodes.get(&bat).map(|b| b.stored_ws == BATTERY_CAPACITY_WS && b.battery_mode == BatteryMode::Idle && b.allocated_w == 0).unwrap_or(false)
        && w.total_round_trip_loss_ws == loss_at_full_ws;

    // Phase 2: Close switch, wind = 2 kW + 4 kW battery discharge = 6 kW vs 9 kW demand -> Critical (4 kW) served; Standard (3 kW) & Optional (2 kW) shed!
    w.set_switch("alice", sw, true)?;
    w.set_wind_output_w(2_000)?;
    w.step_seconds(50)?;
    let mode_dis = w.nodes.get(&bat).map(|b| b.battery_mode == BatteryMode::Discharging && b.allocated_w == 2_000).unwrap_or(false);
    let crit_served = w.nodes.get(&crit).map(|n| n.allocated_w == 4_000).unwrap_or(false);
    let std_shed_under_overload = w.nodes.get(&std_l).map(|n| n.allocated_w == 0).unwrap_or(false)
        && w.nodes.get(&opt).map(|n| n.allocated_w == 0).unwrap_or(false);

    // Phase 3: Split via switch open -> zero power to downstream island
    w.set_switch("alice", sw, false)?;
    w.step_seconds(10)?;
    let isolated_zero_power = w.nodes.get(&crit).map(|n| n.allocated_w == 0).unwrap_or(false)
        && w.nodes.get(&opt).map(|n| n.allocated_w == 0).unwrap_or(false);

    // Phase 4: Rejoin via switch close + wind 10 kW -> full recovery
    w.set_switch("alice", sw, true)?;
    w.set_wind_output_w(10_000)?;
    w.step_seconds(10)?;
    let recovered_after_rejoin = w.nodes.get(&crit).map(|n| n.allocated_w == 4_000).unwrap_or(false)
        && w.nodes.get(&std_l).map(|n| n.allocated_w == 3_000).unwrap_or(false)
        && w.nodes.get(&opt).map(|n| n.allocated_w == 2_000).unwrap_or(false);

    // Phase 5: Save/reload and verify post-restart priority stability under overload + depletion to exact 0 Ws
    let h_pre = w.canonical_sha256();
    let snap = w.save_snapshot()?;
    let mut reloaded = PowerGridWorld::load_snapshot(&snap)?;
    let reload_hash_ok = reloaded.canonical_sha256() == h_pre;
    reloaded.set_wind_output_w(0)?;
    reloaded.step_seconds(1_000)?; // discharges 4_000_000 Ws at 4 kW -> Critical served, Standard & Optional shed!
    let post_restart_priority_ok = reloaded.nodes.get(&crit).map(|n| n.allocated_w == 4_000).unwrap_or(false)
        && reloaded.nodes.get(&std_l).map(|n| n.allocated_w == 0).unwrap_or(false)
        && reloaded.nodes.get(&opt).map(|n| n.allocated_w == 0).unwrap_or(false);
    // Drain remaining stored energy cleanly to exact 0 Ws and prove zero free power at empty!
    let rem_ws = reloaded.nodes.get(&bat).map(|b| b.stored_ws).unwrap_or(0);
    let full_4kw_secs = rem_ws / BATTERY_MAX_RATE_W;
    if full_4kw_secs > 0 {
        reloaded.step_seconds(full_4kw_secs)?;
    }
    let tail_ws = reloaded.nodes.get(&bat).map(|b| b.stored_ws).unwrap_or(0);
    if tail_ws > 0 {
        reloaded.set_wind_output_w(4_000 - tail_ws)?;
        reloaded.step_seconds(1)?;
    }
    reloaded.set_wind_output_w(0)?;
    reloaded.step_seconds(10)?;
    let zero_free_power_at_empty = reloaded.nodes.get(&bat).map(|b| b.stored_ws == 0 && b.battery_mode == BatteryMode::Idle).unwrap_or(false)
        && reloaded.nodes.get(&crit).map(|n| n.allocated_w == 0).unwrap_or(false)
        && reloaded.nodes.get(&std_l).map(|n| n.allocated_w == 0).unwrap_or(false)
        && reloaded.nodes.get(&opt).map(|n| n.allocated_w == 0).unwrap_or(false)
        && reloaded.energy_conserved();

    // Phase 6: Atomic idempotent removal of light, switch & a charged battery + snapshot tamper rejection
    let unauth_remove_rejected = reloaded.remove_node("rm_bad", "stranger", opt).err().as_deref() == Some("UNAUTHORIZED_REMOVE");
    reloaded.remove_node("rm_light_1", "alice", opt)?;
    reloaded.remove_node("rm_light_1", "alice", opt)?; // idempotent replay
    let idem_conflict_rejected = reloaded.remove_node("rm_light_1", "alice", sw).err().as_deref() == Some("IDEMPOTENCY_CONFLICT");
    let dup_remove_rejected = reloaded.remove_node("rm_light_2", "alice", opt).err().as_deref() == Some("NODE_ALREADY_REMOVED");
    reloaded.remove_node("rm_sw_1", "alice", sw)?;
    // Charge battery briefly, then remove charged battery and confirm exact residual dissipation conservation!
    reloaded.set_wind_output_w(4_000)?;
    reloaded.step_seconds(10)?;
    let loss_before_bat_rm = reloaded.total_round_trip_loss_ws;
    let bat_residual_ws = reloaded.nodes.get(&bat).map(|b| b.stored_ws as u128).unwrap_or(0);
    reloaded.remove_node("rm_bat_1", "alice", bat)?;
    let charged_bat_removal_conserved = bat_residual_ws == 36_000
        && reloaded.total_round_trip_loss_ws == loss_before_bat_rm + bat_residual_ws
        && reloaded.energy_conserved();
    let removal_conserved = dup_remove_rejected && idem_conflict_rejected && charged_bat_removal_conserved && reloaded.energy_conserved();

    let mut tampered = reloaded.clone();
    tampered.total_generated_ws = tampered.total_generated_ws.saturating_add(1);
    let tamper_rejected = PowerGridWorld::load_snapshot(&tampered.save_snapshot()?).err().as_deref() == Some("ENERGY_CONSERVATION_MISMATCH_ON_LOAD");

    let final_h = reloaded.canonical_sha256();
    Ok(F018Report {
        crate_name: "wf-adv-power-core".to_string(),
        catalog_costs: f018_catalog_costs(),
        machine_power_ratings_kw: f018_machine_power_ratings_kw(),
        m7_005: serde_json::json!({
            "observed_full_capacity_ws": stored_at_full_ws,
            "battery_capacity_kwh": stored_at_full_ws / 3_600_000,
            "charge_rate_clamped_4kw": charge_clamped_4kw,
            "zero_overcharge_at_full": zero_overcharge_at_full,
            "wind_over_12kw_rejected": over_12kw_rejected,
            "mutually_exclusive_charge_discharge": charge_clamped_4kw && mode_dis && reloaded.simultaneous_charge_discharge_violations == 0,
            "round_trip_loss_after_clamp_ws": loss_after_clamp_ws,
            "round_trip_loss_at_full_ws": loss_at_full_ws,
            "energy_conserved_exact": reloaded.energy_conserved(),
            "zero_over_allocation": reloaded.over_allocation_violations == 0,
            "priority_shedding_deterministic": crit_served && std_shed_under_overload,
            "post_restart_priority_stable": post_restart_priority_ok,
            "zero_free_power_after_depletion": zero_free_power_at_empty,
            "network_split_and_rejoin_verified": isolated_zero_power && recovered_after_rejoin,
            "restart_hash_stable": reload_hash_ok,
        }),
        rc_r_104: serde_json::json!({
            "conserved_energy": reloaded.energy_conserved(),
            "deterministic_priority_no_inversion": crit_served && std_shed_under_overload && post_restart_priority_ok,
            "outage_and_recovery_verified": isolated_zero_power && recovered_after_rejoin,
        }),
        rc_r_125: serde_json::json!({
            "cross_type_port_rejected": cross_fluid_rejected && cross_solid_rejected,
            "unauthorized_ops_rejected": unauth_connect_rejected && unauth_switch_rejected && unauth_remove_rejected,
            "out_of_m7_scope_rejected": scope_rejected,
            "atomic_idempotent_removal_conserved": removal_conserved,
            "zero_free_power_after_depletion": zero_free_power_at_empty,
            "snapshot_tamper_rejected": tamper_rejected,
        }),
        rc_r_158: serde_json::json!({
            "exact_storage_and_shedding_accounting": reloaded.energy_conserved()
                && loss_after_clamp_ws == 40_000
                && stored_at_full_ws == BATTERY_CAPACITY_WS
                && loss_at_full_ws == 4_000_000
                && crit_served
                && std_shed_under_overload
                && zero_free_power_at_empty,
        }),
        final_canonical_sha256: final_h,
    })
}

fn main() {
    match run() {
        Ok(report) => println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default()),
        Err(e) => {
            eprintln!("adv_power_cli error: {e}");
            std::process::exit(1);
        }
    }
}
