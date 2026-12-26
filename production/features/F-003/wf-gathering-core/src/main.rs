use serde::Serialize;
use wf_authority_core::permissions::{PermissionRegistry, RoleTier};
use wf_character_core::PosMm;
use wf_gathering_core::{
    GatherDenial, GatherRequest, GatheringWorld, M6_DEPOSIT_CATALOG,
};

#[derive(Serialize)]
struct F003ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    m6_deposit_types_registered: usize,
    m7_out_of_scope_deposits_rejected: usize,
    all_six_resources_gathered: bool,
    final_node_race_winner_accepted: bool,
    final_node_race_loser_depleted: bool,
    final_node_remaining_after_race: u64,
    idempotent_retry_exact: bool,
    unauthorized_gather_denied: bool,
    out_of_range_gather_denied: bool,
    zero_condition_tool_denied_hand_succeeded: bool,
    reserve_renewal_rejected: bool,
    all_six_resources_strictly_conserved: bool,
    discovered_resources_count: usize,
    reload_preserves_depletion_bit_exact: bool,
    world_sha256: String,
}

fn main() {
    let mut perms = PermissionRegistry::default();
    perms.set_role("player_alpha", RoleTier::Owner);
    perms.set_role("player_beta", RoleTier::GroupMember);
    perms.set_role("player_intruder", RoleTier::Unauthorized);

    let mut world = GatheringWorld::new(perms.clone());
    let origin = PosMm { x_mm: 120_000, y_mm: 120_000, z_mm: 10_000 };

    // Register all 6 M6 starter deposits (+ fallback nodes)
    for (idx, &(dep_kind, _item_id)) in M6_DEPOSIT_CATALOG.iter().enumerate() {
        let pos = PosMm {
            x_mm: origin.x_mm + (idx as i64) * 500,
            y_mm: origin.y_mm,
            z_mm: origin.z_mm,
        };
        world
            .add_deposit(&format!("primary-{}", dep_kind), dep_kind, "R(0,0)", pos, 10)
            .expect("add m6 deposit");
        let fb_pos = PosMm {
            x_mm: origin.x_mm + 40_000 + (idx as i64) * 1_000,
            y_mm: origin.y_mm,
            z_mm: origin.z_mm,
        };
        world
            .add_deposit(&format!("fallback-{}", dep_kind), dep_kind, "R(0,0)", fb_pos, 25)
            .expect("add fallback m6 deposit");
    }
    // Single-unit contention node
    world
        .add_deposit("race-node-iron", "deposit.iron_ore", "R(0,0)", origin, 1)
        .expect("add race node");

    // Reject M7+ out-of-scope deposits
    let mut m7_out_of_scope_deposits_rejected = 0usize;
    for bad in ["deposit.water", "deposit.crude_oil", "deposit.bauxite", "deposit.rare_earth_ore"] {
        if matches!(
            world.add_deposit("bad", bad, "R(0,0)", origin, 100),
            Err(GatherDenial::OutOfScopeDepositRejected(_))
        ) {
            m7_out_of_scope_deposits_rejected += 1;
        }
    }

    world.discover_near(origin, 180_000);

    // Gather from all 6 M6 starter resource types
    let mut gathered_count = 0usize;
    for (idx, &(dep_kind, _)) in M6_DEPOSIT_CATALOG.iter().enumerate() {
        let pos = PosMm {
            x_mm: origin.x_mm + (idx as i64) * 500,
            y_mm: origin.y_mm,
            z_mm: origin.z_mm,
        };
        let r = world.gather(&GatherRequest {
            request_id: format!("gather-all-{}", idx),
            player_id: "player_alpha".to_string(),
            player_pos_mm: pos,
            deposit_id: format!("primary-{}", dep_kind),
            use_tool: true,
            tool_condition: 80,
        });
        if r.accepted && r.yield_granted == 2 {
            gathered_count += 1;
        }
    }
    let all_six_resources_gathered = gathered_count == 6;

    // Simultaneous final-node contention (alpha vs beta for last 1 iron_ore)
    let r_win = world.gather(&GatherRequest {
        request_id: "race-alpha".to_string(),
        player_id: "player_alpha".to_string(),
        player_pos_mm: origin,
        deposit_id: "race-node-iron".to_string(),
        use_tool: true,
        tool_condition: 80,
    });
    let r_lose = world.gather(&GatherRequest {
        request_id: "race-beta".to_string(),
        player_id: "player_beta".to_string(),
        player_pos_mm: origin,
        deposit_id: "race-node-iron".to_string(),
        use_tool: true,
        tool_condition: 80,
    });
    let final_node_race_winner_accepted = r_win.accepted && r_win.yield_granted == 1;
    let final_node_race_loser_depleted = !r_lose.accepted && r_lose.denial == Some(GatherDenial::DepositDepleted);
    let final_node_remaining_after_race = world.deposits["race-node-iron"].remaining_qty;

    // Idempotent retry
    let r_rep = world.gather(&GatherRequest {
        request_id: "race-alpha".to_string(),
        player_id: "player_alpha".to_string(),
        player_pos_mm: origin,
        deposit_id: "race-node-iron".to_string(),
        use_tool: true,
        tool_condition: 80,
    });
    let idempotent_retry_exact = r_rep.accepted && r_rep.idempotent_replay && r_rep.yield_granted == 1;

    // Unauthorized, out-of-range, and zero-condition hand fallback
    let unauthorized_gather_denied = world
        .gather(&GatherRequest {
            request_id: "neg-unauth".to_string(),
            player_id: "player_intruder".to_string(),
            player_pos_mm: origin,
            deposit_id: "primary-deposit.wood".to_string(),
            use_tool: false,
            tool_condition: 0,
        })
        .denial
        == Some(GatherDenial::PermissionDenied);

    let out_of_range_gather_denied = world
        .gather(&GatherRequest {
            request_id: "neg-far".to_string(),
            player_id: "player_alpha".to_string(),
            player_pos_mm: PosMm { x_mm: origin.x_mm + 10_000, y_mm: origin.y_mm, z_mm: origin.z_mm },
            deposit_id: "primary-deposit.wood".to_string(),
            use_tool: false,
            tool_condition: 0,
        })
        .denial
        == Some(GatherDenial::OutOfRange);

    let tool0 = world.gather(&GatherRequest {
        request_id: "neg-tool0".to_string(),
        player_id: "player_alpha".to_string(),
        player_pos_mm: PosMm { x_mm: origin.x_mm + 2_500, y_mm: origin.y_mm, z_mm: origin.z_mm },
        deposit_id: "primary-deposit.scrap".to_string(),
        use_tool: true,
        tool_condition: 0,
    });
    let hand0 = world.gather(&GatherRequest {
        request_id: "hand-scrap".to_string(),
        player_id: "player_alpha".to_string(),
        player_pos_mm: PosMm { x_mm: origin.x_mm + 2_500, y_mm: origin.y_mm, z_mm: origin.z_mm },
        deposit_id: "primary-deposit.scrap".to_string(),
        use_tool: false,
        tool_condition: 0,
    });
    let zero_condition_tool_denied_hand_succeeded =
        tool0.denial == Some(GatherDenial::ToolDepletedUseHand) && hand0.accepted && hand0.yield_granted == 1;

    let reserve_renewal_rejected = world.reject_reserve_renewal() == Err(GatherDenial::ReserveRenewalForbiddenInM6);

    // Exact item conservation across all 6 starter resource types
    let all_six_resources_strictly_conserved = M6_DEPOSIT_CATALOG
        .iter()
        .all(|&(_, item_id)| world.total_conserved(item_id) == world.initial_total(item_id));

    let projections = world.project_discovery(origin);
    let discovered_resources_count = projections
        .iter()
        .filter(|p| p.nearest_active_deposit_id.is_some())
        .count();

    // Persist & reload: zero hidden reset of depleted/partial deposits
    let snap = world.snapshot();
    let json_bytes = serde_json::to_string(&snap).unwrap();
    let decoded: wf_gathering_core::PersistentGatheringSnapshot = serde_json::from_str(&json_bytes).unwrap();
    let reloaded = GatheringWorld::restore_from_snapshot(decoded, perms, world.total_gathers_committed);
    let reload_preserves_depletion_bit_exact = reloaded.world_sha256() == world.world_sha256()
        && reloaded.deposits["race-node-iron"].remaining_qty == 0;

    let report = F003ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-003",
        m6_deposit_types_registered: M6_DEPOSIT_CATALOG.len(),
        m7_out_of_scope_deposits_rejected,
        all_six_resources_gathered,
        final_node_race_winner_accepted,
        final_node_race_loser_depleted,
        final_node_remaining_after_race,
        idempotent_retry_exact,
        unauthorized_gather_denied,
        out_of_range_gather_denied,
        zero_condition_tool_denied_hand_succeeded,
        reserve_renewal_rejected,
        all_six_resources_strictly_conserved,
        discovered_resources_count,
        reload_preserves_depletion_bit_exact,
        world_sha256: world.world_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
