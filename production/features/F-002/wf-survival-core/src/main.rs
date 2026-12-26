use serde::Serialize;
use wf_character_core::PosMm;
use wf_survival_core::{
    SurvivalDenial, SurvivalEngine, REPAIR_SCRAP_COST, TOOL_CONDITION_MAX,
};

#[derive(Serialize)]
struct F002ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    committed_tool_uses: u64,
    tool_condition_after_100: u32,
    invalid_retry_zero_debit: bool,
    duplicate_gather_idempotent: bool,
    zero_condition_tool_blocked: bool,
    hand_gather_fallback_succeeded: bool,
    repair_insufficient_scrap_denied: bool,
    repair_exact_scrap_consumed: u64,
    tool_condition_after_repair: u32,
    duplicate_repair_blocked: bool,
    unapproved_hunger_hydration_denied: bool,
    permanent_skill_tree_denied: bool,
    permanent_wipe_denied: bool,
    death_during_transfer_conserved_before: u64,
    death_during_transfer_conserved_after: u64,
    duplicate_recovery_spawn_single_container: bool,
    disconnected_claim_denied: bool,
    unauthorized_claim_denied: bool,
    recovery_claim_once_succeeded: bool,
    second_recovery_claim_denied: bool,
    final_iron_ore_owned_by_player: u64,
    starter_tool_retained_after_death: bool,
    state_sha256: String,
}

fn main() {
    let mut eng = SurvivalEngine::new();
    let pad = PosMm { x_mm: 120_000, y_mm: 120_000, z_mm: 10_000 };
    eng.register_player("player_alpha", pad);
    eng.register_player("player_beta", pad);

    // M6-029: 100 committed tool uses + invalid retries + hand gather fallback + scrap repair
    for i in 1..=100u64 {
        let r = eng.commit_gather_action(&format!("use-{}", i), "player_alpha", true, true, "resource.iron_ore");
        assert!(r.accepted);
    }
    let tool_condition_after_100 = eng.players["player_alpha"].gather_tool.condition;

    let bad = eng.commit_gather_action("use-invalid", "player_alpha", true, false, "resource.iron_ore");
    let invalid_retry_zero_debit = !bad.accepted && eng.players["player_alpha"].gather_tool.committed_uses == 100;

    let dup = eng.commit_gather_action("use-1", "player_alpha", true, true, "resource.iron_ore");
    let duplicate_gather_idempotent = dup.accepted && dup.idempotent_replay;

    let zero_blk = eng.commit_gather_action("use-101-tool", "player_alpha", true, true, "resource.scrap");
    let zero_condition_tool_blocked = zero_blk.denial == Some(SurvivalDenial::ToolDepletedUseHandFallback);

    // Repair denied when 0 scrap
    let no_scrap = eng.repair_gather_tool("rep-fail", "player_alpha");
    let repair_insufficient_scrap_denied = matches!(
        no_scrap.denial,
        Some(SurvivalDenial::InsufficientScrapForRepair { .. })
    );

    // Hand gather fallback collects 2 scrap without tool
    let h1 = eng.commit_gather_action("hand-scrap-1", "player_alpha", false, true, "resource.scrap");
    let h2 = eng.commit_gather_action("hand-scrap-2", "player_alpha", false, true, "resource.scrap");
    let hand_gather_fallback_succeeded = h1.accepted && h2.accepted;

    let scrap_before = eng.players["player_alpha"].inventory.get("resource.scrap").copied().unwrap_or(0);
    let rep_ok = eng.repair_gather_tool("rep-ok", "player_alpha");
    assert!(rep_ok.accepted);
    let scrap_after = eng.players["player_alpha"].inventory.get("resource.scrap").copied().unwrap_or(0);
    let repair_exact_scrap_consumed = scrap_before - scrap_after;
    let tool_condition_after_repair = eng.players["player_alpha"].gather_tool.condition;
    assert_eq!(repair_exact_scrap_consumed, REPAIR_SCRAP_COST);
    assert_eq!(tool_condition_after_repair, TOOL_CONDITION_MAX);

    let rep_dup = eng.repair_gather_tool("rep-dup", "player_alpha");
    let duplicate_repair_blocked = rep_dup.denial == Some(SurvivalDenial::ToolAlreadyFullCondition);

    // D-14 scope guards
    let unapproved_hunger_hydration_denied =
        eng.reject_unapproved_mechanic("g-hh", "hunger_hydration_drain").denial
            == Some(SurvivalDenial::UnapprovedHungerHydrationRejected);
    let permanent_skill_tree_denied =
        eng.reject_unapproved_mechanic("g-sk", "permanent_skill_tree").denial
            == Some(SurvivalDenial::PermanentSkillTreeDisallowedInM6);
    let permanent_wipe_denied =
        eng.reject_unapproved_mechanic("g-wp", "wipe").denial
            == Some(SurvivalDenial::PermanentCharacterWipeForbidden);

    // M6-018: Death during transfer + disconnect + retry recovery spawn + attempt double claim
    let death_during_transfer_conserved_before = eng.total_conserved_item("resource.iron_ore");
    assert!(eng.begin_transfer_escrow("player_alpha", "resource.iron_ore", 40));
    eng.set_connected("player_alpha", false);

    assert!(eng.process_death_and_respawn("death-1", "evt-death-alpha-01", "player_alpha").accepted);
    assert!(eng.process_death_and_respawn("death-1-retry", "evt-death-alpha-01", "player_alpha").accepted);
    let duplicate_recovery_spawn_single_container = eng.recovery_containers.len() == 1;
    let starter_tool_retained_after_death = eng.players["player_alpha"].gather_tool.condition == TOOL_CONDITION_MAX;

    let disconnected_claim_denied =
        eng.claim_recovery_container("cl-disc", "player_alpha", "recovery:player_alpha:1").denial
            == Some(SurvivalDenial::PlayerDisconnectedCannotClaim);
    let unauthorized_claim_denied =
        eng.claim_recovery_container("cl-beta", "player_beta", "recovery:player_alpha:1").denial
            == Some(SurvivalDenial::UnauthorizedRecoveryActor);

    eng.set_connected("player_alpha", true);
    let recovery_claim_once_succeeded =
        eng.claim_recovery_container("cl-alpha-1", "player_alpha", "recovery:player_alpha:1").accepted;
    let second_recovery_claim_denied =
        eng.claim_recovery_container("cl-alpha-2", "player_alpha", "recovery:player_alpha:1").denial
            == Some(SurvivalDenial::RecoveryAlreadyClaimed);
    let death_during_transfer_conserved_after = eng.total_conserved_item("resource.iron_ore");
    let final_iron_ore_owned_by_player = eng.players["player_alpha"].inventory.get("resource.iron_ore").copied().unwrap_or(0);

    let report = F002ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-002",
        committed_tool_uses: eng.players["player_alpha"].gather_tool.committed_uses,
        tool_condition_after_100,
        invalid_retry_zero_debit,
        duplicate_gather_idempotent,
        zero_condition_tool_blocked,
        hand_gather_fallback_succeeded,
        repair_insufficient_scrap_denied,
        repair_exact_scrap_consumed,
        tool_condition_after_repair,
        duplicate_repair_blocked,
        unapproved_hunger_hydration_denied,
        permanent_skill_tree_denied,
        permanent_wipe_denied,
        death_during_transfer_conserved_before,
        death_during_transfer_conserved_after,
        duplicate_recovery_spawn_single_container,
        disconnected_claim_denied,
        unauthorized_claim_denied,
        recovery_claim_once_succeeded,
        second_recovery_claim_denied,
        final_iron_ore_owned_by_player,
        starter_tool_retained_after_death,
        state_sha256: eng.state_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
