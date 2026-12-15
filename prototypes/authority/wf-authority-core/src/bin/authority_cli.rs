use std::env;
use std::process;
use wf_authority_core::envelope::{CommandEnvelope, CommandReceipt, DenialCode, Operation};
use wf_authority_core::identity::{AuthSession, Vec3Pos};
use wf_authority_core::permissions::RoleTier;
use wf_authority_core::WorldEnvelopeServer;

#[derive(serde::Serialize)]
struct CaseRow {
    id: String,
    expected_accepted: bool,
    actual_accepted: bool,
    denial_reason: Option<DenialCode>,
    replayed_idempotent: bool,
    post_revision: u64,
    passed: bool,
}

#[derive(serde::Serialize)]
struct EnvelopeMatrixOutput {
    scenario: String,
    final_revision: u64,
    structures_count: usize,
    all_passed: bool,
    cases: Vec<CaseRow>,
}

fn env_cmd(s: &AuthSession, req_id: &str, rev: u64, op: Operation) -> CommandEnvelope {
    CommandEnvelope {
        schema_version: 1,
        actor_player_id: s.player_id.clone(),
        session_id: s.session_id.clone(),
        session_token: s.token_mac.clone(),
        request_id: req_id.to_string(),
        reconnect_epoch: s.reconnect_epoch,
        expected_revision: rev,
        payload_bytes: 256,
        operation: op,
    }
}

fn record_row(id: &str, r: CommandReceipt, exp_acc: bool, exp_den: Option<DenialCode>, exp_rep: bool) -> CaseRow {
    let passed = r.accepted == exp_acc && r.denial_reason == exp_den && r.replayed_idempotent == exp_rep;
    CaseRow {
        id: id.to_string(),
        expected_accepted: exp_acc,
        actual_accepted: r.accepted,
        denial_reason: r.denial_reason,
        replayed_idempotent: r.replayed_idempotent,
        post_revision: r.post_revision,
        passed,
    }
}

fn run_envelope_matrix(force_neg: Option<&str>) -> EnvelopeMatrixOutput {
    let mut srv = WorldEnvelopeServer::new("wf-m2-secret");
    let owner = srv.register_player("player_owner", "sess_owner", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 20);
    let visitor = srv.register_player("player_visitor", "sess_visitor", RoleTier::Visitor, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 20);
    let place_op = Operation::PlaceStructure {
        structure_id: "smelter_alpha".to_string(),
        archetype: "machine_smelter".to_string(),
        pos: Vec3Pos { x: 1.5, y: 0.0, z: 1.0 },
    };

    let mut cases = Vec::new();
    let r1 = srv.process_command(env_cmd(&owner, "req_01", 1, place_op.clone()));
    cases.push(record_row("valid_owner_place", r1, true, None, false));

    let r2 = srv.process_command(env_cmd(&owner, "req_01", 1, place_op));
    cases.push(record_row("duplicate_same_payload_idempotent", r2, true, None, true));

    let bad_conflict = Operation::PlaceStructure {
        structure_id: "smelter_conflict".to_string(),
        archetype: "machine_smelter".to_string(),
        pos: Vec3Pos { x: 2.0, y: 0.0, z: 1.0 },
    };
    let r3 = srv.process_command(env_cmd(&owner, "req_01", 1, bad_conflict));
    if force_neg == Some("conflict") && !r3.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:reused_id_changed_payload_denied");
        process::exit(11);
    }
    cases.push(record_row("reused_id_changed_payload_denied", r3, false, Some(DenialCode::IdempotencyKeyConflict), false));

    let r4 = srv.process_command(env_cmd(
        &visitor,
        "req_v1",
        2,
        Operation::PlaceStructure {
            structure_id: "visitor_illegal".to_string(),
            archetype: "bay".to_string(),
            pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 },
        },
    ));
    if force_neg == Some("visitor") && !r4.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:unauthorized_visitor_denied");
        process::exit(12);
    }
    cases.push(record_row("unauthorized_visitor_denied", r4, false, Some(DenialCode::PermissionDenied), false));

    let r5 = srv.process_command(env_cmd(
        &owner,
        "req_far",
        2,
        Operation::PlaceStructure {
            structure_id: "too_far".to_string(),
            archetype: "bay".to_string(),
            pos: Vec3Pos { x: 20.0, y: 0.0, z: 0.0 },
        },
    ));
    if force_neg == Some("range") && !r5.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:out_of_range_denied");
        process::exit(13);
    }
    cases.push(record_row("out_of_range_denied", r5, false, Some(DenialCode::OutOfRange), false));

    let r6 = srv.process_command(env_cmd(&owner, "req_stale", 1, Operation::MoveIntent { delta: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } }));
    if force_neg == Some("stale_rev") && !r6.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:stale_revision_denied");
        process::exit(14);
    }
    cases.push(record_row("stale_revision_denied", r6, false, Some(DenialCode::StaleRevision), false));

    let mut forged = env_cmd(&owner, "req_forged", 2, Operation::MoveIntent { delta: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
    forged.session_token = "forged_mac".to_string();
    let r7 = srv.process_command(forged);
    if force_neg == Some("forged") && !r7.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:forged_token_denied");
        process::exit(15);
    }
    cases.push(record_row("forged_token_denied", r7, false, Some(DenialCode::InvalidSessionToken), false));

    srv.sessions.get_mut("sess_owner").unwrap().revoked = true;
    let r8 = srv.process_command(env_cmd(&owner, "req_revoked", 2, Operation::MoveIntent { delta: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } }));
    if force_neg == Some("revoked") && !r8.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:revoked_session_denied");
        process::exit(16);
    }
    cases.push(record_row("revoked_session_denied", r8, false, Some(DenialCode::SessionRevoked), false));

    let all_passed = cases.iter().all(|c| c.passed) && srv.revision == 2 && srv.structures.len() == 1;
    EnvelopeMatrixOutput {
        scenario: "envelope-matrix".to_string(),
        final_revision: srv.revision,
        structures_count: srv.structures.len(),
        all_passed,
        cases,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let scenario = args.iter().find_map(|a| a.strip_prefix("--scenario=")).unwrap_or("envelope-matrix");
    let force_neg = args.iter().find_map(|a| a.strip_prefix("--fail-on-deny="));

    match scenario {
        "envelope-matrix" => {
            let out = run_envelope_matrix(force_neg);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
            if !out.all_passed {
                process::exit(2);
            }
        }
        other => {
            eprintln!("unknown scenario: {other}");
            process::exit(2);
        }
    }
}
