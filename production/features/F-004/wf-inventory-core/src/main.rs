use serde::Serialize;
use wf_authority_core::permissions::{PermissionRegistry, RoleTier};
use wf_inventory_core::{
    resolve_canonical_item, validate_alias_registration, validate_item_class, InventoryDenial,
    InventoryEconomy, ItemClass, M6_ITEMS, M6_RECIPES,
};

#[derive(Serialize)]
struct F004ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    m6_item_count: usize,
    m6_recipe_count: usize,
    canonical_wood_alias_resolved: bool,
    alias_collision_rejected: bool,
    wrong_resource_class_rejected: bool,
    unapproved_m7_items_rejected: usize,
    last_item_race_single_winner: bool,
    last_item_replay_idempotent: bool,
    invalid_recipe_denied_unchanged: bool,
    wrong_station_denied_unchanged: bool,
    insufficient_inputs_denied_unchanged: bool,
    full_output_buffer_blocked_unchanged: bool,
    bootstrap_craft_chain_completed: bool,
    m6_026_seeded_ops_executed: u64,
    m6_026_duplicate_replays_injected: u64,
    m6_026_illegal_quantities_rejected: u64,
    m6_026_zero_imbalance_conserved: bool,
    ledger_sha256: String,
}

fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 32
}

fn main() {
    let mut perms = PermissionRegistry::default();
    perms.set_role("player_alpha", RoleTier::Owner);
    perms.set_role("player_beta", RoleTier::GroupMember);
    perms.set_role("player_visitor", RoleTier::Visitor);

    let mut eco = InventoryEconomy::new(perms);
    eco.register_player("player_alpha");
    eco.register_player("player_beta");
    eco.register_storage("storage.shared.01", "player_alpha", 50_000);

    // 1. RC-R-154: Exact starter catalog & canonical wood alias + negative controls
    let canonical_wood_alias_resolved =
        resolve_canonical_item("resource.timber").map(|i| i.id) == Ok("resource.wood");
    let alias_collision_rejected = matches!(
        validate_alias_registration("resource.stone", "resource.wood"),
        Err(InventoryDenial::AliasCollisionRejected(_))
    );
    let wrong_resource_class_rejected = matches!(
        validate_item_class("material.iron_ingot", ItemClass::RawResource),
        Err(InventoryDenial::WrongResourceClass(_))
    );
    let mut unapproved_m7_items_rejected = 0usize;
    for bad in ["material.steel_ingot", "resource.crude_oil", "component.servo_motor", "resource.bauxite"] {
        if matches!(resolve_canonical_item(bad), Err(InventoryDenial::UnapprovedCatalogItem(_))) {
            unapproved_m7_items_rejected += 1;
        }
    }

    // 2. M6-005: Concurrent last-item contention + retry idempotency
    eco.credit_from_gather("player_alpha", "resource.timber", 1).unwrap();
    assert!(eco.deposit_to_storage("m5-dep", "player_alpha", "storage.shared.01", "resource.wood", 1).accepted);
    let win = eco.take_from_storage("m5-race-alpha", "player_alpha", "storage.shared.01", "resource.wood", 1);
    let lose = eco.take_from_storage("m5-race-beta", "player_beta", "storage.shared.01", "resource.wood", 1);
    let last_item_race_single_winner =
        win.accepted && !lose.accepted && lose.denial == Some(InventoryDenial::InsufficientStock);
    let rep = eco.take_from_storage("m5-race-alpha", "player_alpha", "storage.shared.01", "resource.wood", 1);
    let last_item_replay_idempotent =
        rep.accepted && rep.idempotent_replay && eco.player_qty("player_alpha", "resource.wood") == 1;

    // 3. M6-006: Bootstrap craft from gathered stock + negative craft denials
    let pre_denial_sha = eco.ledger_sha256();
    let r_inv = eco.craft_recipe("neg-rec", "player_alpha", "machine.workbench", "recipe.m7_steel", false);
    let invalid_recipe_denied_unchanged =
        matches!(r_inv.denial, Some(InventoryDenial::InvalidRecipe(_))) && eco.ledger_sha256() == pre_denial_sha;

    let r_ws = eco.craft_recipe("neg-station", "player_alpha", "machine.workbench", "recipe.iron_ingot", false);
    let wrong_station_denied_unchanged =
        matches!(r_ws.denial, Some(InventoryDenial::WrongStation { .. })) && eco.ledger_sha256() == pre_denial_sha;

    let r_ins = eco.craft_recipe("neg-insuff", "player_alpha", "machine.workbench", "recipe.wire", false);
    let insufficient_inputs_denied_unchanged =
        r_ins.denial == Some(InventoryDenial::InsufficientStock) && eco.ledger_sha256() == pre_denial_sha;

    eco.credit_from_gather("player_alpha", "resource.iron_ore", 8).unwrap();
    eco.credit_from_gather("player_alpha", "resource.copper_ore", 4).unwrap();
    eco.credit_from_gather("player_alpha", "resource.coal", 3).unwrap();
    eco.credit_from_gather("player_alpha", "resource.scrap", 2).unwrap();

    let pre_buf_sha = eco.ledger_sha256();
    let r_full = eco.craft_recipe("neg-full", "player_alpha", "machine.smelter", "recipe.iron_ingot", true);
    let full_output_buffer_blocked_unchanged =
        r_full.denial == Some(InventoryDenial::OutputBufferFull) && eco.ledger_sha256() == pre_buf_sha;

    let b1 = eco.craft_recipe("boot-iron", "player_alpha", "machine.smelter", "recipe.iron_ingot", false).accepted;
    let b2 = eco.craft_recipe("boot-copper", "player_alpha", "machine.smelter", "recipe.copper_ingot", false).accepted;
    let b3 = eco.craft_recipe("boot-wire", "player_alpha", "machine.workbench", "recipe.wire", false).accepted;
    let b4 = eco.craft_recipe("boot-parts", "player_alpha", "machine.workbench", "recipe.mechanical_parts_manual", false).accepted;
    let b5 = eco.craft_recipe("boot-conv", "player_alpha", "machine.workbench", "recipe.conveyor_segment", false).accepted;
    let bootstrap_craft_chain_completed = b1 && b2 && b3 && b4 && b5
        && eco.player_qty("player_alpha", "component.conveyor_segment") == 2;

    // 4. M6-026: 10,000 seeded operations with injected duplicate replays & illegal quantities
    let mut rng = 0x2026_0004_u64;
    let mut ops_executed = 0u64;
    let mut dup_replays = 0u64;
    let mut illegal_rejected = 0u64;

    // Seed initial working pool
    for item in ["resource.iron_ore", "resource.copper_ore", "resource.coal", "resource.scrap", "resource.wood"] {
        eco.credit_from_gather("player_alpha", item, 5_000).unwrap();
        eco.credit_from_gather("player_beta", item, 5_000).unwrap();
    }

    let mut last_req_id = String::new();
    let mut last_actor = "player_alpha";
    let mut last_item = "resource.iron_ore";

    for i in 0..10_000u64 {
        let roll = next_u64(&mut rng) % 20;
        let actor = if (next_u64(&mut rng) & 1) == 0 { "player_alpha" } else { "player_beta" };
        let req = format!("m26-op-{}", i);
        if roll == 0 && !last_req_id.is_empty() {
            // Duplicate retry injection
            let r = eco.deposit_to_storage(&last_req_id, last_actor, "storage.shared.01", last_item, 1);
            if r.idempotent_replay {
                dup_replays += 1;
            }
        } else if roll == 1 {
            // Illegal quantity 0 or overflow injection
            let qty = if (i & 1) == 0 { 0 } else { 99_999 };
            let r = eco.deposit_to_storage(&req, actor, "storage.shared.01", "resource.wood", qty);
            if r.denial == Some(InventoryDenial::InvalidQuantity) {
                illegal_rejected += 1;
            }
        } else if roll < 7 {
            let item = ["resource.wood", "resource.iron_ore", "resource.copper_ore", "resource.coal"][(i % 4) as usize];
            eco.deposit_to_storage(&req, actor, "storage.shared.01", item, 1);
            last_req_id = req;
            last_actor = actor;
            last_item = item;
        } else if roll < 13 {
            let item = ["resource.wood", "resource.iron_ore", "resource.copper_ore", "resource.coal"][(i % 4) as usize];
            eco.take_from_storage(&req, actor, "storage.shared.01", item, 1);
        } else if roll < 16 {
            eco.craft_recipe(&req, actor, "machine.smelter", "recipe.iron_ingot", false);
        } else if roll < 18 {
            eco.craft_recipe(&req, actor, "machine.smelter", "recipe.copper_ingot", false);
        } else if roll == 18 {
            eco.craft_recipe(&req, actor, "machine.workbench", "recipe.wire", false);
        } else {
            eco.craft_recipe(&req, actor, "machine.assembler", "recipe.basic_circuit", false);
        }
        ops_executed += 1;
    }

    let m6_026_zero_imbalance_conserved = eco.check_conservation().is_ok();

    let report = F004ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-004",
        m6_item_count: M6_ITEMS.len(),
        m6_recipe_count: M6_RECIPES.len(),
        canonical_wood_alias_resolved,
        alias_collision_rejected,
        wrong_resource_class_rejected,
        unapproved_m7_items_rejected,
        last_item_race_single_winner,
        last_item_replay_idempotent,
        invalid_recipe_denied_unchanged,
        wrong_station_denied_unchanged,
        insufficient_inputs_denied_unchanged,
        full_output_buffer_blocked_unchanged,
        bootstrap_craft_chain_completed,
        m6_026_seeded_ops_executed: ops_executed,
        m6_026_duplicate_replays_injected: dup_replays,
        m6_026_illegal_quantities_rejected: illegal_rejected,
        m6_026_zero_imbalance_conserved,
        ledger_sha256: eco.ledger_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
