use serde::Serialize;
use wf_architecture_contracts::CanonicalHasher;
use wf_starter_world::{
    evaluate_preregistered_100_seeds, PreregisteredBatchSummary, RegionDeltaStore,
    WorldScopeDenial, M6_ALLOWED_WORLD_ENTITIES, M6_PROHIBITED_FEATURES,
};

#[derive(Serialize)]
struct F010ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    batch_summary: PreregisteredBatchSummary,
    allowed_m6_world_entities_accepted: usize,
    prohibited_m7_plus_features_rejected: usize,
    delta_state_unchanged_after_scope_denials: bool,
    delta_reload_preserves_depletion_structures_permissions: bool,
    region_delta_sha256: String,
    combined_world_digest_sha256: String,
}

fn main() {
    let (batch_summary, evals) = evaluate_preregistered_100_seeds(6000);
    let first_passed_seed = evals
        .iter()
        .find(|e| e.status == "passed")
        .map(|e| e.seed)
        .expect("at least one passed seed");

    let mut store = RegionDeltaStore::new(first_passed_seed);
    store.record_deposit_delta("dep:iron_ore:primary", 0);
    store.record_deposit_delta("dep:wood:primary", 14);
    store.record_structure("build.foundation:01", "player_alpha");
    store.record_structure("machine.smelter:01", "player_alpha");
    store.record_permission("player_alpha", "Owner");
    store.record_permission("player_beta", "GroupMember");

    let mut allowed_accepted = 0usize;
    for &ok in M6_ALLOWED_WORLD_ENTITIES {
        if store.submit_world_entity_command(ok).is_ok() {
            allowed_accepted += 1;
        }
    }

    let pre_denials_sha = store.state_sha256();
    let mut prohibited_rejected = 0usize;
    for &bad in M6_PROHIBITED_FEATURES {
        if matches!(
            store.submit_world_entity_command(bad),
            Err(WorldScopeDenial::ExcludedM7PlusEntity(_))
        ) {
            prohibited_rejected += 1;
        }
    }
    let delta_state_unchanged_after_scope_denials = store.state_sha256() == pre_denials_sha;

    // Reload roundtrip preserves depletion, structures, permissions bit-exact
    let encoded = serde_json::to_string(&store).unwrap();
    let reloaded: RegionDeltaStore = serde_json::from_str(&encoded).unwrap();
    let delta_reload_preserves_depletion_structures_permissions =
        reloaded.state_sha256() == pre_denials_sha
            && reloaded.deposit_remaining["dep:iron_ore:primary"] == 0
            && reloaded.placed_structures.len() == 2
            && reloaded.region_permissions.len() == 2;

    let mut ch = CanonicalHasher::new("wf-f010-combined/1.0");
    ch.write_str(&batch_summary.batch_digest_sha256);
    ch.write_str(&pre_denials_sha);
    let combined_world_digest_sha256 = ch.finalize_hex();

    let report = F010ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-010",
        batch_summary,
        allowed_m6_world_entities_accepted: allowed_accepted,
        prohibited_m7_plus_features_rejected: prohibited_rejected,
        delta_state_unchanged_after_scope_denials,
        delta_reload_preserves_depletion_structures_permissions,
        region_delta_sha256: pre_denials_sha,
        combined_world_digest_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
