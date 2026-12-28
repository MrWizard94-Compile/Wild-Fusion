use serde::Serialize;
use std::env;
use std::fs;
use wf_architecture_contracts::CanonicalHasher;
use wf_onboarding_core::{
    m6_contextual_prompts, validate_honest_feedback_disclosure, AccessibilitySettings, FrictionNote,
    OnboardingSession, PlaythroughStepTrace, SETTINGS_SCHEMA_V1_1,
};

#[derive(Serialize)]
struct OnboardingReport {
    schema_version: &'static str,
    work_package: &'static str,
    total_contextual_prompts: usize,
    all_prompts_keyboard_only: bool,
    all_prompts_discoverable_no_docs: bool,
    skip_tutorial_verified: bool,
    replay_tutorial_verified: bool,
    keybind_conflict_rejected: bool,
    settings_persist_across_restart_and_1_0_to_1_1_update: bool,
    settings_tamper_rejected: bool,
    invalid_settings_invariants_rejected: bool,
    non_empty_inventory_start_rejected: bool,
    remapped_interact_key_used_in_playthrough: bool,
    zero_instruction_stages_completed: usize,
    seeded_fault_recovered: bool,
    next_objective_id: String,
    next_objective_text: String,
    fabricated_human_feedback_rejected: bool,
    missing_disclosure_rejected: bool,
    contradictory_disclosure_rejected: bool,
    human_participants_tested: u32,
    human_satisfaction_inferred: bool,
    actual_human_accessibility_feedback_available: bool,
    reviewer_limitations: &'static str,
    friction_notes: Vec<FrictionNote>,
    trace: Vec<PlaythroughStepTrace>,
    onboarding_sha256: String,
}

fn main() {
    let dir = env::temp_dir().join(format!("wf-f013-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    let cfg_path = dir.join("accessibility-settings.json");

    let prompts = m6_contextual_prompts();
    let total_contextual_prompts = prompts.len();
    let all_prompts_keyboard_only = prompts.iter().all(|p| p.keyboard_only_accessible);
    let all_prompts_discoverable_no_docs = prompts.iter().all(|p| p.discoverable_without_external_docs);

    let mut s = AccessibilitySettings::default_v1_0();
    let keybind_conflict_rejected = s
        .remap_key("interact", "KeyW")
        .err()
        .map(|e| e.code == "KEYBIND_CONFLICT")
        .unwrap_or(false);
    s.remap_key("interact", "KeyG").unwrap();
    s.set_ui_scale(150).unwrap();
    s.set_accessibility_toggles(true, true);
    s.save_to_file(&cfg_path).unwrap();

    // Verify tamper fails closed
    let mut raw: serde_json::Value = serde_json::from_slice(&fs::read(&cfg_path).unwrap()).unwrap();
    raw["ui_scale_pct"] = serde_json::json!(100);
    let bad_path = dir.join("tampered-settings.json");
    fs::write(&bad_path, serde_json::to_vec_pretty(&raw).unwrap()).unwrap();
    let settings_tamper_rejected = AccessibilitySettings::load_and_migrate(&bad_path)
        .err()
        .map(|e| e.code == "SETTINGS_DIGEST_MISMATCH")
        .unwrap_or(false);

    // Verify valid-digest invariant violations fail closed on load
    let mut bad_inv = AccessibilitySettings::default_v1_0();
    bad_inv.ui_scale_pct = 175;
    bad_inv.settings_sha256 = bad_inv.compute_sha256();
    let bad_inv_path = dir.join("bad-scale-settings.json");
    fs::write(&bad_inv_path, serde_json::to_vec_pretty(&bad_inv).unwrap()).unwrap();
    let invalid_settings_invariants_rejected = AccessibilitySettings::load_and_migrate(&bad_inv_path)
        .err()
        .map(|e| e.code == "UNSUPPORTED_UI_SCALE")
        .unwrap_or(false);

    // Reload & migrate 1.0 -> 1.1 across restart preserving every setting bit-exact!
    let (migrated_s, did_migrate) = AccessibilitySettings::load_and_migrate(&cfg_path).unwrap();
    migrated_s.save_to_file(&cfg_path).unwrap();
    let (reloaded_s, did_migrate_2) = AccessibilitySettings::load_and_migrate(&cfg_path).unwrap();
    let settings_persist_across_restart_and_1_0_to_1_1_update = did_migrate
        && !did_migrate_2
        && reloaded_s.schema_version == SETTINGS_SCHEMA_V1_1
        && reloaded_s.ui_scale_pct == 150
        && reloaded_s.captions_enabled
        && reloaded_s.reduced_motion
        && reloaded_s.key_bindings.get("interact").map(String::as_str) == Some("KeyG");

    // Skip & replay tutorial controls
    let mut sess = OnboardingSession::new_fresh_zero_instruction("agent_fresh_m6_027");
    sess.skip_tutorial();
    let skip_tutorial_verified = sess.current_prompt().is_none();
    sess.replay_tutorial();
    let replay_tutorial_verified = sess.current_prompt().map(|p| p.stage_index) == Some(0);

    // Non-empty inventory fails closed without panicking
    let mut dirty = OnboardingSession::new_fresh_zero_instruction("agent_dirty_check");
    dirty.inventory.insert("resource.wood".into(), 1);
    let non_empty_inventory_start_rejected = dirty
        .run_zero_instruction_playthrough(&reloaded_s)
        .err()
        .map(|e| e.code == "NON_EMPTY_START_INVENTORY")
        .unwrap_or(false);

    // Zero-instruction playthrough using remapped settings
    sess.run_zero_instruction_playthrough(&reloaded_s).unwrap();
    let remapped_interact_key_used_in_playthrough = sess
        .trace
        .iter()
        .find(|t| t.stage_id == "gather_raw")
        .map(|t| t.keyboard_binding_used == "KeyG")
        .unwrap_or(false);

    // Honesty guards (D-32.H03 & M6-027)
    let fabricated_human_feedback_rejected = validate_honest_feedback_disclosure(0, true, false)
        .err()
        .map(|e| e.code == "FABRICATED_HUMAN_FEEDBACK_REJECTED")
        .unwrap_or(false);
    let missing_disclosure_rejected = validate_honest_feedback_disclosure(0, false, false)
        .err()
        .map(|e| e.code == "MISSING_UNAVAILABILITY_DISCLOSURE")
        .unwrap_or(false);
    let contradictory_disclosure_rejected = validate_honest_feedback_disclosure(2, false, true)
        .err()
        .map(|e| e.code == "CONTRADICTORY_FEEDBACK_DISCLOSURE")
        .unwrap_or(false);
    validate_honest_feedback_disclosure(0, false, true).unwrap();

    let mut h = CanonicalHasher::new("wf-f013-combined/1.0");
    h.write_str(&sess.canonical_sha256());
    h.write_str(&reloaded_s.settings_sha256);
    let onboarding_sha256 = h.finalize_hex();

    let _ = fs::remove_dir_all(&dir);

    let report = OnboardingReport {
        schema_version: "1.0",
        work_package: "WP-F-013",
        total_contextual_prompts,
        all_prompts_keyboard_only,
        all_prompts_discoverable_no_docs,
        skip_tutorial_verified,
        replay_tutorial_verified,
        keybind_conflict_rejected,
        settings_persist_across_restart_and_1_0_to_1_1_update,
        settings_tamper_rejected,
        invalid_settings_invariants_rejected,
        non_empty_inventory_start_rejected,
        remapped_interact_key_used_in_playthrough,
        zero_instruction_stages_completed: sess.trace.len(),
        seeded_fault_recovered: sess.seeded_fault_encountered && sess.seeded_fault_recovered,
        next_objective_id: sess.next_objective_id.unwrap_or_default(),
        next_objective_text: sess.next_objective_text.unwrap_or_default(),
        fabricated_human_feedback_rejected,
        missing_disclosure_rejected,
        contradictory_disclosure_rejected,
        human_participants_tested: 0,
        human_satisfaction_inferred: false,
        actual_human_accessibility_feedback_available: false,
        reviewer_limitations: "Automated zero-instruction deterministic agent run only; zero human participants were tested. Human satisfaction, subjective fun, and lived-experience accessibility participant feedback are explicitly marked unavailable and NOT inferred.",
        friction_notes: sess.friction_notes,
        trace: sess.trace,
        onboarding_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
