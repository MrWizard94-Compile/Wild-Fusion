use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wf_architecture_contracts::CanonicalHasher;
use wf_character_core::{PosMm, HEALTH_MAX, STAMINA_MAX_MILLI};

pub const TOOL_CONDITION_MAX: u32 = 100;
pub const REPAIR_SCRAP_COST: u64 = 2;
pub const SPAWN_PROTECTION_SECONDS: u64 = 30;
pub const LOOT_RECOVERY_SECONDS: u64 = 900;
pub const GATHER_TOOL_ID: &str = "equipment.gather_tool";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurvivalDenial {
    ToolDepletedUseHandFallback,
    InsufficientScrapForRepair { required: u64, available: u64 },
    ToolAlreadyFullCondition,
    UnapprovedHungerHydrationRejected,
    PermanentSkillTreeDisallowedInM6,
    PermanentCharacterWipeForbidden,
    RecoveryContainerNotFound,
    RecoveryAlreadyClaimed,
    PlayerDisconnectedCannotClaim,
    UnauthorizedRecoveryActor,
    InvalidDamageAmount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolState {
    pub tool_id: String,
    pub condition: u32,
    pub max_condition: u32,
    pub committed_uses: u64,
    pub repair_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryContainer {
    pub container_id: String,
    pub death_event_id: String,
    pub owner_player_id: String,
    pub drop_pos_mm: PosMm,
    pub expires_in_seconds: u64,
    pub items: BTreeMap<String, u64>,
    pub claimed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerSurvivalState {
    pub player_id: String,
    pub health: u32,
    pub stamina_milli: i64,
    pub alive: bool,
    pub connected: bool,
    pub death_seq: u64,
    pub spawn_protection_seconds: u64,
    pub pos_mm: PosMm,
    pub safe_spawn_mm: PosMm,
    pub gather_tool: ToolState,
    pub inventory: BTreeMap<String, u64>,
    pub inflight_transfer_escrow: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionReceipt {
    pub request_id: String,
    pub accepted: bool,
    pub idempotent_replay: bool,
    pub denial: Option<SurvivalDenial>,
    pub note: String,
    pub state_sha256: String,
}

pub struct SurvivalEngine {
    pub players: BTreeMap<String, PlayerSurvivalState>,
    pub recovery_containers: BTreeMap<String, RecoveryContainer>,
    processed: BTreeMap<String, ActionReceipt>,
    pub total_deaths_committed: u64,
    pub total_hand_gathers: u64,
    pub total_tool_gathers: u64,
}

impl SurvivalEngine {
    pub fn new() -> Self {
        Self {
            players: BTreeMap::new(),
            recovery_containers: BTreeMap::new(),
            processed: BTreeMap::new(),
            total_deaths_committed: 0,
            total_hand_gathers: 0,
            total_tool_gathers: 0,
        }
    }

    pub fn register_player(&mut self, player_id: &str, safe_spawn_mm: PosMm) {
        self.players.insert(
            player_id.to_string(),
            PlayerSurvivalState {
                player_id: player_id.to_string(),
                health: HEALTH_MAX,
                stamina_milli: STAMINA_MAX_MILLI,
                alive: true,
                connected: true,
                death_seq: 0,
                spawn_protection_seconds: SPAWN_PROTECTION_SECONDS,
                pos_mm: safe_spawn_mm,
                safe_spawn_mm,
                gather_tool: ToolState {
                    tool_id: GATHER_TOOL_ID.to_string(),
                    condition: TOOL_CONDITION_MAX,
                    max_condition: TOOL_CONDITION_MAX,
                    committed_uses: 0,
                    repair_count: 0,
                },
                inventory: BTreeMap::new(),
                inflight_transfer_escrow: BTreeMap::new(),
            },
        );
    }

    pub fn credit_item(&mut self, player_id: &str, item_id: &str, qty: u64) {
        if let Some(p) = self.players.get_mut(player_id) {
            *p.inventory.entry(item_id.to_string()).or_insert(0) += qty;
        }
    }

    pub fn begin_transfer_escrow(&mut self, player_id: &str, item_id: &str, qty: u64) -> bool {
        let Some(p) = self.players.get_mut(player_id) else {
            return false;
        };
        let bal = p.inventory.get(item_id).copied().unwrap_or(0);
        if bal < qty {
            return false;
        }
        if bal == qty {
            p.inventory.remove(item_id);
        } else {
            p.inventory.insert(item_id.to_string(), bal - qty);
        }
        *p.inflight_transfer_escrow
            .entry(item_id.to_string())
            .or_insert(0) += qty;
        true
    }

    pub fn total_conserved_item(&self, item_id: &str) -> u64 {
        let mut sum = 0u64;
        for p in self.players.values() {
            sum += p.inventory.get(item_id).copied().unwrap_or(0);
            sum += p.inflight_transfer_escrow.get(item_id).copied().unwrap_or(0);
        }
        for c in self.recovery_containers.values() {
            if !c.claimed {
                sum += c.items.get(item_id).copied().unwrap_or(0);
            }
        }
        sum
    }

    pub fn state_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f002-survival/1.0");
        h.write_u64(self.total_deaths_committed);
        h.write_u64(self.total_hand_gathers);
        h.write_u64(self.total_tool_gathers);
        for p in self.players.values() {
            h.write_str(&p.player_id);
            h.write_u32(p.health);
            h.write_i64(p.stamina_milli);
            h.write_bool(p.alive);
            h.write_bool(p.connected);
            h.write_u64(p.death_seq);
            h.write_u32(p.gather_tool.condition);
            h.write_u64(p.gather_tool.committed_uses);
            h.write_u64(p.gather_tool.repair_count);
            for (k, &v) in &p.inventory {
                h.write_str(k);
                h.write_u64(v);
            }
            for (k, &v) in &p.inflight_transfer_escrow {
                h.write_str(k);
                h.write_u64(v);
            }
        }
        for c in self.recovery_containers.values() {
            h.write_str(&c.container_id);
            h.write_str(&c.death_event_id);
            h.write_bool(c.claimed);
            for (k, &v) in &c.items {
                h.write_str(k);
                h.write_u64(v);
            }
        }
        h.finalize_hex()
    }

    fn finish_and_cache(&mut self, req_id: &str, accepted: bool, denial: Option<SurvivalDenial>, note: &str) -> ActionReceipt {
        let r = ActionReceipt {
            request_id: req_id.to_string(),
            accepted,
            idempotent_replay: false,
            denial,
            note: note.to_string(),
            state_sha256: self.state_sha256(),
        };
        self.processed.insert(req_id.to_string(), r.clone());
        r
    }

    /// M6-029: Commit gathering-tool action (debits exactly 1 condition only on committed use;
    /// invalid retries never debit; depleted tool returns ToolDepletedUseHandFallback).
    pub fn commit_gather_action(
        &mut self,
        request_id: &str,
        player_id: &str,
        use_tool: bool,
        valid_target: bool,
        yield_item: &str,
    ) -> ActionReceipt {
        if let Some(prior) = self.processed.get(request_id) {
            let mut rep = prior.clone();
            rep.idempotent_replay = true;
            return rep;
        }
        if !valid_target {
            return self.finish_and_cache(
                request_id,
                false,
                Some(SurvivalDenial::InvalidDamageAmount),
                "INVALID_TARGET: zero condition debit",
            );
        }
        let Some(p) = self.players.get_mut(player_id) else {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::UnauthorizedRecoveryActor), "unknown player");
        };
        if !p.connected {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::PlayerDisconnectedCannotClaim), "disconnected");
        }
        if use_tool {
            if p.gather_tool.condition == 0 {
                return self.finish_and_cache(
                    request_id,
                    false,
                    Some(SurvivalDenial::ToolDepletedUseHandFallback),
                    "TOOL_DEPLETED: hand gather fallback remains available",
                );
            }
            p.gather_tool.condition -= 1;
            p.gather_tool.committed_uses += 1;
            *p.inventory.entry(yield_item.to_string()).or_insert(0) += 2;
            self.total_tool_gathers += 1;
            return self.finish_and_cache(request_id, true, None, "TOOL_GATHER_COMMITTED");
        }
        // Hand gather fallback always works even at 0 tool condition (prevents bootstrap lock!)
        *p.inventory.entry(yield_item.to_string()).or_insert(0) += 1;
        self.total_hand_gathers += 1;
        self.finish_and_cache(request_id, true, None, "HAND_GATHER_COMMITTED")
    }

    /// M6-029: Repair gather tool using exact scrap cost; idempotent; capped at 100.
    pub fn repair_gather_tool(&mut self, request_id: &str, player_id: &str) -> ActionReceipt {
        if let Some(prior) = self.processed.get(request_id) {
            let mut rep = prior.clone();
            rep.idempotent_replay = true;
            return rep;
        }
        let Some(p) = self.players.get_mut(player_id) else {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::UnauthorizedRecoveryActor), "unknown player");
        };
        if p.gather_tool.condition >= TOOL_CONDITION_MAX {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::ToolAlreadyFullCondition), "already full");
        }
        let scrap = p.inventory.get("resource.scrap").copied().unwrap_or(0);
        if scrap < REPAIR_SCRAP_COST {
            return self.finish_and_cache(
                request_id,
                false,
                Some(SurvivalDenial::InsufficientScrapForRepair {
                    required: REPAIR_SCRAP_COST,
                    available: scrap,
                }),
                "insufficient scrap",
            );
        }
        if scrap == REPAIR_SCRAP_COST {
            p.inventory.remove("resource.scrap");
        } else {
            p.inventory
                .insert("resource.scrap".to_string(), scrap - REPAIR_SCRAP_COST);
        }
        p.gather_tool.condition = TOOL_CONDITION_MAX;
        p.gather_tool.repair_count += 1;
        self.finish_and_cache(request_id, true, None, "TOOL_REPAIRED_TO_100")
    }

    /// Explicit M6 scope guards for D-14 (`HS` active, no unapproved hunger/hydration, no skill tree, no wipe).
    pub fn reject_unapproved_mechanic(&mut self, request_id: &str, mechanic: &str) -> ActionReceipt {
        let denial = match mechanic {
            "hunger_hydration_drain" => SurvivalDenial::UnapprovedHungerHydrationRejected,
            "permanent_skill_tree" => SurvivalDenial::PermanentSkillTreeDisallowedInM6,
            _ => SurvivalDenial::PermanentCharacterWipeForbidden,
        };
        self.finish_and_cache(request_id, false, Some(denial), "M6_SCOPE_GUARD_DENIED")
    }

    pub fn set_connected(&mut self, player_id: &str, connected: bool) {
        if let Some(p) = self.players.get_mut(player_id) {
            p.connected = connected;
        }
    }

    /// M6-018: Atomic single death disposition keyed by stable death_event_id.
    /// Rolls any in-flight transfer escrow back into the recovery container (zero loss, zero duplicate, zero wipe).
    pub fn process_death_and_respawn(
        &mut self,
        request_id: &str,
        death_event_id: &str,
        player_id: &str,
    ) -> ActionReceipt {
        if let Some(prior) = self.processed.get(request_id) {
            let mut rep = prior.clone();
            rep.idempotent_replay = true;
            return rep;
        }
        // Check if death_event_id already produced a container (duplicate death/recovery spawn attempt!)
        if self
            .recovery_containers
            .values()
            .any(|c| c.death_event_id == death_event_id)
        {
            return self.finish_and_cache(
                request_id,
                true,
                None,
                "DEATH_DISPOSITION_ALREADY_COMMITTED_IDEMPOTENT",
            );
        }

        let Some(p) = self.players.get_mut(player_id) else {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::UnauthorizedRecoveryActor), "unknown player");
        };
        p.death_seq += 1;
        let container_id = format!("recovery:{}:{}", player_id, p.death_seq);

        // Atomically move carried stock + abort in-flight escrow into ONE recovery container (tool retained — never wiped!)
        let mut dropped = BTreeMap::new();
        for (k, v) in std::mem::take(&mut p.inventory) {
            if v > 0 {
                *dropped.entry(k).or_insert(0) += v;
            }
        }
        for (k, v) in std::mem::take(&mut p.inflight_transfer_escrow) {
            if v > 0 {
                *dropped.entry(k).or_insert(0) += v;
            }
        }

        let drop_pos = p.pos_mm;
        p.health = HEALTH_MAX;
        p.stamina_milli = STAMINA_MAX_MILLI;
        p.alive = true;
        p.pos_mm = p.safe_spawn_mm;
        p.spawn_protection_seconds = SPAWN_PROTECTION_SECONDS;

        self.recovery_containers.insert(
            container_id.clone(),
            RecoveryContainer {
                container_id: container_id.clone(),
                death_event_id: death_event_id.to_string(),
                owner_player_id: player_id.to_string(),
                drop_pos_mm: drop_pos,
                expires_in_seconds: LOOT_RECOVERY_SECONDS,
                items: dropped,
                claimed: false,
            },
        );
        self.total_deaths_committed += 1;
        self.finish_and_cache(request_id, true, None, &format!("RESPAWNED_CONTAINER:{}", container_id))
    }

    /// M6-018: Atomic single claim of recovery container (second claim fails closed -> zero duplicate items).
    pub fn claim_recovery_container(
        &mut self,
        request_id: &str,
        player_id: &str,
        container_id: &str,
    ) -> ActionReceipt {
        if let Some(prior) = self.processed.get(request_id) {
            let mut rep = prior.clone();
            rep.idempotent_replay = true;
            return rep;
        }
        let connected = self.players.get(player_id).map(|p| p.connected).unwrap_or(false);
        if !connected {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::PlayerDisconnectedCannotClaim), "disconnected");
        }
        let Some(c) = self.recovery_containers.get_mut(container_id) else {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::RecoveryContainerNotFound), "not found");
        };
        if c.owner_player_id != player_id {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::UnauthorizedRecoveryActor), "not owner");
        }
        if c.claimed {
            return self.finish_and_cache(request_id, false, Some(SurvivalDenial::RecoveryAlreadyClaimed), "already claimed");
        }
        let items = std::mem::take(&mut c.items);
        c.claimed = true;
        let p = self.players.get_mut(player_id).unwrap();
        for (k, v) in items {
            *p.inventory.entry(k).or_insert(0) += v;
        }
        self.finish_and_cache(request_id, true, None, "RECOVERY_CLAIMED_ONCE")
    }
}

impl Default for SurvivalEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m6_029_100_tool_uses_hand_fallback_and_exact_scrap_repair() {
        let mut eng = SurvivalEngine::new();
        eng.register_player("p1", PosMm { x_mm: 100_000, y_mm: 100_000, z_mm: 10_000 });
        for i in 1..=100u64 {
            let r = eng.commit_gather_action(&format!("g-{}", i), "p1", true, true, "resource.iron_ore");
            assert!(r.accepted);
        }
        assert_eq!(eng.players["p1"].gather_tool.condition, 0);
        // Invalid target & duplicate retry do not debit
        let bad = eng.commit_gather_action("g-bad", "p1", true, false, "resource.iron_ore");
        assert!(!bad.accepted);
        let rep = eng.commit_gather_action("g-1", "p1", true, true, "resource.iron_ore");
        assert!(rep.idempotent_replay);
        // Zero condition rejects tool use, hand gather succeeds to obtain scrap
        let dep = eng.commit_gather_action("g-101-tool", "p1", true, true, "resource.scrap");
        assert_eq!(dep.denial, Some(SurvivalDenial::ToolDepletedUseHandFallback));
        assert!(eng.commit_gather_action("hand-1", "p1", false, true, "resource.scrap").accepted);
        assert!(eng.commit_gather_action("hand-2", "p1", false, true, "resource.scrap").accepted);
        // Repair consumes exact 2 scrap, sets condition to 100; duplicate restore blocked
        assert!(eng.repair_gather_tool("rep-1", "p1").accepted);
        assert_eq!(eng.players["p1"].gather_tool.condition, 100);
        assert_eq!(eng.players["p1"].inventory.get("resource.scrap").copied().unwrap_or(0), 0);
        let dup_rep = eng.repair_gather_tool("rep-2", "p1");
        assert_eq!(dup_rep.denial, Some(SurvivalDenial::ToolAlreadyFullCondition));
    }

    #[test]
    fn m6_018_death_during_transfer_reconnect_and_no_duplicate_claim() {
        let mut eng = SurvivalEngine::new();
        eng.register_player("p1", PosMm { x_mm: 50_000, y_mm: 50_000, z_mm: 10_000 });
        eng.credit_item("p1", "resource.iron_ore", 10);
        assert!(eng.begin_transfer_escrow("p1", "resource.iron_ore", 4));
        assert_eq!(eng.total_conserved_item("resource.iron_ore"), 10);

        // Disconnect and die during in-flight transfer
        eng.set_connected("p1", false);
        assert!(eng.process_death_and_respawn("death-req-1", "death-evt-1", "p1").accepted);
        // Retry recovery spawn with different request_id but same death_event_id -> still 1 container
        assert!(eng.process_death_and_respawn("death-req-2", "death-evt-1", "p1").accepted);
        assert_eq!(eng.recovery_containers.len(), 1);
        assert_eq!(eng.total_conserved_item("resource.iron_ore"), 10);

        // Disconnected claim denied; reconnect then claim succeeds once; second claim denied
        assert_eq!(
            eng.claim_recovery_container("cl-disc", "p1", "recovery:p1:1").denial,
            Some(SurvivalDenial::PlayerDisconnectedCannotClaim)
        );
        eng.set_connected("p1", true);
        assert!(eng.claim_recovery_container("cl-1", "p1", "recovery:p1:1").accepted);
        assert_eq!(
            eng.claim_recovery_container("cl-2", "p1", "recovery:p1:1").denial,
            Some(SurvivalDenial::RecoveryAlreadyClaimed)
        );
        assert_eq!(eng.players["p1"].inventory["resource.iron_ore"], 10);
        assert_eq!(eng.total_conserved_item("resource.iron_ore"), 10);
    }
}
