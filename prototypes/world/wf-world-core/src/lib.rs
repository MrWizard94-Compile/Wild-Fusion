pub mod placement;
pub mod region;
pub mod seed;
pub mod sweep;
pub mod terrain;

pub use placement::{check_placement, run_pot04_boundary_scenario, PlacementCheckResult, Pot04BoundaryReport};
pub use region::{
    BoundaryEndpoint, PersistedRegionRecord, PlacedStructure, RegionCoord, RegionDeltas,
    RegionError, RegionLifecycleManager, RegionState, ResidentRegion,
};
pub use seed::{
    build_seed_manifest, evaluate_single_seed, generate_region_baseline, global_height_mm,
    is_wet_ground, max_slope_permille, sha256_hex, DepositNode, PoiInstance, RegionBaseline,
    SeedEvaluation, WorldSeedManifest, BIOME_TEMPERATE_FOREST, FP_EXTENT_M, FP_REGION_EDGE_M,
    GENERATOR_VERSION, MAX_BUILD_SLOPE_PERMILLE, MAX_REGEN_ATTEMPTS,
};
pub use sweep::{run_lifecycle_and_sweep, LifecycleProbeSummary, RegionLifecycleAndSweepReport, SweepConfig};
pub use terrain::{compare_terrain_families, validate_local_edit, TerrainComparisonReport, TerrainFamily, TerrainModeMetrics, MAX_LOCAL_EDIT_MM};

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_items() -> Vec<String> {
        vec![
            "resource.wood".into(),
            "resource.stone".into(),
            "resource.iron_ore".into(),
            "resource.copper_ore".into(),
            "resource.coal".into(),
            "resource.scrap".into(),
        ]
    }

    #[test]
    fn seam_heights_are_load_order_independent() {
        let items = demo_items();
        let a0 = generate_region_baseline(42, GENERATOR_VERSION, 0, 0, 256, &items);
        let a1 = generate_region_baseline(42, GENERATOR_VERSION, 1, 0, 256, &items);
        let b1 = generate_region_baseline(42, GENERATOR_VERSION, 1, 0, 256, &items);
        let b0 = generate_region_baseline(42, GENERATOR_VERSION, 0, 0, 256, &items);
        assert_eq!(a0.east_seam_sha256, a1.west_seam_sha256);
        assert_eq!(a0.baseline_sha256, b0.baseline_sha256);
        assert_eq!(a1.baseline_sha256, b1.baseline_sha256);
    }

    #[test]
    fn lifecycle_prevents_dual_load_and_silent_reroll() {
        let items = demo_items();
        let mut mgr = RegionLifecycleManager::new(7, GENERATOR_VERSION, "cat", 256, items.clone());
        let c = RegionCoord { rx: 0, ry: 0 };
        let ep = mgr.load_region(c, "n1").unwrap();
        assert_eq!(mgr.load_region(c, "n2").unwrap_err().code, "DUPLICATE_LOAD_REJECTED");
        assert_eq!(mgr.transition_state(c, ep + 5, RegionState::Warm).unwrap_err().code, "STALE_OWNER_EPOCH");
        mgr.save_and_unload(c, ep).unwrap();

        let mut mgr2 = RegionLifecycleManager::new(7, "wf-worldgen/9.9", "cat", 256, items);
        mgr2.persisted_store = mgr.persisted_store;
        assert_eq!(mgr2.load_region(c, "n1").unwrap_err().code, "GENERATOR_VERSION_MISMATCH_NO_SILENT_REROLL");
    }

    #[test]
    fn terrain_and_pot04_pass_invariants() {
        let items = demo_items();
        let t = compare_terrain_families(1);
        assert_eq!(t.modes.len(), 3);
        let local = t.modes.iter().find(|m| m.family_id == TerrainFamily::LocalEdit).unwrap();
        assert_eq!(local.collision_holes, 0);
        assert_eq!(local.seam_vertex_mismatches, 0);
        assert!(local.edits_persisted_after_reload);
        assert!(validate_local_edit(-5000).is_err());

        let pot04 = run_pot04_boundary_scenario(&items, "ddd4abbb");
        assert_eq!(pot04.verdict, "PASS");
        assert!(pot04.load_order_digest_match);
        assert_eq!(pot04.duplicated_or_lost_items, 0);
    }
}
