use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wf_architecture_contracts::CanonicalHasher;
use wf_gathering_core::M6_DEPOSIT_CATALOG;
use wf_world_core::seed::{REMOTE_MAX_M, REMOTE_MIN_M, STARTER_WALK_RADIUS_M};
use wf_world_core::{
    evaluate_single_seed, SeedEvaluation, BIOME_TEMPERATE_FOREST, FP_EXTENT_M, FP_REGION_EDGE_M,
    GENERATOR_VERSION,
};

pub const M6_ALLOWED_WORLD_ENTITIES: &[&str] = &[
    "biome.temperate_forest",
    "deposit.wood",
    "deposit.stone",
    "deposit.iron_ore",
    "deposit.copper_ore",
    "deposit.coal",
    "deposit.scrap",
    "poi.salvage_wreck",
    "poi.survey_landmark",
];

pub const M6_PROHIBITED_FEATURES: &[&str] = &[
    "biome.rocky_uplands",
    "biome.coal_basin",
    "fauna.frontier_stalker",
    "fluid.pipe_network",
    "rail.locomotive",
    "research.full_tech_tree",
    "mod.executable_script",
    "conflict.unrestricted_core_destroy",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldScopeDenial {
    ExcludedM7PlusEntity(String),
    UnknownRegion,
    DeltaOutOfBounds,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionDeltaStore {
    pub world_seed: u64,
    pub generator_version: String,
    pub biome_id: String,
    pub deposit_remaining: BTreeMap<String, u64>,
    pub placed_structures: BTreeMap<String, String>,
    pub region_permissions: BTreeMap<String, String>,
    pub denied_scope_attempts: u64,
}

impl RegionDeltaStore {
    pub fn new(world_seed: u64) -> Self {
        Self {
            world_seed,
            generator_version: GENERATOR_VERSION.to_string(),
            biome_id: BIOME_TEMPERATE_FOREST.to_string(),
            deposit_remaining: BTreeMap::new(),
            placed_structures: BTreeMap::new(),
            region_permissions: BTreeMap::new(),
            denied_scope_attempts: 0,
        }
    }

    pub fn submit_world_entity_command(&mut self, entity_id: &str) -> Result<(), WorldScopeDenial> {
        if M6_ALLOWED_WORLD_ENTITIES.contains(&entity_id) {
            return Ok(());
        }
        self.denied_scope_attempts += 1;
        Err(WorldScopeDenial::ExcludedM7PlusEntity(entity_id.to_string()))
    }

    pub fn record_deposit_delta(&mut self, deposit_id: &str, remaining: u64) {
        self.deposit_remaining.insert(deposit_id.to_string(), remaining);
    }

    pub fn record_structure(&mut self, structure_id: &str, owner: &str) {
        self.placed_structures.insert(structure_id.to_string(), owner.to_string());
    }

    pub fn record_permission(&mut self, player_id: &str, role: &str) {
        self.region_permissions.insert(player_id.to_string(), role.to_string());
    }

    pub fn state_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f010-region-deltas/1.0");
        h.write_u64(self.world_seed);
        h.write_str(&self.generator_version);
        h.write_str(&self.biome_id);
        for (k, &v) in &self.deposit_remaining {
            h.write_str(k);
            h.write_u64(v);
        }
        for (k, v) in &self.placed_structures {
            h.write_str(k);
            h.write_str(v);
        }
        for (k, v) in &self.region_permissions {
            h.write_str(k);
            h.write_str(v);
        }
        h.finalize_hex()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreregisteredBatchSummary {
    pub seed_start: u64,
    pub seed_count: usize,
    pub extent_m: i32,
    pub region_edge_m: i32,
    pub starter_walk_radius_m: i32,
    pub remote_deposit_range_m: [i32; 2],
    pub biome_id: String,
    pub passed_count: usize,
    pub rejected_count: usize,
    pub rejected_seeds: Vec<u64>,
    pub total_attempts_recorded: usize,
    pub retried_attempt_seeds: usize,
    pub all_passed_have_6_resources_safe_spawn_sites_and_landmark: bool,
    pub all_passed_seam_order_match: bool,
    pub silent_reroll_count: usize,
    pub batch_digest_sha256: String,
}

pub fn evaluate_preregistered_100_seeds(seed_start: u64) -> (PreregisteredBatchSummary, Vec<SeedEvaluation>) {
    let catalog_items: Vec<String> = M6_DEPOSIT_CATALOG
        .iter()
        .map(|&(_, item)| item.to_string())
        .collect();

    let mut evals = Vec::with_capacity(100);
    let mut passed_count = 0usize;
    let mut rejected_seeds = Vec::new();
    let mut total_attempts = 0usize;
    let mut retried_seeds = 0usize;
    let mut all_passed_valid = true;
    let mut all_seam_ok = true;
    let mut silent_rerolls = 0usize;

    let mut h = CanonicalHasher::new("wf-f010-100-seed-batch/1.0");
    for offset in 0..100u64 {
        let seed = seed_start + offset;
        let ev = evaluate_single_seed(seed, GENERATOR_VERSION, &catalog_items);
        total_attempts += ev.attempts_recorded;
        if ev.attempts_recorded > 1 {
            retried_seeds += 1;
        }
        if ev.silent_reroll {
            silent_rerolls += 1;
        }
        h.write_u64(ev.seed);
        h.write_str(&ev.status);
        h.write_u64(ev.attempts_recorded as u64);
        if let Some(ref sha) = ev.combined_baseline_sha256 {
            h.write_str(sha);
        }
        if ev.status == "passed" {
            passed_count += 1;
            let has_6 = ev.starter_resource_sites.len() == 6
                && ev.starter_resource_sites.values().all(|&c| c >= 1);
            let remote_ok = ev
                .remote_deposit_dist_m
                .map(|d| d >= REMOTE_MIN_M as u32 && d <= REMOTE_MAX_M as u32)
                .unwrap_or(false);
            let valid = ev.spawn_x_m.is_some()
                && ev.spawn_y_m.is_some()
                && has_6
                && remote_ok
                && ev.build_pads_count >= 2
                && ev.poi_count >= 2
                && ev.disjoint_routes_ok;
            if !valid {
                all_passed_valid = false;
            }
            if !ev.seam_order_match {
                all_seam_ok = false;
            }
        } else {
            rejected_seeds.push(seed);
        }
        evals.push(ev);
    }

    let summary = PreregisteredBatchSummary {
        seed_start,
        seed_count: 100,
        extent_m: FP_EXTENT_M,
        region_edge_m: FP_REGION_EDGE_M,
        starter_walk_radius_m: STARTER_WALK_RADIUS_M,
        remote_deposit_range_m: [REMOTE_MIN_M, REMOTE_MAX_M],
        biome_id: BIOME_TEMPERATE_FOREST.to_string(),
        passed_count,
        rejected_count: rejected_seeds.len(),
        rejected_seeds,
        total_attempts_recorded: total_attempts,
        retried_attempt_seeds: retried_seeds,
        all_passed_have_6_resources_safe_spawn_sites_and_landmark: all_passed_valid,
        all_passed_seam_order_match: all_seam_ok,
        silent_reroll_count: silent_rerolls,
        batch_digest_sha256: h.finalize_hex(),
    };
    (summary, evals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preregistered_100_seeds_and_scope_delta_persistence() {
        let (summary, _evals) = evaluate_preregistered_100_seeds(6000);
        assert_eq!(summary.seed_count, 100);
        assert!(summary.passed_count >= 90);
        assert_eq!(summary.passed_count + summary.rejected_count, 100);
        assert_eq!(summary.silent_reroll_count, 0);
        assert!(summary.all_passed_have_6_resources_safe_spawn_sites_and_landmark);
        assert!(summary.all_passed_seam_order_match);

        let mut store = RegionDeltaStore::new(6000);
        store.record_deposit_delta("dep:iron:0", 0);
        store.record_structure("build:workshop:1", "player_alpha");
        store.record_permission("player_beta", "GroupMember");
        let before = store.state_sha256();
        for &bad in M6_PROHIBITED_FEATURES {
            assert!(matches!(
                store.submit_world_entity_command(bad),
                Err(WorldScopeDenial::ExcludedM7PlusEntity(_))
            ));
        }
        assert_eq!(store.state_sha256(), before);
        let ser = serde_json::to_string(&store).unwrap();
        let reloaded: RegionDeltaStore = serde_json::from_str(&ser).unwrap();
        assert_eq!(reloaded.state_sha256(), before);
        assert_eq!(reloaded.deposit_remaining["dep:iron:0"], 0);
    }
}
