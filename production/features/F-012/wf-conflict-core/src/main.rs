use serde::Serialize;
use std::collections::BTreeMap;
use wf_authority_core::identity::AuthSession;
use wf_authority_core::permissions::RoleTier;
use wf_conflict_core::{
    ConflictFeedbackEvent, ConflictWorld, TargetActionOp, M6_CONFLICT_AUTH_SECRET,
};

#[derive(Serialize)]
struct RoleMatrixCell {
    role: String,
    op: String,
    expected_allow: bool,
    actual_allow: bool,
    leaked_private_state: bool,
}

#[derive(Serialize)]
struct M6014Report {
    m8_role_hierarchy_rejected: bool,
    matrix_cells_checked: usize,
    all_matrix_cells_exact: bool,
    zero_leaked_private_state: bool,
    mid_action_revocation_denied_at_commit: bool,
    mid_action_revocation_zero_state_mutation: bool,
    mid_action_revocation_zero_leak: bool,
    matrix_sample: Vec<RoleMatrixCell>,
}

#[derive(Serialize)]
struct M6017Report {
    protected_core_attack_denied: bool,
    protected_core_hp_unchanged: bool,
    unauthorized_attacker_denied: bool,
    out_of_range_attack_denied: bool,
    legal_damage_applied: bool,
    idempotent_damage_replay_zero_double_hit: bool,
    cooldown_attack_denied: bool,
    unauthorized_repair_denied: bool,
    paid_repair_succeeded: bool,
    idempotent_repair_zero_double_charge: bool,
    repair_cost_consumed_once_wood: u64,
    repair_cost_consumed_once_scrap: u64,
    feedback_events_count: usize,
    feedback_journal: Vec<ConflictFeedbackEvent>,
    snapshot_roundtrip_bit_exact: bool,
    snapshot_tamper_rejected: bool,
    conserved_final: bool,
}

#[derive(Serialize)]
struct ConflictVerificationReport {
    schema_version: &'static str,
    work_package: &'static str,
    m6_014: M6014Report,
    m6_017: M6017Report,
    conflict_sha256: String,
}

fn main() {
    let mut w = ConflictWorld::seeded_m6_conflict_arena();
    let mut sessions = BTreeMap::new();
    for pid in ["player_owner", "player_group", "player_visitor", "player_unauth", "player_raider"] {
        let sid = format!("sess-{}", pid);
        let s = AuthSession::issue(M6_CONFLICT_AUTH_SECRET, pid, &sid, 1, 100);
        sessions.insert(sid, s);
    }

    // === M6-014 ===
    let m8_role_hierarchy_rejected = w
        .create_custom_subrole_m8_guard("sub_officer")
        .err()
        .map(|e| e.code == "M8_ROLE_HIERARCHY_DISALLOWED_IN_M6")
        .unwrap_or(false);

    let actors = [
        ("player_owner", RoleTier::Owner, "Owner"),
        ("player_group", RoleTier::GroupMember, "GroupMember"),
        ("player_visitor", RoleTier::Visitor, "Visitor"),
        ("player_unauth", RoleTier::Unauthorized, "Unauthorized"),
    ];
    let mut cells = Vec::new();
    let mut all_exact = true;
    let mut zero_leak = true;
    for (pid, tier, label) in actors {
        let sid = format!("sess-{}", pid);
        let tok = sessions[&sid].token_mac.clone();
        for op in TargetActionOp::all() {
            let expected_allow = match tier {
                RoleTier::Owner => true,
                RoleTier::GroupMember => !matches!(op, TargetActionOp::MachineConfigure | TargetActionOp::PlacementModify),
                RoleTier::Visitor => matches!(op, TargetActionOp::StorageView | TargetActionOp::MachineView),
                RoleTier::Unauthorized => false,
            };
            let rec = w.execute_permission_check(&sessions, &format!("m614-{}-{}", pid, op.as_str()), pid, &sid, &tok, "workshop.core.01", op);
            let leaked = !rec.accepted && rec.authorized_state_summary.is_some();
            if rec.accepted != expected_allow { all_exact = false; }
            if leaked { zero_leak = false; }
            cells.push(RoleMatrixCell {
                role: label.to_string(),
                op: op.as_str().to_string(),
                expected_allow,
                actual_allow: rec.accepted,
                leaked_private_state: leaked,
            });
        }
    }

    let o_sid = "sess-player_owner";
    let o_tok = sessions[o_sid].token_mac.clone();
    let sid_g = "sess-player_group";
    let tok_g = sessions[sid_g].token_mac.clone();
    let ticket = w
        .prepare_pending_action(&sessions, "m614-inflight-1", "player_group", sid_g, &tok_g, "workshop.core.01", TargetActionOp::StorageWithdraw)
        .unwrap();
    w.revoke_actor_grant(&sessions, "player_owner", o_sid, &o_tok, "player_group").unwrap();
    let digest_before = w.canonical_sha256();
    let rev_rec = w.commit_permission_action(&sessions, &ticket);
    let mid_action_revocation_denied_at_commit =
        !rev_rec.accepted && rev_rec.denial_code.as_deref() == Some("PERMISSION_REVOKED_BEFORE_COMMIT");
    let mid_action_revocation_zero_state_mutation = w.canonical_sha256() == digest_before;
    let mid_action_revocation_zero_leak = rev_rec.authorized_state_summary.is_none() && rev_rec.committed_revision == 0;

    // === M6-017 ===
    let r_sid = "sess-player_raider";
    let r_tok = sessions[r_sid].token_mac.clone();
    let v_sid = "sess-player_visitor";
    let v_tok = sessions[v_sid].token_mac.clone();

    let core_att = w.submit_damage(&sessions, "m617-core-1", "player_raider", r_sid, &r_tok, "workshop.core.01", [102_000, 100_000, 10_000], 50, 1_000);
    let protected_core_attack_denied = !core_att.accepted && core_att.denial_code.as_deref() == Some("PROTECTED_CORE_IMMUTABLE");
    let protected_core_hp_unchanged = w.structures["workshop.core.01"].hp == 1_000;

    let unauth_att = w.submit_damage(&sessions, "m617-vis-1", "player_visitor", v_sid, &v_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 40, 1_000);
    let unauthorized_attacker_denied = !unauth_att.accepted && unauth_att.denial_code.as_deref() == Some("ATTACK_NOT_PERMITTED");

    let oor_att = w.submit_damage(&sessions, "m617-oor-1", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [150_000, 100_000, 10_000], 40, 1_000);
    let out_of_range_attack_denied = !oor_att.accepted && oor_att.denial_code.as_deref() == Some("OUT_OF_RANGE");

    let ok_att = w.submit_damage(&sessions, "m617-hit-1", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [122_000, 100_000, 10_000], 50, 2_000);
    let legal_damage_applied = ok_att.accepted && ok_att.damage_applied_hp == 50 && ok_att.target_hp_after == 150;

    let rep_att = w.submit_damage(&sessions, "m617-hit-1", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [122_000, 100_000, 10_000], 50, 2_000);
    let idempotent_damage_replay_zero_double_hit =
        rep_att.accepted && rep_att.replayed_idempotent && w.structures["outpost.obstacle.01"].hp == 150;

    let cd_att = w.submit_damage(&sessions, "m617-cd-1", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [122_000, 100_000, 10_000], 30, 3_000);
    let cooldown_attack_denied = !cd_att.accepted && cd_att.denial_code.as_deref() == Some("ATTACK_ON_COOLDOWN");

    let bad_rep = w.submit_repair(&sessions, "m617-rep-vis", "player_visitor", v_sid, &v_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_000);
    let unauthorized_repair_denied = !bad_rep.accepted && bad_rep.denial_code.as_deref() == Some("PERMISSION_DENIED");

    let rep1 = w.submit_repair(&sessions, "m617-rep-1", "player_owner", o_sid, &o_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_000);
    let paid_repair_succeeded = rep1.accepted && !rep1.replayed_idempotent && rep1.hp_restored == 50 && rep1.target_hp_after == 200;

    let rep2 = w.submit_repair(&sessions, "m617-rep-1", "player_owner", o_sid, &o_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_000);
    let idempotent_repair_zero_double_charge =
        rep2.accepted && rep2.replayed_idempotent
            && w.player_inventories["player_owner"]["resource.wood"] == 8
            && w.player_inventories["player_owner"]["resource.scrap"] == 5;

    let snap = w.export_verified_snapshot();
    let loaded = ConflictWorld::verify_and_load_snapshot(&snap).unwrap();
    let snapshot_roundtrip_bit_exact = w.canonical_sha256() == loaded.canonical_sha256();
    let mut bad_snap = snap.clone();
    bad_snap.world.structures.get_mut("workshop.core.01").unwrap().is_protected_core = false;
    let snapshot_tamper_rejected = ConflictWorld::verify_and_load_snapshot(&bad_snap)
        .err()
        .map(|e| e.code == "SNAPSHOT_DIGEST_MISMATCH")
        .unwrap_or(false);

    let conflict_sha256 = w.canonical_sha256();
    let conserved_final = w.verify_conservation();

    let report = ConflictVerificationReport {
        schema_version: "1.0",
        work_package: "WP-F-012",
        m6_014: M6014Report {
            m8_role_hierarchy_rejected,
            matrix_cells_checked: cells.len(),
            all_matrix_cells_exact: all_exact,
            zero_leaked_private_state: zero_leak,
            mid_action_revocation_denied_at_commit,
            mid_action_revocation_zero_state_mutation,
            mid_action_revocation_zero_leak,
            matrix_sample: cells,
        },
        m6_017: M6017Report {
            protected_core_attack_denied,
            protected_core_hp_unchanged,
            unauthorized_attacker_denied,
            out_of_range_attack_denied,
            legal_damage_applied,
            idempotent_damage_replay_zero_double_hit,
            cooldown_attack_denied,
            unauthorized_repair_denied,
            paid_repair_succeeded,
            idempotent_repair_zero_double_charge,
            repair_cost_consumed_once_wood: *w.sink_debits.get("resource.wood").unwrap_or(&0),
            repair_cost_consumed_once_scrap: *w.sink_debits.get("resource.scrap").unwrap_or(&0),
            feedback_events_count: w.feedback_journal.len(),
            feedback_journal: w.feedback_journal,
            snapshot_roundtrip_bit_exact,
            snapshot_tamper_rejected,
            conserved_final,
        },
        conflict_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
