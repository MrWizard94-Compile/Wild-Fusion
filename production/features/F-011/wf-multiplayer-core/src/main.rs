use serde::Serialize;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use wf_authority_core::identity::AuthSession;
use wf_multiplayer_core::{
    hash_save_dir, migrate_save_staged, recover_world_from_dir, run_m6_026_conservation_stress,
    write_verified_snapshot, ClientActionKind, M6026StressReport, M6ClientRequest,
    M6PersistedWorld, M6WalFrame, M6WalPayload, M6_AUTH_SECRET, M6_LEGACY_SCHEMA_VERSION,
    M6_WORLD_SCHEMA_VERSION,
};
use wf_persistence_core::GENESIS_PREV_HASH;

#[derive(Serialize)]
struct CoreVerificationReport {
    schema_version: &'static str,
    work_package: &'static str,
    all_nine_domains_populated: bool,
    disk_unsupported_schema_rejected: bool,
    disk_unsupported_content_version_rejected: bool,
    processed_detail_tamper_rejected: bool,
    staged_failed_migration_preserves_original_and_backup_bit_exact: bool,
    staged_approved_1_0_to_1_1_migration_succeeded_and_backup_intact: bool,
    original_v1_0_save_sha256_manifest: BTreeMap<String, String>,
    migrated_v1_1_save_sha256_manifest: BTreeMap<String, String>,
    wal_corrupt_terminated_frame_rejected: bool,
    wal_corrupt_hash_rejected: bool,
    wal_corrupt_chain_and_anchor_rejected: bool,
    wal_corrupt_revision_rejected: bool,
    m6_026_stress: M6026StressReport,
    core_digest_sha256: String,
}

fn main() {
    let base = env::temp_dir().join(format!("wf-f011-core-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let dir_v10 = base.join("save-v10");
    let dir_bak = base.join("save-bak");
    let dir_bad_schema = base.join("save-bad-schema");
    let dir_bad_cat = base.join("save-bad-cat");
    for d in [&dir_v10, &dir_bad_schema, &dir_bad_cat] {
        fs::create_dir_all(d).expect("mkdir");
    }

    let mut world = M6PersistedWorld::seeded_m6_world(6011);
    let s_alpha = AuthSession::issue(M6_AUTH_SECRET, "player_alpha", "s-alpha", 1, 100);
    let sessions = BTreeMap::from([("s-alpha".to_string(), s_alpha.clone())]);

    let place = M6ClientRequest {
        request_id: "core-place-1".into(),
        actor_player_id: "player_alpha".into(),
        session_id: "s-alpha".into(),
        session_token: s_alpha.token_mac.clone(),
        reconnect_epoch: 1,
        action: ClientActionKind::PlaceStructure {
            entity_id: "smelter.shared.01".into(),
            build_id: "build.smelter".into(),
            x_mm: 100_000,
            y_mm: 100_000,
            z_mm: 10_000,
            yaw_deg: 0,
        },
    };
    assert!(world.apply_action(&sessions, &place).accepted);
    let all_nine_domains_populated = world.populated_domain_count() == 9;

    // B-4 negative control: tampering processed receipt detail triggers SNAPSHOT_DIGEST_MISMATCH
    let mut bad_detail = world.export_verified_snapshot();
    bad_detail.world.processed.get_mut("core-place-1").unwrap().1.detail = "forged".into();
    let processed_detail_tamper_rejected = M6PersistedWorld::verify_and_load_snapshot(&bad_detail)
        .err()
        .map(|e| e.code == "SNAPSHOT_DIGEST_MISMATCH")
        .unwrap_or(false);

    // M6-020: Real disk-loaded copied saves for unsupported schema (9.9) and unsupported content catalog!
    let mut bad_s = world.clone();
    bad_s.world_meta.schema_version = "9.9".into();
    write_verified_snapshot(&dir_bad_schema.join("world.snap.json"), &bad_s).unwrap();
    let disk_unsupported_schema_rejected = recover_world_from_dir(&dir_bad_schema)
        .err()
        .map(|e| e.code == "UNSUPPORTED_SCHEMA_VERSION")
        .unwrap_or(false);

    let mut bad_c = world.clone();
    bad_c.world_meta.content_catalog_sha256 = "f".repeat(64);
    write_verified_snapshot(&dir_bad_cat.join("world.snap.json"), &bad_c).unwrap();
    let disk_unsupported_content_version_rejected = recover_world_from_dir(&dir_bad_cat)
        .err()
        .map(|e| e.code == "UNSUPPORTED_CONTENT_VERSION")
        .unwrap_or(false);

    // M6-020: Real staged migration from legacy 1.0 save -> injected failure preserves original & backup bit-exact,
    // THEN approved migration 1.0 -> 1.1 upgrades save cleanly while keeping original 1.0 backup bit-exact!
    let mut legacy = world.clone();
    legacy.world_meta.schema_version = M6_LEGACY_SCHEMA_VERSION.to_string();
    write_verified_snapshot(&dir_v10.join("world.snap.json"), &legacy).unwrap();
    let orig_manifest = hash_save_dir(&dir_v10).unwrap();

    let mig_err = migrate_save_staged(&dir_v10, &dir_bak, M6_WORLD_SCHEMA_VERSION, true)
        .err()
        .map(|e| e.code == "MIGRATION_INJECTED_FAILURE")
        .unwrap_or(false);
    let after_fail_manifest = hash_save_dir(&dir_v10).unwrap();
    let bak_manifest_after_fail = hash_save_dir(&dir_bak).unwrap();
    let staged_failed_migration_preserves_original_and_backup_bit_exact =
        mig_err && orig_manifest == after_fail_manifest && orig_manifest == bak_manifest_after_fail;

    let mig_ok = migrate_save_staged(&dir_v10, &dir_bak, M6_WORLD_SCHEMA_VERSION, false).unwrap();
    let migrated_manifest = hash_save_dir(&dir_v10).unwrap();
    let bak_manifest_after_ok = hash_save_dir(&dir_bak).unwrap();
    let (loaded_migrated, _) = recover_world_from_dir(&dir_v10).unwrap();
    let staged_approved_1_0_to_1_1_migration_succeeded_and_backup_intact = !mig_ok.idempotent_noop
        && mig_ok.from_schema == "1.0"
        && mig_ok.to_schema == "1.1"
        && loaded_migrated.world_meta.schema_version == "1.1"
        && loaded_migrated.world_sha256() == world.world_sha256()
        && bak_manifest_after_ok == orig_manifest
        && migrated_manifest != orig_manifest;

    // WAL integrity negative controls (anchored to snapshot world_sha256!)
    let anchor = world.world_sha256();
    let g_req = M6ClientRequest {
        request_id: "wal-neg-1".into(),
        actor_player_id: "player_alpha".into(),
        session_id: "s-alpha".into(),
        session_token: s_alpha.token_mac,
        reconnect_epoch: 1,
        action: ClientActionKind::GatherDeposit { deposit_id: "dep.iron.01".into(), qty: 2 },
    };
    let f1 = M6WalFrame::build(1, &anchor, M6WalPayload::ClientAction { request: g_req.clone() }, world.revision + 1);
    let wal_path = dir_v10.join("world.wal");
    fs::write(&wal_path, format!("{}\n{{\"corrupt_last\":1}}\n", serde_json::to_string(&f1).unwrap())).unwrap();
    let wal_corrupt_terminated_frame_rejected =
        recover_world_from_dir(&dir_v10).err().map(|e| e.code == "CORRUPT_WAL_FRAME").unwrap_or(false);

    let mut f_bad_hash = f1.clone();
    f_bad_hash.expected_post_revision = 999;
    fs::write(&wal_path, format!("{}\n", serde_json::to_string(&f_bad_hash).unwrap())).unwrap();
    let wal_corrupt_hash_rejected =
        recover_world_from_dir(&dir_v10).err().map(|e| e.code == "CORRUPT_WAL_HASH").unwrap_or(false);

    let f_wrong_anchor = M6WalFrame::build(1, GENESIS_PREV_HASH, M6WalPayload::ClientAction { request: g_req.clone() }, world.revision + 1);
    fs::write(&wal_path, format!("{}\n", serde_json::to_string(&f_wrong_anchor).unwrap())).unwrap();
    let wal_corrupt_chain_and_anchor_rejected =
        recover_world_from_dir(&dir_v10).err().map(|e| e.code == "CORRUPT_WAL_CHAIN").unwrap_or(false);

    let f_bad_rev = M6WalFrame::build(1, &anchor, M6WalPayload::ClientAction { request: g_req }, world.revision + 77);
    fs::write(&wal_path, format!("{}\n", serde_json::to_string(&f_bad_rev).unwrap())).unwrap();
    let wal_corrupt_revision_rejected =
        recover_world_from_dir(&dir_v10).err().map(|e| e.code == "CORRUPT_WAL_REVISION").unwrap_or(false);

    let m6_026_stress = run_m6_026_conservation_stress(0x6011_2026);
    let core_digest_sha256 = world.world_sha256();

    let _ = fs::remove_dir_all(&base);

    let report = CoreVerificationReport {
        schema_version: "1.0",
        work_package: "WP-F-011",
        all_nine_domains_populated,
        disk_unsupported_schema_rejected,
        disk_unsupported_content_version_rejected,
        processed_detail_tamper_rejected,
        staged_failed_migration_preserves_original_and_backup_bit_exact,
        staged_approved_1_0_to_1_1_migration_succeeded_and_backup_intact,
        original_v1_0_save_sha256_manifest: orig_manifest,
        migrated_v1_1_save_sha256_manifest: migrated_manifest,
        wal_corrupt_terminated_frame_rejected,
        wal_corrupt_hash_rejected,
        wal_corrupt_chain_and_anchor_rejected,
        wal_corrupt_revision_rejected,
        m6_026_stress,
        core_digest_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
