//! Wild Fusion — Milestone M6 WP-F-012 Pure Deterministic Permissions & Controlled Conflict Core
//! Covers:
//!   - M6-014: Starter 4-tier permission matrix (Owner, GroupMember, Visitor, Unauthorized) across
//!             storage, machine, and placement; commit-time authorization; mid-action grant revocation
//!             during in-flight pending requests with zero state mutation and zero leaked private state;
//!             M8 full role-hierarchy scope guard.
//!   - M6-017: Controlled non-core conflict and paid repair: protected core workshop remains immutable
//!             under all attacks; exposed non-core outpost obstacle accepts only server-validated legal
//!             damage (auth, permission, integer-mm range, cooldown) and idempotent paid repair
//!             (exact cost consumed once, readable non-color feedback, checked u128 conservation).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::identity::AuthSession;
use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};

pub const M6_CONFLICT_SCHEMA_VERSION: &str = "1.0";
pub const M6_CONFLICT_AUTH_SECRET: &str = "wf-m6-f012-conflict-authority-v1";
pub const COMBAT_REACH_MM: u64 = 12_000;
pub const REPAIR_REACH_MM: u64 = 8_000;
pub const ATTACK_COOLDOWN_MS: u64 = 1_500;
pub const MAX_SINGLE_HIT_DAMAGE_HP: u64 = 60;
pub const REPAIR_AMOUNT_HP: u64 = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictError {
    pub code: String,
    pub message: String,
}

impl ConflictError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetActionOp {
    StorageView,
    StorageDeposit,
    StorageWithdraw,
    MachineView,
    MachineOperate,
    MachineConfigure,
    PlacementBuild,
    PlacementModify,
}

impl TargetActionOp {
    pub fn required_capability(&self) -> Capability {
        match self {
            Self::StorageView => Capability::InventoryView,
            Self::StorageDeposit => Capability::InventoryDeposit,
            Self::StorageWithdraw => Capability::InventoryWithdraw,
            Self::MachineView => Capability::StructureView,
            Self::MachineOperate => Capability::MachineOperate,
            Self::MachineConfigure => Capability::MachineConfigure,
            Self::PlacementBuild => Capability::StructureBuild,
            Self::PlacementModify => Capability::StructureModify,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::StorageView => "storage.view",
            Self::StorageDeposit => "storage.deposit",
            Self::StorageWithdraw => "storage.withdraw",
            Self::MachineView => "machine.view",
            Self::MachineOperate => "machine.operate",
            Self::MachineConfigure => "machine.configure",
            Self::PlacementBuild => "placement.build",
            Self::PlacementModify => "placement.modify",
        }
    }

    pub fn all() -> [Self; 8] {
        [
            Self::StorageView,
            Self::StorageDeposit,
            Self::StorageWithdraw,
            Self::MachineView,
            Self::MachineOperate,
            Self::MachineConfigure,
            Self::PlacementBuild,
            Self::PlacementModify,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingActionTicket {
    pub request_id: String,
    pub actor_id: String,
    pub session_id: String,
    pub session_token: String,
    pub target_id: String,
    pub op: TargetActionOp,
    pub prepared_perm_epoch: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionActionReceipt {
    pub request_id: String,
    pub actor_id: String,
    pub target_id: String,
    pub op: String,
    pub accepted: bool,
    pub denial_code: Option<String>,
    /// Populated ONLY when accepted; strictly `None` on denial (zero private state leakage!).
    pub authorized_state_summary: Option<String>,
    pub committed_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictStructure {
    pub structure_id: String,
    pub build_id: String,
    pub owner_player_id: String,
    pub pos_mm: [i64; 3],
    pub is_protected_core: bool,
    pub hp: u64,
    pub max_hp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictFeedbackEvent {
    pub tick_ms: u64,
    pub kind: String,
    pub non_color_badge: String,
    pub actor_id: String,
    pub target_id: String,
    pub before_hp: u64,
    pub after_hp: u64,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageReceipt {
    pub request_id: String,
    pub attacker_id: String,
    pub target_id: String,
    pub accepted: bool,
    pub replayed_idempotent: bool,
    pub denial_code: Option<String>,
    pub damage_applied_hp: u64,
    /// Populated ONLY when accepted; strictly `0` on denial so denied requests never act as an HP oracle.
    pub target_hp_after: u64,
    pub feedback_badge: String,
    /// Populated ONLY when accepted; strictly `0` on denial so denied requests never leak live revision.
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairReceipt {
    pub request_id: String,
    pub actor_id: String,
    pub target_id: String,
    pub accepted: bool,
    pub replayed_idempotent: bool,
    pub denial_code: Option<String>,
    pub hp_restored: u64,
    /// Populated ONLY when accepted; strictly `0` on denial so denied requests never act as an HP oracle.
    pub target_hp_after: u64,
    pub cost_consumed: BTreeMap<String, u64>,
    pub feedback_badge: String,
    /// Populated ONLY when accepted; strictly `0` on denial so denied requests never leak live revision.
    pub revision: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedConflictSnapshot {
    pub schema_version: String,
    pub world: ConflictWorld,
    pub digest_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictWorld {
    pub schema_version: String,
    pub revision: u64,
    pub permission_epoch: u64,
    pub roles: BTreeMap<String, String>,
    pub revoked_actors: BTreeSet<String>,
    pub conflict_combatants: BTreeSet<String>,
    pub structures: BTreeMap<String, ConflictStructure>,
    pub storage_items: BTreeMap<String, u64>,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub last_attack_ms_by_actor: BTreeMap<String, u64>,
    pub initial_ledger: BTreeMap<String, u64>,
    pub sink_debits: BTreeMap<String, u64>,
    pub processed_damage: BTreeMap<String, (String, DamageReceipt)>,
    pub processed_repair: BTreeMap<String, (String, RepairReceipt)>,
    pub feedback_journal: Vec<ConflictFeedbackEvent>,
}

fn parse_role_strict(s: &str) -> Result<RoleTier, ConflictError> {
    match s {
        "Owner" => Ok(RoleTier::Owner),
        "GroupMember" => Ok(RoleTier::GroupMember),
        "Visitor" => Ok(RoleTier::Visitor),
        "Unauthorized" => Ok(RoleTier::Unauthorized),
        other => Err(ConflictError::new(
            "INVALID_ROLE_TIER",
            format!("unrecognized starter role '{}'", other),
        )),
    }
}

fn role_from_str(s: &str) -> RoleTier {
    parse_role_strict(s).unwrap_or(RoleTier::Unauthorized)
}

/// Overflow-safe unsigned squared Euclidean distance in millimetres (never panics or wraps negative).
fn dist_sq_mm(a: [i64; 3], b: [i64; 3]) -> u128 {
    let dx = a[0].abs_diff(b[0]) as u128;
    let dy = a[1].abs_diff(b[1]) as u128;
    let dz = a[2].abs_diff(b[2]) as u128;
    dx.saturating_mul(dx)
        .saturating_add(dy.saturating_mul(dy))
        .saturating_add(dz.saturating_mul(dz))
}

fn damage_fingerprint(
    attacker_id: &str,
    target_id: &str,
    attacker_pos_mm: [i64; 3],
    damage_hp: u64,
    now_ms: u64,
) -> String {
    let mut h = CanonicalHasher::new("wf-f012-dmg-fp/1.0");
    h.write_str(attacker_id);
    h.write_str(target_id);
    h.write_i64(attacker_pos_mm[0]);
    h.write_i64(attacker_pos_mm[1]);
    h.write_i64(attacker_pos_mm[2]);
    h.write_u64(damage_hp);
    h.write_u64(now_ms);
    h.finalize_hex()
}

fn repair_fingerprint(
    actor_id: &str,
    target_id: &str,
    actor_pos_mm: [i64; 3],
    now_ms: u64,
) -> String {
    let mut h = CanonicalHasher::new("wf-f012-rep-fp/1.0");
    h.write_str(actor_id);
    h.write_str(target_id);
    h.write_i64(actor_pos_mm[0]);
    h.write_i64(actor_pos_mm[1]);
    h.write_i64(actor_pos_mm[2]);
    h.write_u64(now_ms);
    h.finalize_hex()
}

fn repair_cost_spec() -> BTreeMap<String, u64> {
    BTreeMap::from([
        ("resource.wood".to_string(), 2u64),
        ("resource.scrap".to_string(), 1u64),
    ])
}

impl ConflictWorld {
    pub fn seeded_m6_conflict_arena() -> Self {
        let mut roles = BTreeMap::new();
        roles.insert("player_owner".to_string(), "Owner".to_string());
        roles.insert("player_group".to_string(), "GroupMember".to_string());
        roles.insert("player_visitor".to_string(), "Visitor".to_string());
        roles.insert("player_unauth".to_string(), "Unauthorized".to_string());
        roles.insert("player_raider".to_string(), "Visitor".to_string());

        let conflict_combatants = BTreeSet::from([
            "player_raider".to_string(),
            "player_owner".to_string(),
        ]);

        let mut structures = BTreeMap::new();
        structures.insert(
            "workshop.core.01".to_string(),
            ConflictStructure {
                structure_id: "workshop.core.01".to_string(),
                build_id: "build.smelter".to_string(),
                owner_player_id: "player_owner".to_string(),
                pos_mm: [100_000, 100_000, 10_000],
                is_protected_core: true,
                hp: 1_000,
                max_hp: 1_000,
            },
        );
        structures.insert(
            "outpost.obstacle.01".to_string(),
            ConflictStructure {
                structure_id: "outpost.obstacle.01".to_string(),
                build_id: "build.obstacle".to_string(),
                owner_player_id: "player_owner".to_string(),
                pos_mm: [120_000, 100_000, 10_000],
                is_protected_core: false,
                hp: 200,
                max_hp: 200,
            },
        );

        let storage_items = BTreeMap::from([("material.iron_ingot".to_string(), 10u64)]);
        let owner_inv = BTreeMap::from([
            ("resource.wood".to_string(), 10u64),
            ("resource.scrap".to_string(), 6u64),
        ]);
        let group_inv = BTreeMap::from([("resource.wood".to_string(), 4u64)]);

        let mut player_inventories = BTreeMap::new();
        player_inventories.insert("player_owner".to_string(), owner_inv);
        player_inventories.insert("player_group".to_string(), group_inv);
        player_inventories.insert("player_visitor".to_string(), BTreeMap::new());
        player_inventories.insert("player_unauth".to_string(), BTreeMap::new());
        player_inventories.insert("player_raider".to_string(), BTreeMap::new());

        let initial_ledger = BTreeMap::from([
            ("material.iron_ingot".to_string(), 10u64),
            ("resource.wood".to_string(), 14u64),
            ("resource.scrap".to_string(), 6u64),
        ]);

        Self {
            schema_version: M6_CONFLICT_SCHEMA_VERSION.to_string(),
            revision: 0,
            permission_epoch: 1,
            roles,
            revoked_actors: BTreeSet::new(),
            conflict_combatants,
            structures,
            storage_items,
            player_inventories,
            last_attack_ms_by_actor: BTreeMap::new(),
            initial_ledger,
            sink_debits: BTreeMap::new(),
            processed_damage: BTreeMap::new(),
            processed_repair: BTreeMap::new(),
            feedback_journal: Vec::new(),
        }
    }

    pub fn build_registry(&self) -> PermissionRegistry {
        let mut reg = PermissionRegistry::default();
        for (pid, r) in &self.roles {
            reg.set_role(pid.clone(), role_from_str(r));
        }
        for rev in &self.revoked_actors {
            reg.revoke_actor(rev);
        }
        reg
    }

    /// M6 scope guard: rejects M8 full role hierarchy / custom sub-groups cleanly.
    pub fn create_custom_subrole_m8_guard(&self, _role_name: &str) -> Result<(), ConflictError> {
        Err(ConflictError::new(
            "M8_ROLE_HIERARCHY_DISALLOWED_IN_M6",
            "full role hierarchy and custom sub-groups are deferred to M8",
        ))
    }

    /// Authenticated Owner-only revocation: verifies session token, forbids revoking an Owner or self,
    /// and advances `permission_epoch` + `revision`.
    pub fn revoke_actor_grant(
        &mut self,
        sessions: &BTreeMap<String, AuthSession>,
        admin_actor_id: &str,
        admin_session_id: &str,
        admin_session_token: &str,
        target_actor_id: &str,
    ) -> Result<(), ConflictError> {
        Self::verify_session(sessions, admin_actor_id, admin_session_id, admin_session_token)
            .map_err(|c| ConflictError::new(c, "admin session authentication failed"))?;
        let reg = self.build_registry();
        if reg.role_of(admin_actor_id) != RoleTier::Owner {
            return Err(ConflictError::new("PERMISSION_DENIED", "only Owner may revoke grants"));
        }
        if admin_actor_id == target_actor_id || reg.role_of(target_actor_id) == RoleTier::Owner {
            return Err(ConflictError::new("CANNOT_REVOKE_OWNER", "Owner cannot be revoked or self-revoked"));
        }
        self.revoked_actors.insert(target_actor_id.to_string());
        self.permission_epoch = self.permission_epoch.saturating_add(1);
        self.revision = self.revision.saturating_add(1);
        Ok(())
    }

    fn verify_session(
        sessions: &BTreeMap<String, AuthSession>,
        actor_id: &str,
        session_id: &str,
        session_token: &str,
    ) -> Result<(), &'static str> {
        let Some(sess) = sessions.get(session_id) else {
            return Err("INVALID_SESSION");
        };
        if sess.revoked || sess.player_id != actor_id || !sess.verify_token(M6_CONFLICT_AUTH_SECRET, session_token) {
            return Err("INVALID_SESSION_TOKEN");
        }
        Ok(())
    }

    /// Stage 1 of M6-014 mid-action revocation test: captures a pending request ticket AFTER preview check
    /// while the actor currently holds valid permissions and the target exists.
    pub fn prepare_pending_action(
        &self,
        sessions: &BTreeMap<String, AuthSession>,
        request_id: &str,
        actor_id: &str,
        session_id: &str,
        session_token: &str,
        target_id: &str,
        op: TargetActionOp,
    ) -> Result<PendingActionTicket, ConflictError> {
        Self::verify_session(sessions, actor_id, session_id, session_token)
            .map_err(|c| ConflictError::new(c, "session authentication failed"))?;
        let reg = self.build_registry();
        if !reg.check(actor_id, op.required_capability()) {
            return Err(ConflictError::new("PERMISSION_DENIED", "lacks capability at prepare"));
        }
        if !self.structures.contains_key(target_id) {
            return Err(ConflictError::new("UNKNOWN_TARGET", target_id));
        }
        Ok(PendingActionTicket {
            request_id: request_id.to_string(),
            actor_id: actor_id.to_string(),
            session_id: session_id.to_string(),
            session_token: session_token.to_string(),
            target_id: target_id.to_string(),
            op,
            prepared_perm_epoch: self.permission_epoch,
        })
    }

    /// Stage 2 (commit-time authorization): ALWAYS re-evaluates fresh authoritative permissions at commit!
    /// Never trusts `prepared_perm_epoch`; denied requests return `authorized_state_summary: None` (ZERO leak)
    /// and never mutate world state; summary is strictly scoped to the authorized operation domain.
    pub fn commit_permission_action(
        &mut self,
        sessions: &BTreeMap<String, AuthSession>,
        ticket: &PendingActionTicket,
    ) -> PermissionActionReceipt {
        let deny = |code: &str| PermissionActionReceipt {
            request_id: ticket.request_id.clone(),
            actor_id: ticket.actor_id.clone(),
            target_id: ticket.target_id.clone(),
            op: ticket.op.as_str().to_string(),
            accepted: false,
            denial_code: Some(code.to_string()),
            authorized_state_summary: None,
            committed_revision: 0,
        };

        if let Err(code) = Self::verify_session(sessions, &ticket.actor_id, &ticket.session_id, &ticket.session_token) {
            return deny(code);
        }

        let reg = self.build_registry();
        if !reg.check(&ticket.actor_id, ticket.op.required_capability()) {
            let code = if self.revoked_actors.contains(&ticket.actor_id)
                && self.permission_epoch > ticket.prepared_perm_epoch
            {
                "PERMISSION_REVOKED_BEFORE_COMMIT"
            } else {
                "PERMISSION_DENIED"
            };
            return deny(code);
        }

        let Some(target) = self.structures.get(&ticket.target_id) else {
            return deny("UNKNOWN_TARGET");
        };

        // Legal action commits cleanly with strictly domain-scoped summary
        let summary = match ticket.op {
            TargetActionOp::StorageView
            | TargetActionOp::StorageDeposit
            | TargetActionOp::StorageWithdraw => format!(
                "authorized:{} on {} (storage_ingots={})",
                ticket.op.as_str(),
                ticket.target_id,
                self.storage_items.get("material.iron_ingot").copied().unwrap_or(0)
            ),
            TargetActionOp::MachineView
            | TargetActionOp::MachineOperate
            | TargetActionOp::MachineConfigure => format!(
                "authorized:{} on {} (build={}, hp={}/{})",
                ticket.op.as_str(),
                ticket.target_id,
                target.build_id,
                target.hp,
                target.max_hp
            ),
            TargetActionOp::PlacementBuild | TargetActionOp::PlacementModify => format!(
                "authorized:{} on {} (owner={}, pos_mm={:?})",
                ticket.op.as_str(),
                ticket.target_id,
                target.owner_player_id,
                target.pos_mm
            ),
        };
        self.revision = self.revision.saturating_add(1);
        PermissionActionReceipt {
            request_id: ticket.request_id.clone(),
            actor_id: ticket.actor_id.clone(),
            target_id: ticket.target_id.clone(),
            op: ticket.op.as_str().to_string(),
            accepted: true,
            denial_code: None,
            authorized_state_summary: Some(summary),
            committed_revision: self.revision,
        }
    }

    /// Direct commit-time check helper for the 4x8 role-operation matrix.
    pub fn execute_permission_check(
        &mut self,
        sessions: &BTreeMap<String, AuthSession>,
        request_id: &str,
        actor_id: &str,
        session_id: &str,
        session_token: &str,
        target_id: &str,
        op: TargetActionOp,
    ) -> PermissionActionReceipt {
        let ticket = PendingActionTicket {
            request_id: request_id.to_string(),
            actor_id: actor_id.to_string(),
            session_id: session_id.to_string(),
            session_token: session_token.to_string(),
            target_id: target_id.to_string(),
            op,
            prepared_perm_epoch: self.permission_epoch,
        };
        self.commit_permission_action(sessions, &ticket)
    }

    /// Server-validated controlled damage (M6-017):
    /// Enforces auth, idempotency (length-prefixed fingerprint), combatant permission,
    /// protected-core immutability, overflow-safe integer-mm reach, cooldown, and destroyed-target guard.
    /// Denied receipts strictly return `target_hp_after: 0` and `revision: 0` (zero private-state oracle).
    pub fn submit_damage(
        &mut self,
        sessions: &BTreeMap<String, AuthSession>,
        request_id: &str,
        attacker_id: &str,
        session_id: &str,
        session_token: &str,
        target_id: &str,
        attacker_pos_mm: [i64; 3],
        damage_hp: u64,
        now_ms: u64,
    ) -> DamageReceipt {
        let deny = |code: &str| DamageReceipt {
            request_id: request_id.to_string(),
            attacker_id: attacker_id.to_string(),
            target_id: target_id.to_string(),
            accepted: false,
            replayed_idempotent: false,
            denial_code: Some(code.to_string()),
            damage_applied_hp: 0,
            target_hp_after: 0,
            feedback_badge: "[ATTACK_DENIED]".to_string(),
            revision: 0,
        };

        if let Err(code) = Self::verify_session(sessions, attacker_id, session_id, session_token) {
            return deny(code);
        }

        let fp = damage_fingerprint(attacker_id, target_id, attacker_pos_mm, damage_hp, now_ms);
        if let Some((prior_fp, prior_rec)) = self.processed_damage.get(request_id) {
            if prior_fp == &fp {
                let mut replay = prior_rec.clone();
                replay.replayed_idempotent = true;
                return replay;
            }
            return deny("IDEMPOTENCY_CONFLICT");
        }

        if self.revoked_actors.contains(attacker_id) || !self.conflict_combatants.contains(attacker_id) {
            return deny("ATTACK_NOT_PERMITTED");
        }
        if damage_hp == 0 || damage_hp > MAX_SINGLE_HIT_DAMAGE_HP {
            return deny("INVALID_DAMAGE_AMOUNT");
        }

        let Some(target) = self.structures.get(target_id).cloned() else {
            return deny("UNKNOWN_TARGET");
        };
        if target.is_protected_core {
            return deny("PROTECTED_CORE_IMMUTABLE");
        }
        if target.hp == 0 {
            return deny("TARGET_ALREADY_DESTROYED");
        }
        let max_sq = (COMBAT_REACH_MM as u128) * (COMBAT_REACH_MM as u128);
        if dist_sq_mm(attacker_pos_mm, target.pos_mm) > max_sq {
            return deny("OUT_OF_RANGE");
        }
        if let Some(&last_ms) = self.last_attack_ms_by_actor.get(attacker_id) {
            if (now_ms as u128) < (last_ms as u128) + (ATTACK_COOLDOWN_MS as u128) {
                return deny("ATTACK_ON_COOLDOWN");
            }
        }

        let s = self.structures.get_mut(target_id).unwrap();
        let before = s.hp;
        let applied = damage_hp.min(before);
        s.hp = before - applied;
        let after = s.hp;
        self.last_attack_ms_by_actor.insert(attacker_id.to_string(), now_ms);
        self.revision = self.revision.saturating_add(1);

        let badge = if after == 0 { "[DESTROYED]" } else { "[DAMAGED]" };
        self.feedback_journal.push(ConflictFeedbackEvent {
            tick_ms: now_ms,
            kind: "damage_applied".to_string(),
            non_color_badge: badge.to_string(),
            actor_id: attacker_id.to_string(),
            target_id: target_id.to_string(),
            before_hp: before,
            after_hp: after,
            message: format!(
                "{} dealt {} HP to {} ({} -> {}/{})",
                attacker_id, applied, target_id, before, after, s.max_hp
            ),
        });

        let rec = DamageReceipt {
            request_id: request_id.to_string(),
            attacker_id: attacker_id.to_string(),
            target_id: target_id.to_string(),
            accepted: true,
            replayed_idempotent: false,
            denial_code: None,
            damage_applied_hp: applied,
            target_hp_after: after,
            feedback_badge: badge.to_string(),
            revision: self.revision,
        };
        self.processed_damage.insert(request_id.to_string(), (fp, rec.clone()));
        rec
    }

    /// Server-validated idempotent paid repair (M6-017):
    /// Consumes exact repair material cost ONCE (`2 wood + 1 scrap`), pre-validates checked sink
    /// additions before mutating inventory, never double-charges on replay, and returns `0` HP/revision on denial.
    pub fn submit_repair(
        &mut self,
        sessions: &BTreeMap<String, AuthSession>,
        request_id: &str,
        actor_id: &str,
        session_id: &str,
        session_token: &str,
        target_id: &str,
        actor_pos_mm: [i64; 3],
        now_ms: u64,
    ) -> RepairReceipt {
        let deny = |code: &str| RepairReceipt {
            request_id: request_id.to_string(),
            actor_id: actor_id.to_string(),
            target_id: target_id.to_string(),
            accepted: false,
            replayed_idempotent: false,
            denial_code: Some(code.to_string()),
            hp_restored: 0,
            target_hp_after: 0,
            cost_consumed: BTreeMap::new(),
            feedback_badge: "[REPAIR_DENIED]".to_string(),
            revision: 0,
        };

        if let Err(code) = Self::verify_session(sessions, actor_id, session_id, session_token) {
            return deny(code);
        }

        let fp = repair_fingerprint(actor_id, target_id, actor_pos_mm, now_ms);
        if let Some((prior_fp, prior_rec)) = self.processed_repair.get(request_id) {
            if prior_fp == &fp {
                let mut replay = prior_rec.clone();
                replay.replayed_idempotent = true;
                return replay;
            }
            return deny("IDEMPOTENCY_CONFLICT");
        }

        let reg = self.build_registry();
        if !reg.check(actor_id, Capability::StructureBuild) {
            return deny("PERMISSION_DENIED");
        }
        let Some(target) = self.structures.get(target_id).cloned() else {
            return deny("UNKNOWN_TARGET");
        };
        let max_sq = (REPAIR_REACH_MM as u128) * (REPAIR_REACH_MM as u128);
        if dist_sq_mm(actor_pos_mm, target.pos_mm) > max_sq {
            return deny("OUT_OF_RANGE");
        }
        if target.hp >= target.max_hp {
            return deny("ALREADY_FULL_HP");
        }

        let cost = repair_cost_spec();
        let has_all = cost.iter().all(|(item, &need)| {
            self.player_inventories
                .get(actor_id)
                .and_then(|inv| inv.get(item))
                .copied()
                .unwrap_or(0)
                >= need
        });
        if !has_all {
            return deny("INSUFFICIENT_REPAIR_MATERIALS");
        }

        // Pre-validate checked_add on sink_debits BEFORE mutating inventory (atomic!)
        let mut next_sinks: Vec<(String, u64)> = Vec::with_capacity(cost.len());
        for (item, &need) in &cost {
            let cur_sink = *self.sink_debits.get(item).unwrap_or(&0);
            let Some(sum) = cur_sink.checked_add(need) else {
                return deny("ARITHMETIC_OVERFLOW");
            };
            next_sinks.push((item.clone(), sum));
        }

        let inv = self.player_inventories.entry(actor_id.to_string()).or_default();
        for (item, &need) in &cost {
            let cur = inv[item];
            if cur == need {
                inv.remove(item);
            } else {
                inv.insert(item.clone(), cur - need);
            }
        }
        for (item, next_val) in next_sinks {
            self.sink_debits.insert(item, next_val);
        }

        let s = self.structures.get_mut(target_id).unwrap();
        let before = s.hp;
        let after = (before.saturating_add(REPAIR_AMOUNT_HP)).min(s.max_hp);
        let restored = after - before;
        s.hp = after;
        self.revision = self.revision.saturating_add(1);

        self.feedback_journal.push(ConflictFeedbackEvent {
            tick_ms: now_ms,
            kind: "repair_applied".to_string(),
            non_color_badge: "[REPAIRED]".to_string(),
            actor_id: actor_id.to_string(),
            target_id: target_id.to_string(),
            before_hp: before,
            after_hp: after,
            message: format!(
                "{} repaired {} (+{} HP -> {}/{})",
                actor_id, target_id, restored, after, s.max_hp
            ),
        });

        let rec = RepairReceipt {
            request_id: request_id.to_string(),
            actor_id: actor_id.to_string(),
            target_id: target_id.to_string(),
            accepted: true,
            replayed_idempotent: false,
            denial_code: None,
            hp_restored: restored,
            target_hp_after: after,
            cost_consumed: cost,
            feedback_badge: "[REPAIRED]".to_string(),
            revision: self.revision,
        };
        self.processed_repair.insert(request_id.to_string(), (fp, rec.clone()));
        rec
    }

    pub fn verify_conservation(&self) -> bool {
        let mut live: BTreeMap<String, u128> = BTreeMap::new();
        for (k, &v) in &self.storage_items {
            if v == 0 {
                return false;
            }
            let entry = live.entry(k.clone()).or_insert(0);
            let Some(next) = entry.checked_add(v as u128) else {
                return false;
            };
            *entry = next;
        }
        for inv in self.player_inventories.values() {
            for (k, &v) in inv {
                if v == 0 {
                    return false;
                }
                let entry = live.entry(k.clone()).or_insert(0);
                let Some(next) = entry.checked_add(v as u128) else {
                    return false;
                };
                *entry = next;
            }
        }
        let mut all: BTreeSet<String> = BTreeSet::new();
        all.extend(live.keys().cloned());
        all.extend(self.initial_ledger.keys().cloned());
        all.extend(self.sink_debits.keys().cloned());
        for item in all {
            let live_qty = live.get(&item).copied().unwrap_or(0);
            let sink_qty = *self.sink_debits.get(&item).unwrap_or(&0) as u128;
            let Some(lhs) = live_qty.checked_add(sink_qty) else {
                return false;
            };
            let rhs = *self.initial_ledger.get(&item).unwrap_or(&0) as u128;
            if lhs != rhs {
                return false;
            }
        }
        true
    }

    /// Complete, length-prefixed canonical SHA-256 covering EVERY authoritative field including
    /// all fields of `DamageReceipt` and `RepairReceipt` (zero omitted fields).
    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f012-conflict/1.1");
        h.write_str(&self.schema_version);
        h.write_u64(self.revision);
        h.write_u64(self.permission_epoch);
        h.write_u64(self.roles.len() as u64);
        for (k, v) in &self.roles {
            h.write_str(k);
            h.write_str(v);
        }
        h.write_u64(self.revoked_actors.len() as u64);
        for r in &self.revoked_actors {
            h.write_str(r);
        }
        h.write_u64(self.conflict_combatants.len() as u64);
        for c in &self.conflict_combatants {
            h.write_str(c);
        }
        h.write_u64(self.structures.len() as u64);
        for (k, s) in &self.structures {
            h.write_str(k);
            h.write_str(&s.structure_id);
            h.write_str(&s.build_id);
            h.write_str(&s.owner_player_id);
            h.write_i64(s.pos_mm[0]);
            h.write_i64(s.pos_mm[1]);
            h.write_i64(s.pos_mm[2]);
            h.write_bool(s.is_protected_core);
            h.write_u64(s.hp);
            h.write_u64(s.max_hp);
        }
        h.write_u64(self.storage_items.len() as u64);
        for (k, &v) in &self.storage_items {
            h.write_str(k);
            h.write_u64(v);
        }
        h.write_u64(self.player_inventories.len() as u64);
        for (pid, inv) in &self.player_inventories {
            h.write_str(pid);
            h.write_u64(inv.len() as u64);
            for (k, &v) in inv {
                h.write_str(k);
                h.write_u64(v);
            }
        }
        h.write_u64(self.last_attack_ms_by_actor.len() as u64);
        for (k, &v) in &self.last_attack_ms_by_actor {
            h.write_str(k);
            h.write_u64(v);
        }
        h.write_u64(self.initial_ledger.len() as u64);
        for (k, &v) in &self.initial_ledger {
            h.write_str(k);
            h.write_u64(v);
        }
        h.write_u64(self.sink_debits.len() as u64);
        for (k, &v) in &self.sink_debits {
            h.write_str(k);
            h.write_u64(v);
        }
        h.write_u64(self.processed_damage.len() as u64);
        for (k, (fp, r)) in &self.processed_damage {
            h.write_str(k);
            h.write_str(fp);
            h.write_str(&r.request_id);
            h.write_str(&r.attacker_id);
            h.write_str(&r.target_id);
            h.write_bool(r.accepted);
            h.write_bool(r.replayed_idempotent);
            h.write_bool(r.denial_code.is_some());
            if let Some(ref dc) = r.denial_code {
                h.write_str(dc);
            }
            h.write_u64(r.damage_applied_hp);
            h.write_u64(r.target_hp_after);
            h.write_str(&r.feedback_badge);
            h.write_u64(r.revision);
        }
        h.write_u64(self.processed_repair.len() as u64);
        for (k, (fp, r)) in &self.processed_repair {
            h.write_str(k);
            h.write_str(fp);
            h.write_str(&r.request_id);
            h.write_str(&r.actor_id);
            h.write_str(&r.target_id);
            h.write_bool(r.accepted);
            h.write_bool(r.replayed_idempotent);
            h.write_bool(r.denial_code.is_some());
            if let Some(ref dc) = r.denial_code {
                h.write_str(dc);
            }
            h.write_u64(r.hp_restored);
            h.write_u64(r.target_hp_after);
            h.write_u64(r.cost_consumed.len() as u64);
            for (ck, &cv) in &r.cost_consumed {
                h.write_str(ck);
                h.write_u64(cv);
            }
            h.write_str(&r.feedback_badge);
            h.write_u64(r.revision);
        }
        h.write_u64(self.feedback_journal.len() as u64);
        for ev in &self.feedback_journal {
            h.write_u64(ev.tick_ms);
            h.write_str(&ev.kind);
            h.write_str(&ev.non_color_badge);
            h.write_str(&ev.actor_id);
            h.write_str(&ev.target_id);
            h.write_u64(ev.before_hp);
            h.write_u64(ev.after_hp);
            h.write_str(&ev.message);
        }
        h.finalize_hex()
    }

    pub fn export_verified_snapshot(&self) -> VerifiedConflictSnapshot {
        VerifiedConflictSnapshot {
            schema_version: self.schema_version.clone(),
            world: self.clone(),
            digest_sha256: self.canonical_sha256(),
        }
    }

    pub fn verify_and_load_snapshot(snap: &VerifiedConflictSnapshot) -> Result<Self, ConflictError> {
        if snap.schema_version != M6_CONFLICT_SCHEMA_VERSION
            || snap.world.schema_version != M6_CONFLICT_SCHEMA_VERSION
        {
            return Err(ConflictError::new("UNSUPPORTED_SCHEMA_VERSION", &snap.schema_version));
        }
        if snap.digest_sha256 != snap.world.canonical_sha256() {
            return Err(ConflictError::new("SNAPSHOT_DIGEST_MISMATCH", "digest mismatch"));
        }
        for role_str in snap.world.roles.values() {
            parse_role_strict(role_str)?;
        }
        for (k, s) in &snap.world.structures {
            if k != &s.structure_id || s.max_hp == 0 || s.hp > s.max_hp {
                return Err(ConflictError::new("CORRUPT_STRUCTURE", "identity or HP bound invalid"));
            }
        }
        for (k, (_, r)) in &snap.world.processed_damage {
            if k != &r.request_id {
                return Err(ConflictError::new("CORRUPT_RECEIPT_KEY", "damage key != request_id"));
            }
        }
        for (k, (_, r)) in &snap.world.processed_repair {
            if k != &r.request_id {
                return Err(ConflictError::new("CORRUPT_RECEIPT_KEY", "repair key != request_id"));
            }
        }
        if !snap.world.verify_conservation() {
            return Err(ConflictError::new("CONSERVATION_VIOLATION", "snapshot violates conservation"));
        }
        Ok(snap.world.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue_all_sessions() -> BTreeMap<String, AuthSession> {
        let mut m = BTreeMap::new();
        for pid in ["player_owner", "player_group", "player_visitor", "player_unauth", "player_raider"] {
            let sid = format!("sess-{}", pid);
            let s = AuthSession::issue(M6_CONFLICT_AUTH_SECRET, pid, &sid, 1, 100);
            m.insert(sid, s);
        }
        m
    }

    #[test]
    fn m6_014_role_matrix_and_mid_action_revocation_zero_leak() {
        let mut w = ConflictWorld::seeded_m6_conflict_arena();
        let sessions = issue_all_sessions();
        assert_eq!(
            w.create_custom_subrole_m8_guard("quartermaster").unwrap_err().code,
            "M8_ROLE_HIERARCHY_DISALLOWED_IN_M6"
        );

        // Verify all 4 roles x 8 operations = 32 matrix checks + domain-scoped summary
        let actors = [
            ("player_owner", RoleTier::Owner),
            ("player_group", RoleTier::GroupMember),
            ("player_visitor", RoleTier::Visitor),
            ("player_unauth", RoleTier::Unauthorized),
        ];
        for (pid, tier) in actors {
            let sid = format!("sess-{}", pid);
            let tok = sessions[&sid].token_mac.clone();
            for op in TargetActionOp::all() {
                let expected_allow = match tier {
                    RoleTier::Owner => true,
                    RoleTier::GroupMember => !matches!(op, TargetActionOp::MachineConfigure | TargetActionOp::PlacementModify),
                    RoleTier::Visitor => matches!(op, TargetActionOp::StorageView | TargetActionOp::MachineView),
                    RoleTier::Unauthorized => false,
                };
                let rec = w.execute_permission_check(
                    &sessions,
                    &format!("mat-{}-{}", pid, op.as_str()),
                    pid,
                    &sid,
                    &tok,
                    "workshop.core.01",
                    op,
                );
                assert_eq!(rec.accepted, expected_allow, "mismatch for {} {:?}", pid, op);
                if !rec.accepted {
                    assert!(rec.authorized_state_summary.is_none(), "denied request leaked private state!");
                    assert_eq!(rec.committed_revision, 0, "denied request leaked live revision!");
                } else {
                    let s = rec.authorized_state_summary.as_deref().unwrap();
                    if matches!(op, TargetActionOp::MachineView | TargetActionOp::MachineOperate | TargetActionOp::MachineConfigure | TargetActionOp::PlacementBuild | TargetActionOp::PlacementModify) {
                        assert!(!s.contains("storage_ingots"), "non-storage op leaked storage count!");
                    }
                }
            }
        }

        // Ghost target rejected with zero revision change
        let o_sid = "sess-player_owner";
        let o_tok = sessions[o_sid].token_mac.clone();
        let rev_before_ghost = w.revision;
        assert_eq!(
            w.prepare_pending_action(&sessions, "ghost-p", "player_owner", o_sid, &o_tok, "ghost.99", TargetActionOp::MachineView)
                .unwrap_err()
                .code,
            "UNKNOWN_TARGET"
        );
        let ghost_rec = w.execute_permission_check(&sessions, "ghost-c", "player_owner", o_sid, &o_tok, "ghost.99", TargetActionOp::MachineView);
        assert!(!ghost_rec.accepted && ghost_rec.denial_code.as_deref() == Some("UNKNOWN_TARGET"));
        assert_eq!(w.revision, rev_before_ghost);

        // Unauthenticated / non-owner / owner-self revocation all fail closed
        assert_eq!(
            w.revoke_actor_grant(&sessions, "player_owner", "bad-sess", "bad-tok", "player_group").unwrap_err().code,
            "INVALID_SESSION"
        );
        assert_eq!(
            w.revoke_actor_grant(&sessions, "player_group", "sess-player_group", &sessions["sess-player_group"].token_mac, "player_visitor")
                .unwrap_err()
                .code,
            "PERMISSION_DENIED"
        );
        assert_eq!(
            w.revoke_actor_grant(&sessions, "player_owner", o_sid, &o_tok, "player_owner").unwrap_err().code,
            "CANNOT_REVOKE_OWNER"
        );

        // Mid-action grant revocation while request is in-flight -> full digest unchanged & zero leak!
        let sid_g = "sess-player_group";
        let tok_g = sessions[sid_g].token_mac.clone();
        let ticket = w
            .prepare_pending_action(&sessions, "req-inflight-1", "player_group", sid_g, &tok_g, "workshop.core.01", TargetActionOp::StorageWithdraw)
            .unwrap();
        w.revoke_actor_grant(&sessions, "player_owner", o_sid, &o_tok, "player_group").unwrap();
        let digest_before = w.canonical_sha256();
        let rec = w.commit_permission_action(&sessions, &ticket);
        assert!(!rec.accepted);
        assert_eq!(rec.denial_code.as_deref(), Some("PERMISSION_REVOKED_BEFORE_COMMIT"));
        assert!(rec.authorized_state_summary.is_none());
        assert_eq!(rec.committed_revision, 0);
        assert_eq!(w.canonical_sha256(), digest_before);
    }

    #[test]
    fn m6_017_controlled_damage_protected_core_and_idempotent_paid_repair() {
        let mut w = ConflictWorld::seeded_m6_conflict_arena();
        let sessions = issue_all_sessions();
        let r_sid = "sess-player_raider";
        let r_tok = sessions[r_sid].token_mac.clone();
        let o_sid = "sess-player_owner";
        let o_tok = sessions[o_sid].token_mac.clone();
        let v_sid = "sess-player_visitor";
        let v_tok = sessions[v_sid].token_mac.clone();

        // 0. Unauthenticated & unauthorized probes NEVER leak target HP or live revision!
        let unauth_probe = w.submit_damage(&sessions, "probe-1", "player_raider", "bogus", "bogus", "workshop.core.01", [102_000, 100_000, 10_000], 50, 1_000);
        assert!(!unauth_probe.accepted && unauth_probe.target_hp_after == 0 && unauth_probe.revision == 0);
        let unauth_rep_probe = w.submit_repair(&sessions, "probe-2", "player_owner", "bogus", "bogus", "outpost.obstacle.01", [121_000, 100_000, 10_000], 1_000);
        assert!(!unauth_rep_probe.accepted && unauth_rep_probe.target_hp_after == 0 && unauth_rep_probe.revision == 0);

        // 1. Protected core MUST remain 1000/1000 under every attack attempt!
        let core_att = w.submit_damage(&sessions, "dmg-core-1", "player_raider", r_sid, &r_tok, "workshop.core.01", [102_000, 100_000, 10_000], 50, 1_000);
        assert!(!core_att.accepted);
        assert_eq!(core_att.denial_code.as_deref(), Some("PROTECTED_CORE_IMMUTABLE"));
        assert_eq!(core_att.target_hp_after, 0);
        assert_eq!(w.structures["workshop.core.01"].hp, 1_000);

        // 2. Non-combatant visitor denied ATTACK_NOT_PERMITTED with zero HP leak
        let unauth_att = w.submit_damage(&sessions, "dmg-vis-1", "player_visitor", v_sid, &v_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 40, 1_000);
        assert_eq!(unauth_att.denial_code.as_deref(), Some("ATTACK_NOT_PERMITTED"));
        assert_eq!(unauth_att.target_hp_after, 0);

        // 3. Invalid damage amounts (0 and > 60) rejected
        assert_eq!(
            w.submit_damage(&sessions, "dmg-zero", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 0, 1_000).denial_code.as_deref(),
            Some("INVALID_DAMAGE_AMOUNT")
        );
        assert_eq!(
            w.submit_damage(&sessions, "dmg-hi", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 61, 1_000).denial_code.as_deref(),
            Some("INVALID_DAMAGE_AMOUNT")
        );

        // 4. Out-of-range attacks including extreme i64::MIN / i64::MAX coords (no overflow panic or release wrap!)
        for (rid, pos) in [
            ("dmg-oor-1", [150_000, 100_000, 10_000]),
            ("dmg-oor-min", [i64::MIN, i64::MIN, 10_000]),
            ("dmg-oor-mix", [i64::MAX, i64::MIN, 0]),
        ] {
            let r = w.submit_damage(&sessions, rid, "player_raider", r_sid, &r_tok, "outpost.obstacle.01", pos, 40, 1_000);
            assert!(!r.accepted && r.denial_code.as_deref() == Some("OUT_OF_RANGE"), "failed for {}", rid);
        }
        assert_eq!(w.structures["outpost.obstacle.01"].hp, 200);

        // 5. Legal attack deals 50 HP (200 -> 150); replay same request_id does NOT double-damage!
        let ok_att = w.submit_damage(&sessions, "dmg-ok-1", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [122_000, 100_000, 10_000], 50, 2_000);
        assert!(ok_att.accepted && ok_att.target_hp_after == 150);
        let replay_att = w.submit_damage(&sessions, "dmg-ok-1", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [122_000, 100_000, 10_000], 50, 2_000);
        assert!(replay_att.accepted && replay_att.replayed_idempotent && w.structures["outpost.obstacle.01"].hp == 150);

        // 6. Early attack before 1500 ms cooldown denied ATTACK_ON_COOLDOWN!
        let cd_att = w.submit_damage(&sessions, "dmg-cd-1", "player_raider", r_sid, &r_tok, "outpost.obstacle.01", [122_000, 100_000, 10_000], 30, 3_000);
        assert_eq!(cd_att.denial_code.as_deref(), Some("ATTACK_ON_COOLDOWN"));

        // 7. Repair negative controls: unauthorized, out-of-range (incl. i64::MIN), insufficient materials (zero partial wood debit!)
        let bad_rep = w.submit_repair(&sessions, "rep-vis-1", "player_visitor", v_sid, &v_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_000);
        assert_eq!(bad_rep.denial_code.as_deref(), Some("PERMISSION_DENIED"));
        assert_eq!(bad_rep.target_hp_after, 0);

        let oor_rep = w.submit_repair(&sessions, "rep-oor-min", "player_owner", o_sid, &o_tok, "outpost.obstacle.01", [i64::MIN, i64::MIN, 10_000], 4_000);
        assert_eq!(oor_rep.denial_code.as_deref(), Some("OUT_OF_RANGE"));

        // GroupMember has 4 wood and 0 scrap -> INSUFFICIENT_REPAIR_MATERIALS with zero wood debit!
        let g_sid = "sess-player_group";
        let g_tok = sessions[g_sid].token_mac.clone();
        let insuf_rep = w.submit_repair(&sessions, "rep-insuf", "player_group", g_sid, &g_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_000);
        assert_eq!(insuf_rep.denial_code.as_deref(), Some("INSUFFICIENT_REPAIR_MATERIALS"));
        assert_eq!(w.player_inventories["player_group"]["resource.wood"], 4);

        // 8. Owner paid repair consumes 2 wood + 1 scrap ONCE and restores 150 -> 200!
        let rep1 = w.submit_repair(&sessions, "rep-ok-1", "player_owner", o_sid, &o_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_000);
        assert!(rep1.accepted && !rep1.replayed_idempotent && rep1.target_hp_after == 200);
        assert_eq!(w.player_inventories["player_owner"]["resource.wood"], 8);
        assert_eq!(w.player_inventories["player_owner"]["resource.scrap"], 5);

        // Repeat exact repair request_id -> idempotent replay, ZERO second charge!
        let rep2 = w.submit_repair(&sessions, "rep-ok-1", "player_owner", o_sid, &o_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_000);
        assert!(rep2.accepted && rep2.replayed_idempotent);
        assert_eq!(w.player_inventories["player_owner"]["resource.wood"], 8);
        assert_eq!(w.player_inventories["player_owner"]["resource.scrap"], 5);

        // Already full HP rejected
        let full_rep = w.submit_repair(&sessions, "rep-full", "player_owner", o_sid, &o_tok, "outpost.obstacle.01", [121_000, 100_000, 10_000], 4_100);
        assert_eq!(full_rep.denial_code.as_deref(), Some("ALREADY_FULL_HP"));
        assert!(w.verify_conservation());

        // Snapshot roundtrip & tamper negative controls (covering B-1 receipt fields & structural checks!)
        let snap = w.export_verified_snapshot();
        let loaded = ConflictWorld::verify_and_load_snapshot(&snap).unwrap();
        assert_eq!(w.canonical_sha256(), loaded.canonical_sha256());

        let mut bad_core = snap.clone();
        bad_core.world.structures.get_mut("workshop.core.01").unwrap().is_protected_core = false;
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_core).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");

        let mut bad_rep_cost = snap.clone();
        bad_rep_cost.world.processed_repair.get_mut("rep-ok-1").unwrap().1.cost_consumed.insert("resource.wood".into(), 9999);
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_rep_cost).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");

        let mut bad_rep_actor = snap.clone();
        bad_rep_actor.world.processed_repair.get_mut("rep-ok-1").unwrap().1.actor_id = "forged".into();
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_rep_actor).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");

        let mut bad_dmg_badge = snap.clone();
        bad_dmg_badge.world.processed_damage.get_mut("dmg-ok-1").unwrap().1.feedback_badge = "[FORGED]".into();
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_dmg_badge).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");

        let mut bad_dmg_denial = snap.clone();
        bad_dmg_denial.world.processed_damage.get_mut("dmg-ok-1").unwrap().1.denial_code = Some("FORGED".into());
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_dmg_denial).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");
    }

    #[test]
    fn hardening_delimiter_collision_cooldown_overflow_destroyed_target_and_snapshot_guards() {
        let mut w = ConflictWorld::seeded_m6_conflict_arena();
        w.roles.insert("a|b".into(), "Owner".into());
        w.roles.insert("a".into(), "Owner".into());
        w.conflict_combatants.insert("a|b".into());
        w.conflict_combatants.insert("a".into());
        w.structures.insert("c".into(), ConflictStructure {
            structure_id: "c".into(),
            build_id: "build.obstacle".into(),
            owner_player_id: "player_owner".into(),
            pos_mm: [0, 0, 0],
            is_protected_core: false,
            hp: 100,
            max_hp: 100,
        });
        w.structures.insert("b|c".into(), ConflictStructure {
            structure_id: "b|c".into(),
            build_id: "build.obstacle".into(),
            owner_player_id: "player_owner".into(),
            pos_mm: [0, 0, 0],
            is_protected_core: false,
            hp: 100,
            max_hp: 100,
        });
        w.player_inventories.insert("a|b".into(), BTreeMap::from([("resource.wood".into(), 4u64), ("resource.scrap".into(), 2u64)]));
        w.player_inventories.insert("a".into(), BTreeMap::from([("resource.wood".into(), 4u64), ("resource.scrap".into(), 2u64)]));
        *w.initial_ledger.entry("resource.wood".into()).or_insert(0) += 8;
        *w.initial_ledger.entry("resource.scrap".into()).or_insert(0) += 4;

        let mut sessions = issue_all_sessions();
        sessions.insert("s-ab".into(), AuthSession::issue(M6_CONFLICT_AUTH_SECRET, "a|b", "s-ab", 1, 100));
        sessions.insert("s-a".into(), AuthSession::issue(M6_CONFLICT_AUTH_SECRET, "a", "s-a", 1, 100));
        let tok_ab = sessions["s-ab"].token_mac.clone();
        let tok_a = sessions["s-a"].token_mac.clone();

        // B-3: Delimiter-shifted damage & repair pairs MUST trigger IDEMPOTENCY_CONFLICT!
        let d1 = w.submit_damage(&sessions, "shared-dmg", "a|b", "s-ab", &tok_ab, "c", [0, 0, 0], 50, 1_000);
        assert!(d1.accepted);
        let d2 = w.submit_damage(&sessions, "shared-dmg", "a", "s-a", &tok_a, "b|c", [0, 0, 0], 50, 1_000);
        assert!(!d2.accepted && d2.denial_code.as_deref() == Some("IDEMPOTENCY_CONFLICT"));

        let r1 = w.submit_repair(&sessions, "shared-rep", "a|b", "s-ab", &tok_ab, "c", [0, 0, 0], 2_000);
        assert!(r1.accepted);
        let r2 = w.submit_repair(&sessions, "shared-rep", "a", "s-a", &tok_a, "b|c", [0, 0, 0], 2_000);
        assert!(!r2.accepted && r2.denial_code.as_deref() == Some("IDEMPOTENCY_CONFLICT"));

        // Destroy target "c" completely (100 -> 40 -> 0), then verify TARGET_ALREADY_DESTROYED!
        assert!(w.submit_damage(&sessions, "kill-1", "a|b", "s-ab", &tok_ab, "c", [0, 0, 0], 60, 5_000).accepted);
        assert!(w.submit_damage(&sessions, "kill-2", "a|b", "s-ab", &tok_ab, "c", [0, 0, 0], 60, 7_000).accepted);
        assert_eq!(w.structures["c"].hp, 0);
        let rev_after_kill = w.revision;
        let dead_hit = w.submit_damage(&sessions, "kill-3", "a|b", "s-ab", &tok_ab, "c", [0, 0, 0], 10, 9_000);
        assert!(!dead_hit.accepted && dead_hit.denial_code.as_deref() == Some("TARGET_ALREADY_DESTROYED"));
        assert_eq!(w.revision, rev_after_kill);

        // Cooldown near u64::MAX must NOT saturate/bypass!
        w.last_attack_ms_by_actor.insert("a".into(), u64::MAX - 500);
        let cd_max = w.submit_damage(&sessions, "cd-max", "a", "s-a", &tok_a, "b|c", [0, 0, 0], 10, u64::MAX);
        assert!(!cd_max.accepted && cd_max.denial_code.as_deref() == Some("ATTACK_ON_COOLDOWN"));

        // Revoked combatant denied ATTACK_NOT_PERMITTED
        let o_tok = sessions["sess-player_owner"].token_mac.clone();
        w.revoke_actor_grant(&sessions, "player_owner", "sess-player_owner", &o_tok, "player_raider").unwrap();
        let rev_hit = w.submit_damage(&sessions, "rev-raider", "player_raider", "sess-player_raider", &sessions["sess-player_raider"].token_mac, "b|c", [0, 0, 0], 10, 20_000);
        assert!(!rev_hit.accepted && rev_hit.denial_code.as_deref() == Some("ATTACK_NOT_PERMITTED"));

        // Snapshot structural guards: invalid role, max_hp == 0, receipt key mismatch, schema mismatch, conservation
        let mut bad_role = w.clone();
        bad_role.roles.insert("evil".into(), "SuperAdmin".into());
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_role.export_verified_snapshot()).unwrap_err().code, "INVALID_ROLE_TIER");

        let mut bad_maxhp = w.clone();
        bad_maxhp.structures.get_mut("b|c").unwrap().hp = 0;
        bad_maxhp.structures.get_mut("b|c").unwrap().max_hp = 0;
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_maxhp.export_verified_snapshot()).unwrap_err().code, "CORRUPT_STRUCTURE");

        let mut bad_rkey = w.clone();
        bad_rkey.processed_damage.get_mut("shared-dmg").unwrap().1.request_id = "other".into();
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_rkey.export_verified_snapshot()).unwrap_err().code, "CORRUPT_RECEIPT_KEY");

        let mut bad_schema = w.export_verified_snapshot();
        bad_schema.schema_version = "9.9".into();
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_schema).unwrap_err().code, "UNSUPPORTED_SCHEMA_VERSION");

        let mut bad_cons = w.clone();
        bad_cons.storage_items.insert("material.iron_ingot".into(), 999);
        assert_eq!(ConflictWorld::verify_and_load_snapshot(&bad_cons.export_verified_snapshot()).unwrap_err().code, "CONSERVATION_VIOLATION");
    }
}
