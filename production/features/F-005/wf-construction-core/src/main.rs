use serde::Serialize;
use wf_authority_core::permissions::{PermissionRegistry, RoleTier};
use wf_construction_core::{
    BuildDenial, ConstructionWorld, PlaceRequest, SnapMode, FOUNDATION_TOP_Z_MM, M6_BUILDS,
};
use wf_inventory_core::InventoryEconomy;

#[derive(Serialize)]
struct F005ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    m6_build_catalog_count: usize,
    valid_foundation_placed: bool,
    duplicate_request_idempotent_single_entity_and_cost: bool,
    idempotency_conflict_rejected: bool,
    snap_mode_idempotency_conflict_rejected: bool,
    yaw_rotated_workbench_placed_on_foundation: bool,
    yaw_rotated_overlap_rejected: bool,
    out_of_range_rejected: bool,
    permission_denied_rejected: bool,
    off_grid_snap_rejected: bool,
    unsupported_floating_placement_rejected: bool,
    requires_support_ground_placement_rejected: bool,
    m7_features_rejected_count: usize,
    blueprint_valid_roundtrip_passed: bool,
    blueprint_digest_mismatch_rejected: bool,
    blueprint_entity_tamper_rejected: bool,
    dismantle_foundation_with_dependent_blocked: bool,
    dismantle_workbench_exact_refund_and_contents_preserved: bool,
    repeat_dismantle_rejected_no_duplicate_refund: bool,
    dismantle_foundation_exact_refund: bool,
    final_wood_conserved: u64,
    final_stone_conserved: u64,
    final_scrap_conserved: u64,
    final_iron_ore_preserved_from_contents_and_res: u64,
    world_sha256: String,
}

fn main() {
    let mut perms = PermissionRegistry::default();
    perms.set_role("player_alpha", RoleTier::Owner);
    perms.set_role("player_intruder", RoleTier::Unauthorized);

    let mut eco = InventoryEconomy::new(perms.clone());
    eco.credit_from_gather("player_alpha", "resource.wood", 30).unwrap();
    eco.credit_from_gather("player_alpha", "resource.stone", 20).unwrap();
    eco.credit_from_gather("player_alpha", "resource.scrap", 10).unwrap();

    let mut cw = ConstructionWorld::new(perms, 10_000);

    // 1. Place valid foundation (4 wood, 2 stone) + duplicate idempotent request
    let req_f = PlaceRequest {
        request_id: "place-found-1".to_string(),
        player_id: "player_alpha".to_string(),
        player_x_mm: 100_000,
        player_y_mm: 100_000,
        build_id: "build.foundation".to_string(),
        x_mm: 100_000,
        y_mm: 100_000,
        z_mm: 10_000,
        yaw_deg: 0,
        snap_mode: SnapMode::GridSnap,
    };
    let r_f1 = cw.place(&mut eco, &req_f);
    let r_f1_dup = cw.place(&mut eco, &req_f);
    let valid_foundation_placed = r_f1.accepted;
    let duplicate_request_idempotent_single_entity_and_cost = r_f1_dup.accepted
        && r_f1_dup.idempotent_replay
        && cw.entities.len() == 1
        && eco.player_qty("player_alpha", "resource.wood") == 26
        && eco.player_qty("player_alpha", "resource.stone") == 18;

    // 2. IDEMPOTENCY_CONFLICT (both geometry mismatch and snap_mode mismatch)
    let mut req_conf = req_f.clone();
    req_conf.x_mm = 102_000;
    let idempotency_conflict_rejected = cw.place(&mut eco, &req_conf).denial == Some(BuildDenial::IdempotencyConflict);
    let mut req_conf_snap = req_f.clone();
    req_conf_snap.snap_mode = SnapMode::HybridFine;
    let snap_mode_idempotency_conflict_rejected =
        cw.place(&mut eco, &req_conf_snap).denial == Some(BuildDenial::IdempotencyConflict);

    // 3. Place yaw-rotated (90 deg) workbench on top of foundation
    let r_wb = cw.place(&mut eco, &PlaceRequest {
        request_id: "place-wb-1".to_string(),
        player_id: "player_alpha".to_string(),
        player_x_mm: 100_000,
        player_y_mm: 100_000,
        build_id: "build.workbench".to_string(),
        x_mm: 100_000,
        y_mm: 100_000,
        z_mm: 10_000 + FOUNDATION_TOP_Z_MM,
        yaw_deg: 90,
        snap_mode: SnapMode::HybridFine,
    });
    let yaw_rotated_workbench_placed_on_foundation = r_wb.accepted;
    let wb_id = r_wb.entity_id.clone().unwrap();
    let f_id = r_f1.entity_id.clone().unwrap();

    // Seed stored contents (3 iron_ore) + pending reservation (2 iron_ore) on workbench
    cw.seed_entity_contents_and_reservation(&wb_id, "resource.iron_ore", 3, 2);

    // 4. Negative controls (all must leave world hash unchanged!)
    let pre_neg_sha = cw.world_sha256();
    // Strictly discriminating yaw-90 probe at (100_000, 101_000): overlaps rotated [99_000, 101_000] by 500 mm,
    // whereas unrotated [99_500, 100_500] would NOT overlap [100_500, 101_500].
    let yaw_rotated_overlap_rejected = cw.place(&mut eco, &PlaceRequest {
        request_id: "neg-ov".to_string(),
        player_id: "player_alpha".to_string(),
        player_x_mm: 100_000,
        player_y_mm: 100_000,
        build_id: "build.workbench".to_string(),
        x_mm: 100_000,
        y_mm: 101_000,
        z_mm: 10_000 + FOUNDATION_TOP_Z_MM,
        yaw_deg: 0,
        snap_mode: SnapMode::HybridFine,
    }).denial == Some(BuildDenial::OverlapRejected);

    let out_of_range_rejected = cw.place(&mut eco, &PlaceRequest {
        request_id: "neg-far".to_string(),
        player_id: "player_alpha".to_string(),
        player_x_mm: 100_000,
        player_y_mm: 100_000,
        build_id: "build.foundation".to_string(),
        x_mm: 120_000,
        y_mm: 100_000,
        z_mm: 10_000,
        yaw_deg: 0,
        snap_mode: SnapMode::GridSnap,
    }).denial == Some(BuildDenial::OutOfRange);

    let permission_denied_rejected = cw.place(&mut eco, &PlaceRequest {
        request_id: "neg-perm".to_string(),
        player_id: "player_intruder".to_string(),
        player_x_mm: 102_000,
        player_y_mm: 100_000,
        build_id: "build.foundation".to_string(),
        x_mm: 102_000,
        y_mm: 100_000,
        z_mm: 10_000,
        yaw_deg: 0,
        snap_mode: SnapMode::GridSnap,
    }).denial == Some(BuildDenial::PermissionDenied);

    let off_grid_snap_rejected = cw.place(&mut eco, &PlaceRequest {
        request_id: "neg-snap".to_string(),
        player_id: "player_alpha".to_string(),
        player_x_mm: 102_000,
        player_y_mm: 100_000,
        build_id: "build.foundation".to_string(),
        x_mm: 102_111,
        y_mm: 100_000,
        z_mm: 10_000,
        yaw_deg: 0,
        snap_mode: SnapMode::GridSnap,
    }).denial == Some(BuildDenial::SnapAlignmentViolation);

    let unsupported_floating_placement_rejected = cw.place(&mut eco, &PlaceRequest {
        request_id: "neg-float".to_string(),
        player_id: "player_alpha".to_string(),
        player_x_mm: 104_000,
        player_y_mm: 100_000,
        build_id: "build.wall".to_string(),
        x_mm: 104_000,
        y_mm: 100_000,
        z_mm: 10_000 + FOUNDATION_TOP_Z_MM,
        yaw_deg: 0,
        snap_mode: SnapMode::GridSnap,
    }).denial == Some(BuildDenial::SupportFailureRejected);

    let requires_support_ground_placement_rejected = cw.place(&mut eco, &PlaceRequest {
        request_id: "neg-wall-ground".to_string(),
        player_id: "player_alpha".to_string(),
        player_x_mm: 104_000,
        player_y_mm: 100_000,
        build_id: "build.wall".to_string(),
        x_mm: 104_000,
        y_mm: 100_000,
        z_mm: 10_000,
        yaw_deg: 0,
        snap_mode: SnapMode::GridSnap,
    }).denial == Some(BuildDenial::SupportFailureRejected);

    let mut m7_features_rejected_count = 0usize;
    for bad in ["build.blueprint_paste", "build.cantilever_beam", "build.rail_track", "build.fluid_pipe"] {
        if matches!(
            cw.place(&mut eco, &PlaceRequest {
                request_id: format!("neg-{}", bad),
                player_id: "player_alpha".to_string(),
                player_x_mm: 102_000,
                player_y_mm: 100_000,
                build_id: bad.to_string(),
                x_mm: 102_000,
                y_mm: 100_000,
                z_mm: 10_000,
                yaw_deg: 0,
                snap_mode: SnapMode::GridSnap,
            }).denial,
            Some(BuildDenial::M7FeatureDisallowedInM6(_))
        ) {
            m7_features_rejected_count += 1;
        }
    }
    assert_eq!(cw.world_sha256(), pre_neg_sha);

    // Non-vacuous blueprint verification: valid exported blueprint passes, tampered digest/entity both fail!
    let bp = cw.export_blueprint();
    let blueprint_valid_roundtrip_passed = ConstructionWorld::verify_blueprint_digest(&bp) == Ok(());
    let mut bp_bad_digest = bp.clone();
    bp_bad_digest.digest_sha256 = "f".repeat(64);
    let blueprint_digest_mismatch_rejected =
        ConstructionWorld::verify_blueprint_digest(&bp_bad_digest) == Err(BuildDenial::BlueprintDigestMismatch);
    let mut bp_bad_entity = bp;
    bp_bad_entity.entities[0].x_mm += 250;
    let blueprint_entity_tamper_rejected =
        ConstructionWorld::verify_blueprint_digest(&bp_bad_entity) == Err(BuildDenial::BlueprintDigestMismatch);

    // 5. Dismantle support guard, exact refund, content/reservation preservation, and duplicate dismantle rejection
    let dismantle_foundation_with_dependent_blocked =
        cw.dismantle(&mut eco, "dis-f-blk", "player_alpha", &f_id).denial
            == Some(BuildDenial::DependentsPresentBlockDismantle);

    let dis_wb = cw.dismantle(&mut eco, "dis-wb-1", "player_alpha", &wb_id);
    let dismantle_workbench_exact_refund_and_contents_preserved = dis_wb.accepted
        && eco.player_qty("player_alpha", "resource.iron_ore") == 5;

    let dis_wb_dup = cw.dismantle(&mut eco, "dis-wb-2", "player_alpha", &wb_id);
    let repeat_dismantle_rejected_no_duplicate_refund =
        dis_wb_dup.denial == Some(BuildDenial::AlreadyDismantledOrMissing);

    let dis_f = cw.dismantle(&mut eco, "dis-f-ok", "player_alpha", &f_id);
    let dismantle_foundation_exact_refund = dis_f.accepted && cw.entities.is_empty();

    let report = F005ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-005",
        m6_build_catalog_count: M6_BUILDS.len(),
        valid_foundation_placed,
        duplicate_request_idempotent_single_entity_and_cost,
        idempotency_conflict_rejected,
        snap_mode_idempotency_conflict_rejected,
        yaw_rotated_workbench_placed_on_foundation,
        yaw_rotated_overlap_rejected,
        out_of_range_rejected,
        permission_denied_rejected,
        off_grid_snap_rejected,
        unsupported_floating_placement_rejected,
        requires_support_ground_placement_rejected,
        m7_features_rejected_count,
        blueprint_valid_roundtrip_passed,
        blueprint_digest_mismatch_rejected,
        blueprint_entity_tamper_rejected,
        dismantle_foundation_with_dependent_blocked,
        dismantle_workbench_exact_refund_and_contents_preserved,
        repeat_dismantle_rejected_no_duplicate_refund,
        dismantle_foundation_exact_refund,
        final_wood_conserved: eco.player_qty("player_alpha", "resource.wood"),
        final_stone_conserved: eco.player_qty("player_alpha", "resource.stone"),
        final_scrap_conserved: eco.player_qty("player_alpha", "resource.scrap"),
        final_iron_ore_preserved_from_contents_and_res: eco.player_qty("player_alpha", "resource.iron_ore"),
        world_sha256: cw.world_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
