use std::env;
use std::process;
use wf_authority_core::envelope::{CommandEnvelope, CommandReceipt, DenialCode, Operation};
use wf_authority_core::identity::{AuthSession, ModerationState, Vec3Pos};
use wf_authority_core::journal::JournalEntry;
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

#[derive(serde::Serialize)]
struct M2TransactionsOutput {
    schema_version: String,
    work_package: String,
    slice_id: String,
    outputs_covered: Vec<String>,
    scenario: String,
    initial_stock: u32,
    accepted_take_qty: u32,
    remaining_stock: u32,
    conserved_total: u32,
    conservation_verified: bool,
    fuzz_200_ops_conserved: bool,
    journal_chain_verified: bool,
    stale_client_discarded_on_reconnect: bool,
    client_completion_authority: bool,
    d01_selection_locked: bool,
    d02_selection_locked: bool,
    d20_selection_locked: bool,
    external_spend_usd: u32,
    public_release_authorized: bool,
    cases: Vec<CaseRow>,
    journal_entries: Vec<JournalEntry>,
    chain_head_digest: String,
    all_passed: bool,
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

fn record_row(id: &str, r: &CommandReceipt, exp_acc: bool, exp_den: Option<DenialCode>, exp_rep: bool) -> CaseRow {
    let passed = r.accepted == exp_acc && r.denial_reason == exp_den && r.replayed_idempotent == exp_rep;
    CaseRow {
        id: id.to_string(),
        expected_accepted: exp_acc,
        actual_accepted: r.accepted,
        denial_reason: r.denial_reason.clone(),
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
    cases.push(record_row("valid_owner_place", &r1, true, None, false));

    let r2 = srv.process_command(env_cmd(&owner, "req_01", 1, place_op));
    cases.push(record_row("duplicate_same_payload_idempotent", &r2, true, None, true));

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
    cases.push(record_row("reused_id_changed_payload_denied", &r3, false, Some(DenialCode::IdempotencyKeyConflict), false));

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
    cases.push(record_row("unauthorized_visitor_denied", &r4, false, Some(DenialCode::PermissionDenied), false));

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
    cases.push(record_row("out_of_range_denied", &r5, false, Some(DenialCode::OutOfRange), false));

    let r6 = srv.process_command(env_cmd(&owner, "req_stale", 1, Operation::MoveIntent { delta: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } }));
    if force_neg == Some("stale_rev") && !r6.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:stale_revision_denied");
        process::exit(14);
    }
    cases.push(record_row("stale_revision_denied", &r6, false, Some(DenialCode::StaleRevision), false));

    let mut forged = env_cmd(&owner, "req_forged", 2, Operation::MoveIntent { delta: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
    forged.session_token = "forged_mac".to_string();
    let r7 = srv.process_command(forged);
    if force_neg == Some("forged") && !r7.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:forged_token_denied");
        process::exit(15);
    }
    cases.push(record_row("forged_token_denied", &r7, false, Some(DenialCode::InvalidSessionToken), false));

    srv.sessions.get_mut("sess_owner").unwrap().revoked = true;
    let r8 = srv.process_command(env_cmd(&owner, "req_revoked", 2, Operation::MoveIntent { delta: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } }));
    if force_neg == Some("revoked") && !r8.accepted {
        eprintln!("NEGATIVE_ENVELOPE_PROBE:revoked_session_denied");
        process::exit(16);
    }
    cases.push(record_row("revoked_session_denied", &r8, false, Some(DenialCode::SessionRevoked), false));

    let all_passed = cases.iter().all(|c| c.passed) && srv.revision == 2 && srv.structures.len() == 1;
    EnvelopeMatrixOutput {
        scenario: "envelope-matrix".to_string(),
        final_revision: srv.revision,
        structures_count: srv.structures.len(),
        all_passed,
        cases,
    }
}

fn run_m2_transactions(fail_on: Option<&str>) -> M2TransactionsOutput {
    let mut srv = WorldEnvelopeServer::new("wf-m2-secret");
    let mut p1 = srv.register_player("p1_miner", "sess_p1", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 50);
    let p2 = srv.register_player("p2_builder", "sess_p2", RoleTier::GroupMember, Vec3Pos { x: 1.0, y: 0.0, z: 0.0 }, 50);
    let p_vis = srv.register_player("p3_visitor", "sess_vis", RoleTier::Visitor, Vec3Pos { x: 1.0, y: 0.0, z: 0.0 }, 50);
    srv.seed_container("chest_ore_01", "iron_ore", 10);

    let mut cases = Vec::new();
    let take_7 = Operation::TakeItem {
        container_id: "chest_ore_01".to_string(),
        item_id: "iron_ore".to_string(),
        quantity: 7,
        target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
    };

    // 1. P1 takes 7 from 10 -> accepted, remaining 3
    let r1 = srv.process_command(env_cmd(&p1, "req_take_a", 1, take_7.clone()));
    cases.push(record_row("p1_take_7_from_10_accepted", &r1, true, None, false));

    // 2. Competing P2 take 7 from remaining 3 -> InsufficientStock, zero mutation
    let r2 = srv.process_command(env_cmd(&p2, "req_take_b", 2, take_7.clone()));
    if fail_on == Some("double-take") && !r2.accepted && r2.denial_reason == Some(DenialCode::InsufficientStock) {
        eprintln!("NEGATIVE_TX_PROBE:competing_second_7_denied");
        process::exit(21);
    }
    cases.push(record_row("p2_competing_take_7_denied", &r2, false, Some(DenialCode::InsufficientStock), false));

    // 3. Reconnect P1 with stale client_known_revision=1 and replay original req_take_a -> exact cached receipt, no double deduct
    p1 = srv.bump_reconnect_session("p1_miner", "sess_p1").unwrap();
    let mut sync_cmd = env_cmd(&p1, "req_sync_p1", 2, Operation::ReconnectSync { client_known_revision: 1 });
    sync_cmd.expected_revision = 2;
    let r_sync = srv.process_command(sync_cmd);
    let stale_client_discarded = r_sync.accepted && r_sync.post_revision == 2 && r_sync.pre_revision == 1;
    cases.push(record_row("p1_reconnect_sync_discards_stale", &r_sync, true, None, false));

    let r_replay = srv.process_command(env_cmd(&p1, "req_take_a", 1, take_7.clone()));
    cases.push(record_row("p1_reconnect_repeat_take_idempotent", &r_replay, true, None, true));

    // 4. Over-deposit (P2 holds 0 iron_ore and attempts DepositItem 5) -> InsufficientStock, 0 minting
    let r_overdep = srv.process_command(env_cmd(&p2, "req_p2_overdep", 2, Operation::DepositItem {
        container_id: "chest_ore_01".to_string(),
        item_id: "iron_ore".to_string(),
        quantity: 5,
        target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
    }));
    cases.push(record_row("p2_overdeposit_denied_no_minting", &r_overdep, false, Some(DenialCode::InsufficientStock), false));

    if fail_on == Some("negative-stock") {
        let overdraw = srv.process_command(env_cmd(&p2, "req_overdraw", 2, Operation::TakeItem {
            container_id: "chest_ore_01".to_string(),
            item_id: "iron_ore".to_string(),
            quantity: 999,
            target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
        }));
        let zero_take = srv.process_command(env_cmd(&p2, "req_zero", 2, Operation::TakeItem {
            container_id: "chest_ore_01".to_string(),
            item_id: "iron_ore".to_string(),
            quantity: 0,
            target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
        }));
        if !overdraw.accepted && !zero_take.accepted
            && overdraw.denial_reason == Some(DenialCode::InsufficientStock)
            && zero_take.denial_reason == Some(DenialCode::InvalidQuantity)
            && !r_overdep.accepted
            && srv.ledger.available_of("chest_ore_01", "iron_ore") == 3
        {
            eprintln!("NEGATIVE_TX_PROBE:overdraw_overdeposit_and_zero_denied");
            process::exit(22);
        }
    }

    // 5. Visitor withdraw denied + bad schema version + oversized payload + suspended player
    let r_vis = srv.process_command(env_cmd(&p_vis, "req_vis_take", 2, take_7));
    cases.push(record_row("visitor_take_denied", &r_vis, false, Some(DenialCode::PermissionDenied), false));

    let mut bad_ver = env_cmd(&p1, "req_ver", 2, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } });
    bad_ver.schema_version = 99;
    let r_ver = srv.process_command(bad_ver);
    cases.push(record_row("unsupported_schema_version_denied", &r_ver, false, Some(DenialCode::UnsupportedSchemaVersion), false));

    let mut bad_size = env_cmd(&p1, "req_big", 2, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } });
    bad_size.payload_bytes = 8192;
    let r_size = srv.process_command(bad_size);
    cases.push(record_row("oversized_payload_denied", &r_size, false, Some(DenialCode::PayloadTooLarge), false));

    let p_susp = srv.register_player("p4_susp", "sess_susp", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 10);
    srv.identities.get_mut("p4_susp").unwrap().moderation_state = ModerationState::Suspended;
    let r_susp = srv.process_command(env_cmd(&p_susp, "req_susp", 2, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } }));
    cases.push(record_row("suspended_player_denied", &r_susp, false, Some(DenialCode::PlayerSuspended), false));

    // Real fault-injection probe: clear durable_committed on an accepted journal entry and verify verify_chain() rejects it
    if fail_on == Some("client-commit-before-journal") {
        let mut forged = srv.journal.clone();
        let mutated = forged.entries.iter_mut().any(|e| {
            if e.accepted {
                e.durable_committed = false;
                true
            } else {
                false
            }
        });
        if mutated && !forged.verify_chain() {
            eprintln!("NEGATIVE_TX_PROBE:verify_chain_rejected_unjournaled_ack");
            process::exit(23);
        }
    }

    // 6. Unclamped 200-op deterministic fuzz conservation verify (invalid over-draws/over-deposits denied naturally)
    let mut fuzz_srv = WorldEnvelopeServer::new("wf-m2-fuzz");
    let fp = fuzz_srv.register_player("fuzz_p", "fuzz_sess", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 500);
    fuzz_srv.seed_container("vault", "alloy", 100);
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut fuzz_ok = true;
    for step in 0..200u64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        fuzz_srv.tick += 10;
        let qty = ((seed >> 32) % 12) as u32 + 1;
        let op = if (seed & 1) == 0 {
            Operation::TakeItem {
                container_id: "vault".to_string(),
                item_id: "alloy".to_string(),
                quantity: qty,
                target_pos: Vec3Pos { x: 0.0, y: 0.0, z: 0.0 },
            }
        } else {
            Operation::DepositItem {
                container_id: "vault".to_string(),
                item_id: "alloy".to_string(),
                quantity: qty,
                target_pos: Vec3Pos { x: 0.0, y: 0.0, z: 0.0 },
            }
        };
        let _ = fuzz_srv.process_command(env_cmd(&fp, &format!("fuzz_{step}"), fuzz_srv.revision, op));
        if fuzz_srv.ledger.initial_totals.get("alloy").copied() != Some(100) || !fuzz_srv.ledger.assert_conserved("alloy") {
            fuzz_ok = false;
        }
    }

    // Real fault-injection probe: inject +1 phantom stock directly into container and verify assert_conserved() rejects it
    if fail_on == Some("non-conserved-fuzz") {
        let cur = fuzz_srv.ledger.available_of("vault", "alloy");
        fuzz_srv.ledger.available.get_mut("vault").unwrap().insert("alloy".to_string(), cur + 1);
        if !fuzz_srv.ledger.assert_conserved("alloy") {
            eprintln!("NEGATIVE_TX_PROBE:assert_conserved_rejected_phantom_mint");
            process::exit(24);
        }
    }

    let rem = srv.ledger.available_of("chest_ore_01", "iron_ore");
    let took = srv.ledger.player_holding_of("p1_miner", "iron_ore");
    let conserved = srv.ledger.total_conserved_of("iron_ore");
    let conservation_verified = rem == 3
        && took == 7
        && conserved == 10
        && srv.ledger.initial_totals.get("iron_ore").copied() == Some(10)
        && srv.ledger.assert_conserved("iron_ore");
    let journal_chain_verified = srv.journal.verify_chain() && fuzz_srv.journal.verify_chain();
    let all_passed = cases.iter().all(|c| c.passed) && conservation_verified && fuzz_ok && journal_chain_verified && stale_client_discarded;

    M2TransactionsOutput {
        schema_version: "1.0".to_string(),
        work_package: "WP-202".to_string(),
        slice_id: "AP-202-02".to_string(),
        outputs_covered: vec!["WP-202/OUT-01".to_string(), "WP-202/OUT-02".to_string()],
        scenario: "m2-transactions".to_string(),
        initial_stock: 10,
        accepted_take_qty: took,
        remaining_stock: rem,
        conserved_total: conserved,
        conservation_verified,
        fuzz_200_ops_conserved: fuzz_ok,
        journal_chain_verified,
        stale_client_discarded_on_reconnect: stale_client_discarded,
        client_completion_authority: false,
        d01_selection_locked: false,
        d02_selection_locked: false,
        d20_selection_locked: false,
        external_spend_usd: 0,
        public_release_authorized: false,
        cases,
        journal_entries: srv.journal.entries,
        chain_head_digest: srv.journal.chain_head_digest,
        all_passed,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let scenario = args.iter().find_map(|a| a.strip_prefix("--scenario=")).unwrap_or("envelope-matrix");
    let force_neg = args.iter().find_map(|a| a.strip_prefix("--fail-on-deny="));
    let fail_on = args.iter().find_map(|a| a.strip_prefix("--fail-on="));

    match scenario {
        "envelope-matrix" => {
            let out = run_envelope_matrix(force_neg);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
            if !out.all_passed {
                process::exit(2);
            }
        }
        "m2-transactions" => {
            let out = run_m2_transactions(fail_on);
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
