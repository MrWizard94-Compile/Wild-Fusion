use serde::Serialize;
use std::collections::BTreeSet;
use wf_architecture_contracts::{CanonicalHasher, IntentOutcomeView};
use wf_diagnostics_core::{
    verify_if08_receiver_guards, AuthoritativeFactoryState, AuthoritativeMachineStatus,
    DiagnosticProjectionBundle,
};

#[derive(Serialize)]
struct CaptureStateSpec {
    capture_id: String,
    filename: String,
    scenario: String,
    machine_status: String,
    non_color_shape: String,
    non_color_badge: String,
    explanation_text: String,
    recovery_hint: String,
    recovered_to_status: String,
    visible_input_ratio: String,
    visible_output_ratio: String,
    visible_power_ratio: String,
    connection_badge: String,
    server_confirmed_revision: u64,
    active_fault_codes: Vec<String>,
    bundle_sha256: String,
}

#[derive(Serialize)]
struct RcR102FaultCoverage {
    owner_phase_scope: &'static str,
    later_clause_owner_open: &'static str,
    route_disconnected_detected: bool,
    buffer_backpressure_detected: bool,
    storage_full_detected: bool,
    connection_degraded_detected: bool,
    permission_denied_detected: bool,
    visible_capacity_matches_ledger_exact: bool,
    negative_misleading_healthy_rejected: bool,
    negative_unauthorized_inspection_rejected: bool,
    negative_stale_revision_rejected: bool,
    negative_digest_tamper_rejected: bool,
    negative_invented_eta_rejected: bool,
    negative_optimistic_local_commit_rejected: bool,
    negative_denied_intent_rolled_back: bool,
    negative_capacity_mismatch_rejected: bool,
}

#[derive(Serialize)]
struct DiagnosticsVerificationReport {
    schema_version: &'static str,
    work_package: &'static str,
    all_seven_machine_states_verified: bool,
    distinct_non_color_shapes_count: usize,
    distinct_non_color_badges_count: usize,
    six_captures: Vec<CaptureStateSpec>,
    rc_r_102: RcR102FaultCoverage,
    diagnostics_sha256: String,
}

fn make_capture_spec(
    capture_id: &str,
    filename: &str,
    scenario: &str,
    recovered_to_status: &str,
    bundle: &DiagnosticProjectionBundle,
    override_shape: Option<&str>,
    override_badge: Option<&str>,
    override_expl: Option<&str>,
    override_hint: Option<&str>,
) -> CaptureStateSpec {
    let m = &bundle.machine_cards[0];
    CaptureStateSpec {
        capture_id: capture_id.to_string(),
        filename: filename.to_string(),
        scenario: scenario.to_string(),
        machine_status: m.status.as_str().to_string(),
        non_color_shape: override_shape.unwrap_or(&m.non_color_shape).to_string(),
        non_color_badge: override_badge.unwrap_or(&m.non_color_badge).to_string(),
        explanation_text: override_expl.unwrap_or(&m.explanation_text).to_string(),
        recovery_hint: override_hint.unwrap_or(&m.recovery_hint).to_string(),
        recovered_to_status: recovered_to_status.to_string(),
        visible_input_ratio: format!("{}/{}", m.visible_input_used, m.visible_input_max),
        visible_output_ratio: format!("{}/{}", m.visible_output_used, m.visible_output_max),
        visible_power_ratio: format!("{}/{} kW", m.visible_power_allocated_kw, m.visible_power_demand_kw),
        connection_badge: bundle.connection_badge.clone(),
        server_confirmed_revision: bundle.server_confirmed_revision,
        active_fault_codes: bundle.active_faults.iter().map(|f| f.code.clone()).collect(),
        bundle_sha256: bundle.bundle_sha256.clone(),
    }
}

fn main() {
    let perms = AuthoritativeFactoryState::default_permissions();

    // 1. Verify all 7 canonical docs/02 §8.2 machine states have unique non-color shapes & badges
    let mut shapes = BTreeSet::new();
    let mut badges = BTreeSet::new();
    let mut st = AuthoritativeFactoryState::seeded_m6_baseline();
    for s in [
        AuthoritativeMachineStatus::Idle,
        AuthoritativeMachineStatus::Running,
        AuthoritativeMachineStatus::NoInput,
        AuthoritativeMachineStatus::OutputBlocked,
        AuthoritativeMachineStatus::NoPower,
        AuthoritativeMachineStatus::Disabled,
        AuthoritativeMachineStatus::Faulted,
    ] {
        st.revision += 1;
        st.sim_tick += 30;
        let m = st.machines.get_mut("assembler.01").unwrap();
        m.status = s;
        m.remaining_eta_ms = if s == AuthoritativeMachineStatus::Running { Some(4_000) } else { None };
        let b = st.build_diagnostic_projection(&perms, "player_owner").unwrap();
        st.validate_projection_truthfulness(&b).unwrap();
        shapes.insert(b.machine_cards[0].non_color_shape.clone());
        badges.insert(b.machine_cards[0].non_color_badge.clone());
    }
    let all_seven_machine_states_verified = shapes.len() == 7 && badges.len() == 7;

    // 2. Seed exact 6 M6-013 runtime captures + verify each recovers cleanly!
    let mut captures = Vec::new();

    // Capture 1: input_starvation (no_input -> feed inputs -> running)
    let mut s1 = AuthoritativeFactoryState::seeded_m6_baseline();
    s1.revision = 10;
    {
        let m = s1.machines.get_mut("assembler.01").unwrap();
        m.status = AuthoritativeMachineStatus::NoInput;
        m.input_used = 0;
        m.remaining_eta_ms = None;
    }
    let b1 = s1.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s1.validate_projection_truthfulness(&b1).unwrap();
    s1.revision = 11;
    {
        let m = s1.machines.get_mut("assembler.01").unwrap();
        m.input_used = 4;
        m.status = AuthoritativeMachineStatus::Running;
        m.remaining_eta_ms = Some(6_000);
    }
    let b1_rec = s1.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s1.validate_projection_truthfulness(&b1_rec).unwrap();
    captures.push(make_capture_spec(
        "M6-013-CAP-01",
        "cap01_input_starvation.png",
        "input_starvation",
        b1_rec.machine_cards[0].status.as_str(),
        &b1,
        None,
        None,
        None,
        None,
    ));

    // Capture 2: output_blockage (output_blocked -> withdraw output -> idle)
    let mut s2 = AuthoritativeFactoryState::seeded_m6_baseline();
    s2.revision = 20;
    {
        let m = s2.machines.get_mut("assembler.01").unwrap();
        m.status = AuthoritativeMachineStatus::OutputBlocked;
        m.output_used = 4;
        m.remaining_eta_ms = None;
    }
    let b2 = s2.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s2.validate_projection_truthfulness(&b2).unwrap();
    s2.revision = 21;
    {
        let m = s2.machines.get_mut("assembler.01").unwrap();
        m.output_used = 0;
        m.status = AuthoritativeMachineStatus::Idle;
    }
    let b2_rec = s2.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s2.validate_projection_truthfulness(&b2_rec).unwrap();
    captures.push(make_capture_spec(
        "M6-013-CAP-02",
        "cap02_output_blockage.png",
        "output_blockage",
        b2_rec.machine_cards[0].status.as_str(),
        &b2,
        None,
        None,
        None,
        None,
    ));

    // Capture 3: missing_power (no_power -> refuel/close breaker -> running)
    let mut s3 = AuthoritativeFactoryState::seeded_m6_baseline();
    s3.revision = 30;
    s3.generator_kw = 0;
    s3.generator_coal_units = 0;
    {
        let m = s3.machines.get_mut("assembler.01").unwrap();
        m.status = AuthoritativeMachineStatus::NoPower;
        m.power_allocated_kw = 0;
        m.remaining_eta_ms = None;
    }
    let b3 = s3.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s3.validate_projection_truthfulness(&b3).unwrap();
    s3.revision = 31;
    s3.generator_kw = 10;
    s3.generator_coal_units = 5;
    {
        let m = s3.machines.get_mut("assembler.01").unwrap();
        m.power_allocated_kw = 4;
        m.status = AuthoritativeMachineStatus::Running;
        m.remaining_eta_ms = Some(6_000);
    }
    let b3_rec = s3.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s3.validate_projection_truthfulness(&b3_rec).unwrap();
    captures.push(make_capture_spec(
        "M6-013-CAP-03",
        "cap03_missing_power.png",
        "missing_power",
        b3_rec.machine_cards[0].status.as_str(),
        &b3,
        None,
        None,
        None,
        None,
    ));

    // Capture 4: disabled (disabled -> re-enable -> idle)
    let mut s4 = AuthoritativeFactoryState::seeded_m6_baseline();
    s4.revision = 40;
    {
        let m = s4.machines.get_mut("assembler.01").unwrap();
        m.status = AuthoritativeMachineStatus::Disabled;
        m.remaining_eta_ms = None;
    }
    let b4 = s4.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s4.validate_projection_truthfulness(&b4).unwrap();
    s4.revision = 41;
    s4.machines.get_mut("assembler.01").unwrap().status = AuthoritativeMachineStatus::Idle;
    let b4_rec = s4.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s4.validate_projection_truthfulness(&b4_rec).unwrap();
    captures.push(make_capture_spec(
        "M6-013-CAP-04",
        "cap04_disabled.png",
        "disabled",
        b4_rec.machine_cards[0].status.as_str(),
        &b4,
        None,
        None,
        None,
        None,
    ));

    // Capture 5: faulted (faulted -> reset fault -> idle)
    let mut s5 = AuthoritativeFactoryState::seeded_m6_baseline();
    s5.revision = 50;
    {
        let m = s5.machines.get_mut("assembler.01").unwrap();
        m.status = AuthoritativeMachineStatus::Faulted;
        m.fault_detail = Some("thermal interlock trip on assembler.01".to_string());
        m.remaining_eta_ms = None;
    }
    let b5 = s5.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s5.validate_projection_truthfulness(&b5).unwrap();
    s5.revision = 51;
    {
        let m = s5.machines.get_mut("assembler.01").unwrap();
        m.fault_detail = None;
        m.status = AuthoritativeMachineStatus::Idle;
    }
    let b5_rec = s5.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s5.validate_projection_truthfulness(&b5_rec).unwrap();
    captures.push(make_capture_spec(
        "M6-013-CAP-05",
        "cap05_faulted.png",
        "faulted",
        b5_rec.machine_cards[0].status.as_str(),
        &b5,
        None,
        None,
        None,
        None,
    ));

    // Capture 6: denied_action (Visitor attempts CONFIGURE_ASSEMBLER -> PERMISSION_DENIED rolled back cleanly, then Owner executes cleanly)
    let mut s6 = AuthoritativeFactoryState::seeded_m6_baseline();
    s6.revision = 60;
    s6.recent_intent_outcomes.push(IntentOutcomeView {
        request_id: "req-denied-01".to_string(),
        actor_id: "player_visitor".to_string(),
        operation: "CONFIGURE_ASSEMBLER".to_string(),
        authoritative_accepted: false,
        reason_code: "PERMISSION_DENIED".to_string(),
        committed_revision: 60,
    });
    let b6 = s6.build_diagnostic_projection(&perms, "player_visitor").unwrap();
    s6.validate_projection_truthfulness(&b6).unwrap();
    let mut s6_rec = s6.clone();
    s6_rec.revision = 61;
    s6_rec.recent_intent_outcomes.push(IntentOutcomeView {
        request_id: "req-owner-01".to_string(),
        actor_id: "player_owner".to_string(),
        operation: "CONFIGURE_ASSEMBLER".to_string(),
        authoritative_accepted: true,
        reason_code: "OK".to_string(),
        committed_revision: 61,
    });
    let b6_rec = s6_rec.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s6_rec.validate_projection_truthfulness(&b6_rec).unwrap();
    let owner_recovered = b6_rec
        .if08_snapshot
        .intent_outcomes
        .iter()
        .any(|o| o.actor_id == "player_owner" && o.operation == "CONFIGURE_ASSEMBLER" && o.authoritative_accepted);
    let cap6_recovered_status = if owner_recovered {
        "accepted_for_owner_actor"
    } else {
        "recovery_failed"
    };
    captures.push(make_capture_spec(
        "M6-013-CAP-06",
        "cap06_denied_action.png",
        "denied_action",
        cap6_recovered_status,
        &b6,
        Some("SHIELD_X"),
        Some("[DENIED]"),
        Some("Action 'CONFIGURE_ASSEMBLER' denied for player_visitor: PERMISSION_DENIED."),
        Some("Request Owner/Group permission or retry with an authorized actor."),
    ));

    // 3. RC-R-102 Infrastructure Fault Matrix (route, buffer, storage, connection, permission)
    let mut s_infra = AuthoritativeFactoryState::seeded_m6_baseline();
    s_infra.revision = 70;
    s_infra.network_connected = false;
    s_infra.storages.get_mut("storage.01").unwrap().used_items = 16; // full 16/16
    s_infra.routes.get_mut("belt.01").unwrap().connected = false; // disconnected
    s_infra.routes.insert(
        "belt.02".to_string(),
        wf_diagnostics_core::AuthoritativeRouteLedger {
            route_id: "belt.02".to_string(),
            from_node: "extractor.01".to_string(),
            to_node: "smelter.01".to_string(),
            connected: true,
            buffered_items: 6,
            capacity_items: 6,
            backpressured: true,
        },
    );
    s_infra.recent_intent_outcomes.push(IntentOutcomeView {
        request_id: "req-denied-infra".to_string(),
        actor_id: "player_visitor".to_string(),
        operation: "WITHDRAW_STORAGE".to_string(),
        authoritative_accepted: false,
        reason_code: "PERMISSION_DENIED".to_string(),
        committed_revision: 70,
    });
    let b_infra = s_infra.build_diagnostic_projection(&perms, "player_owner").unwrap();
    s_infra.validate_projection_truthfulness(&b_infra).unwrap();

    let codes: BTreeSet<String> = b_infra.active_faults.iter().map(|f| f.code.clone()).collect();
    let route_disconnected_detected = codes.contains("ROUTE_DISCONNECTED");
    let buffer_backpressure_detected = codes.contains("BUFFER_OVERFLOW_BACKPRESSURE");
    let storage_full_detected = codes.contains("STORAGE_CAPACITY_FULL");
    let connection_degraded_detected = codes.contains("CONNECTION_DEGRADED_RECONNECTING");
    let permission_denied_detected = codes.contains("PERMISSION_DENIED");
    let visible_capacity_matches_ledger_exact = b_infra.machine_cards.iter().all(|c| {
        s_infra.machines.get(&c.machine_id).map(|m| {
            c.visible_input_used == m.input_used
                && c.visible_input_max == m.input_max
                && c.visible_output_used == m.output_used
                && c.visible_output_max == m.output_max
                && c.visible_power_allocated_kw == m.power_allocated_kw
                && c.visible_power_demand_kw == m.power_demand_kw
        }).unwrap_or(false)
    }) && b_infra.storage_cards.iter().all(|c| {
        s_infra.storages.get(&c.storage_id).map(|st| {
            c.visible_used_items == st.used_items && c.visible_max_items == st.max_items
        }).unwrap_or(false)
    }) && b_infra.route_cards.iter().all(|c| {
        s_infra.routes.get(&c.route_id).map(|r| {
            c.visible_buffered == r.buffered_items
                && c.visible_capacity == r.capacity_items
                && c.connected == r.connected
                && c.backpressured == r.backpressured
        }).unwrap_or(false)
    });

    // 4. Negative controls (all 8 fail-closed checks!)
    let negative_unauthorized_inspection_rejected = s_infra
        .build_diagnostic_projection(&perms, "player_unauth")
        .err()
        .map(|e| e.code == "UNAUTHORIZED_INSPECTION")
        .unwrap_or(false);

    let mut bad_healthy = b3.clone();
    bad_healthy.machine_cards[0].status = AuthoritativeMachineStatus::Running;
    bad_healthy.bundle_sha256 = bad_healthy.compute_sha256();
    let negative_misleading_healthy_rejected = s3_for_neg(&bad_healthy);

    let mut bad_eta = b3.clone();
    bad_eta.machine_cards[0].eta_ms = Some(500);
    bad_eta.bundle_sha256 = bad_eta.compute_sha256();
    let mut s3_halted = AuthoritativeFactoryState::seeded_m6_baseline();
    s3_halted.revision = 30;
    s3_halted.generator_kw = 0;
    s3_halted.generator_coal_units = 0;
    {
        let m = s3_halted.machines.get_mut("assembler.01").unwrap();
        m.status = AuthoritativeMachineStatus::NoPower;
        m.power_allocated_kw = 0;
        m.remaining_eta_ms = None;
    }
    let negative_invented_eta_rejected = s3_halted
        .validate_projection_truthfulness(&bad_eta)
        .err()
        .map(|e| e.code == "INVENTED_ETA_WHEN_HALTED")
        .unwrap_or(false);

    let mut bad_cap = b_infra.clone();
    bad_cap.storage_cards[0].visible_used_items = 0;
    bad_cap.bundle_sha256 = bad_cap.compute_sha256();
    let negative_capacity_mismatch_rejected = s_infra
        .validate_projection_truthfulness(&bad_cap)
        .err()
        .map(|e| e.code == "CAPACITY_LEDGER_MISMATCH")
        .unwrap_or(false);

    let (
        negative_optimistic_local_commit_rejected,
        negative_stale_revision_rejected,
        negative_digest_tamper_rejected,
        negative_denied_intent_rolled_back,
    ) = verify_if08_receiver_guards(&b5, &b6).unwrap();

    let mut h = CanonicalHasher::new("wf-f009-diagnostics-report/1.0");
    for c in &captures {
        h.write_str(&c.capture_id);
        h.write_str(&c.bundle_sha256);
    }
    h.write_str(&b_infra.bundle_sha256);
    let diagnostics_sha256 = h.finalize_hex();

    let report = DiagnosticsVerificationReport {
        schema_version: "1.0",
        work_package: "WP-F-009",
        all_seven_machine_states_verified,
        distinct_non_color_shapes_count: shapes.len(),
        distinct_non_color_badges_count: badges.len(),
        six_captures: captures,
        rc_r_102: RcR102FaultCoverage {
            owner_phase_scope: "M6 scoped machine and logistics diagnostics; later variants rerun under owning milestones",
            later_clause_owner_open: "WP-F-017 (M7)",
            route_disconnected_detected,
            buffer_backpressure_detected,
            storage_full_detected,
            connection_degraded_detected,
            permission_denied_detected,
            visible_capacity_matches_ledger_exact,
            negative_misleading_healthy_rejected,
            negative_unauthorized_inspection_rejected,
            negative_stale_revision_rejected,
            negative_digest_tamper_rejected,
            negative_invented_eta_rejected,
            negative_optimistic_local_commit_rejected,
            negative_denied_intent_rolled_back,
            negative_capacity_mismatch_rejected,
        },
        diagnostics_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

fn s3_for_neg(bad_healthy: &DiagnosticProjectionBundle) -> bool {
    let mut s3_halted = AuthoritativeFactoryState::seeded_m6_baseline();
    s3_halted.revision = 30;
    s3_halted.generator_kw = 0;
    s3_halted.generator_coal_units = 0;
    {
        let m = s3_halted.machines.get_mut("assembler.01").unwrap();
        m.status = AuthoritativeMachineStatus::NoPower;
        m.power_allocated_kw = 0;
        m.remaining_eta_ms = None;
    }
    s3_halted
        .validate_projection_truthfulness(bad_healthy)
        .err()
        .map(|e| e.code == "MISLEADING_HEALTHY_PROJECTION")
        .unwrap_or(false)
}
