pub mod envelope;
pub mod identity;
pub mod journal;
pub mod ledger;
pub mod permissions;

use std::collections::HashMap;

use crate::envelope::{
    precheck_envelope, AuthoritativeEnvelopeValidator, CommandEnvelope, CommandReceipt,
    DenialCode, IdempotencyRecord, Operation, PrecheckOutcome,
};
use crate::identity::{hex_digest, AuthSession, ModerationState, PlayerIdentity, Vec3Pos};
use crate::journal::TransactionJournal;
use crate::ledger::TransactionLedger;
use crate::permissions::{Capability, PermissionRegistry, RoleTier};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StructureRecord {
    pub structure_id: String,
    pub archetype: String,
    pub owner_player_id: String,
    pub pos: Vec3Pos,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MachineConfig {
    pub machine_id: String,
    pub recipe_id: String,
    pub updated_by: String,
    pub revision: u64,
}

pub struct WorldEnvelopeServer {
    pub secret: String,
    pub tick: u64,
    pub revision: u64,
    pub identities: HashMap<String, PlayerIdentity>,
    pub sessions: HashMap<String, AuthSession>,
    pub perms: PermissionRegistry,
    pub structures: HashMap<String, StructureRecord>,
    pub machine_configs: HashMap<String, MachineConfig>,
    pub containers: HashMap<String, HashMap<String, u32>>,
    pub ledger: TransactionLedger,
    pub journal: TransactionJournal,
    pub idempotency: HashMap<(String, String), IdempotencyRecord>,
}

impl WorldEnvelopeServer {
    pub fn new(secret: impl Into<String>) -> Self {
        Self {
            secret: secret.into(),
            tick: 1,
            revision: 1,
            identities: HashMap::new(),
            sessions: HashMap::new(),
            perms: PermissionRegistry::default(),
            structures: HashMap::new(),
            machine_configs: HashMap::new(),
            containers: HashMap::new(),
            ledger: TransactionLedger::default(),
            journal: TransactionJournal::new(),
            idempotency: HashMap::new(),
        }
    }

    pub fn seed_container(&mut self, container_id: &str, item_id: &str, qty: u32) {
        self.ledger.seed_container(container_id, item_id, qty);
        let entry = self
            .containers
            .entry(container_id.to_string())
            .or_default()
            .entry(item_id.to_string())
            .or_insert(0);
        *entry += qty;
    }

    pub fn state_digest(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.revision.to_be_bytes());
        let mut s_keys: Vec<_> = self.structures.keys().cloned().collect();
        s_keys.sort();
        for k in s_keys {
            let s = &self.structures[&k];
            hasher.update(s.structure_id.as_bytes());
            hasher.update(s.owner_player_id.as_bytes());
        }
        let mut m_keys: Vec<_> = self.machine_configs.keys().cloned().collect();
        m_keys.sort();
        for k in m_keys {
            let m = &self.machine_configs[&k];
            hasher.update(m.machine_id.as_bytes());
            hasher.update(m.recipe_id.as_bytes());
        }
        hasher.update(self.ledger.ledger_digest().as_bytes());
        hex_digest(hasher.finalize().as_slice())
    }

    pub fn register_player(
        &mut self,
        player_id: &str,
        session_id: &str,
        role: RoleTier,
        pos: Vec3Pos,
        max_rate: u32,
    ) -> AuthSession {
        let identity = PlayerIdentity {
            player_id: player_id.to_string(),
            display_name: player_id.to_string(),
            moderation_state: ModerationState::Active,
            group_ids: vec!["grp_founders".to_string()],
            reconnect_epoch: 1,
            position: pos,
        };
        let session = AuthSession::issue(&self.secret, player_id, session_id, 1, max_rate);
        self.identities.insert(player_id.to_string(), identity);
        self.sessions.insert(session_id.to_string(), session.clone());
        self.perms.set_role(player_id, role);
        session
    }

    pub fn bump_reconnect_session(&mut self, player_id: &str, session_id: &str) -> Option<AuthSession> {
        let id = self.identities.get_mut(player_id)?;
        id.reconnect_epoch += 1;
        let max_rate = self
            .sessions
            .get(session_id)
            .map(|s| s.max_requests_per_window)
            .unwrap_or(20);
        let next = AuthSession::issue(&self.secret, player_id, session_id, id.reconnect_epoch, max_rate);
        self.sessions.insert(session_id.to_string(), next.clone());
        Some(next)
    }

    pub fn process_command(&mut self, env: CommandEnvelope) -> CommandReceipt {
        let pre_digest = self.state_digest();
        if let Some(tp) = env.target_position() {
            if !tp.x.is_finite() || !tp.y.is_finite() || !tp.z.is_finite() {
                let denied = CommandReceipt {
                    request_id: env.request_id.clone(),
                    actor_player_id: env.actor_player_id.clone(),
                    accepted: false,
                    denial_reason: Some(DenialCode::OutOfRange),
                    replayed_idempotent: false,
                    pre_revision: self.revision,
                    post_revision: self.revision,
                    payload_digest: env.canonical_payload_digest(),
                    state_digest: pre_digest.clone(),
                    durable_committed: false,
                    detail: "non-finite target coordinates rejected".to_string(),
                };
                self.journal.append_from_receipt(&denied, &pre_digest, &pre_digest);
                return denied;
            }
        }

        let ctx = AuthoritativeEnvelopeValidator {
            secret: &self.secret,
            current_tick: self.tick,
            current_revision: self.revision,
            current_state_digest: &pre_digest,
        };
        let payload_digest = match precheck_envelope(
            &ctx,
            &env,
            &self.identities,
            &mut self.sessions,
            &self.perms,
            &self.idempotency,
        ) {
            PrecheckOutcome::ReplayCached(r) => return r,
            PrecheckOutcome::Denied(r) => {
                self.journal.append_from_receipt(&r, &pre_digest, &pre_digest);
                return r;
            }
            PrecheckOutcome::ValidatedNew { payload_digest } => payload_digest,
        };

        let pre_rev = self.revision;
        let map_reserve_denial = |err: &str, qty: u32, avail: u32| -> (DenialCode, String) {
            match err {
                "InvalidQuantity" => (DenialCode::InvalidQuantity, "zero quantity rejected".to_string()),
                "UnknownTargetEntity" => (DenialCode::UnknownTargetEntity, "unknown container".to_string()),
                "DuplicateReservation" => (DenialCode::IdempotencyKeyConflict, "duplicate reservation id".to_string()),
                _ => (DenialCode::InsufficientStock, format!("insufficient stock: need={qty} avail={avail}")),
            }
        };

        let receipt = match &env.operation {
            Operation::MoveIntent { delta } => {
                if !delta.x.is_finite() || !delta.y.is_finite() || !delta.z.is_finite() {
                    let denied = CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: false,
                        denial_reason: Some(DenialCode::OutOfRange),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest: payload_digest.clone(),
                        state_digest: pre_digest.clone(),
                        durable_committed: false,
                        detail: "non-finite move delta rejected".to_string(),
                    };
                    self.journal.append_from_receipt(&denied, &pre_digest, &pre_digest);
                    return denied;
                }
                if let Some(p) = self.identities.get_mut(&env.actor_player_id) {
                    p.position.x += delta.x.clamp(-1.0, 1.0);
                    p.position.y += delta.y.clamp(-1.0, 1.0);
                    p.position.z += delta.z.clamp(-1.0, 1.0);
                }
                self.revision += 1;
                CommandReceipt {
                    request_id: env.request_id.clone(),
                    actor_player_id: env.actor_player_id.clone(),
                    accepted: true,
                    denial_reason: None,
                    replayed_idempotent: false,
                    pre_revision: pre_rev,
                    post_revision: self.revision,
                    payload_digest: payload_digest.clone(),
                    state_digest: self.state_digest(),
                    durable_committed: true,
                    detail: "move_applied".to_string(),
                }
            }
            Operation::PlaceStructure { structure_id, archetype, pos } => {
                self.structures.insert(
                    structure_id.clone(),
                    StructureRecord {
                        structure_id: structure_id.clone(),
                        archetype: archetype.clone(),
                        owner_player_id: env.actor_player_id.clone(),
                        pos: *pos,
                    },
                );
                self.revision += 1;
                CommandReceipt {
                    request_id: env.request_id.clone(),
                    actor_player_id: env.actor_player_id.clone(),
                    accepted: true,
                    denial_reason: None,
                    replayed_idempotent: false,
                    pre_revision: pre_rev,
                    post_revision: self.revision,
                    payload_digest: payload_digest.clone(),
                    state_digest: self.state_digest(),
                    durable_committed: true,
                    detail: format!("placed:{structure_id}"),
                }
            }
            Operation::TakeItem { container_id, item_id, quantity, .. } => {
                let res_id = format!("take:{}:{}", env.actor_player_id, env.request_id);
                let avail = self.ledger.available_of(container_id, item_id);
                if let Err(err) = self.ledger.reserve_take(&res_id, &env.actor_player_id, container_id, item_id, *quantity) {
                    let (code, detail) = map_reserve_denial(err, *quantity, avail);
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: false,
                        denial_reason: Some(code),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest: payload_digest.clone(),
                        state_digest: pre_digest.clone(),
                        durable_committed: false,
                        detail,
                    }
                } else if self.ledger.commit_take(&res_id, &env.actor_player_id).is_err() {
                    let _ = self.ledger.rollback_take(&res_id);
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: false,
                        denial_reason: Some(DenialCode::UnknownTargetEntity),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest: payload_digest.clone(),
                        state_digest: pre_digest.clone(),
                        durable_committed: false,
                        detail: "take commit failed and rolled back".to_string(),
                    }
                } else {
                    let new_avail = self.ledger.available_of(container_id, item_id);
                    self.containers
                        .entry(container_id.clone())
                        .or_default()
                        .insert(item_id.clone(), new_avail);
                    self.revision += 1;
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: true,
                        denial_reason: None,
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: self.revision,
                        payload_digest: payload_digest.clone(),
                        state_digest: self.state_digest(),
                        durable_committed: true,
                        detail: format!("took:{quantity}:{item_id}:rem={new_avail}"),
                    }
                }
            }
            Operation::DepositItem { container_id, item_id, quantity, .. } => {
                let res_id = format!("dep:{}:{}", env.actor_player_id, env.request_id);
                let held = self.ledger.player_holding_of(&env.actor_player_id, item_id);
                if let Err(err) = self.ledger.reserve_deposit(&res_id, &env.actor_player_id, container_id, item_id, *quantity) {
                    let (code, detail) = map_reserve_denial(err, *quantity, held);
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: false,
                        denial_reason: Some(code),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest: payload_digest.clone(),
                        state_digest: pre_digest.clone(),
                        durable_committed: false,
                        detail,
                    }
                } else if self.ledger.commit_deposit(&res_id).is_err() {
                    let _ = self.ledger.rollback_deposit(&res_id);
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: false,
                        denial_reason: Some(DenialCode::UnknownTargetEntity),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest: payload_digest.clone(),
                        state_digest: pre_digest.clone(),
                        durable_committed: false,
                        detail: "deposit commit failed and rolled back".to_string(),
                    }
                } else {
                    let new_avail = self.ledger.available_of(container_id, item_id);
                    self.containers
                        .entry(container_id.clone())
                        .or_default()
                        .insert(item_id.clone(), new_avail);
                    self.revision += 1;
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: true,
                        denial_reason: None,
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: self.revision,
                        payload_digest: payload_digest.clone(),
                        state_digest: self.state_digest(),
                        durable_committed: true,
                        detail: format!("deposited:{quantity}:{item_id}:avail={new_avail}"),
                    }
                }
            }
            Operation::ConfigureMachine { machine_id, recipe_id, .. } => {
                if !self.structures.contains_key(machine_id) {
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: false,
                        denial_reason: Some(DenialCode::UnknownTargetEntity),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest: payload_digest.clone(),
                        state_digest: pre_digest.clone(),
                        durable_committed: false,
                        detail: format!("unknown machine:{machine_id}"),
                    }
                } else {
                    self.revision += 1;
                    self.machine_configs.insert(
                        machine_id.clone(),
                        MachineConfig {
                            machine_id: machine_id.clone(),
                            recipe_id: recipe_id.clone(),
                            updated_by: env.actor_player_id.clone(),
                            revision: self.revision,
                        },
                    );
                    CommandReceipt {
                        request_id: env.request_id.clone(),
                        actor_player_id: env.actor_player_id.clone(),
                        accepted: true,
                        denial_reason: None,
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: self.revision,
                        payload_digest: payload_digest.clone(),
                        state_digest: self.state_digest(),
                        durable_committed: true,
                        detail: format!("configured:{machine_id}:{recipe_id}"),
                    }
                }
            }
            Operation::ReconnectSync { client_known_revision } => CommandReceipt {
                request_id: env.request_id.clone(),
                actor_player_id: env.actor_player_id.clone(),
                accepted: true,
                denial_reason: None,
                replayed_idempotent: false,
                pre_revision: *client_known_revision,
                post_revision: self.revision,
                payload_digest: payload_digest.clone(),
                state_digest: pre_digest.clone(),
                durable_committed: true,
                detail: "reconnect_baseline_sent".to_string(),
            },
        };

        let post_digest = receipt.state_digest.clone();
        self.journal.append_from_receipt(&receipt, &pre_digest, &post_digest);
        if receipt.accepted {
            self.idempotency.insert(
                (env.actor_player_id, env.request_id),
                IdempotencyRecord {
                    payload_digest,
                    receipt: receipt.clone(),
                },
            );
        }
        let _ = Capability::StructureView;
        receipt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_env(s: &AuthSession, req_id: &str, rev: u64, op: Operation) -> CommandEnvelope {
        CommandEnvelope {
            schema_version: 1,
            actor_player_id: s.player_id.clone(),
            session_id: s.session_id.clone(),
            session_token: s.token_mac.clone(),
            request_id: req_id.to_string(),
            reconnect_epoch: s.reconnect_epoch,
            expected_revision: rev,
            payload_bytes: 128,
            operation: op,
        }
    }

    #[test]
    fn duplicate_same_payload_replays_exact_receipt() {
        let mut srv = WorldEnvelopeServer::new("wf-m2-secret");
        let s1 = srv.register_player("p1", "sess-1", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 20);
        let op = Operation::PlaceStructure {
            structure_id: "smelter-1".to_string(),
            archetype: "machine_smelter".to_string(),
            pos: Vec3Pos { x: 1.0, y: 0.0, z: 1.0 },
        };
        let r1 = srv.process_command(mk_env(&s1, "req-1", 1, op.clone()));
        assert!(r1.accepted && !r1.replayed_idempotent && r1.post_revision == 2);

        let r2 = srv.process_command(mk_env(&s1, "req-1", 1, op));
        assert!(r2.accepted && r2.replayed_idempotent);
        assert_eq!(r1.post_revision, r2.post_revision);
        assert_eq!(r1.state_digest, r2.state_digest);
        assert_eq!(srv.revision, 2);
        assert!(srv.journal.verify_chain());
    }

    #[test]
    fn reused_id_changed_payload_denies_without_mutation() {
        let mut srv = WorldEnvelopeServer::new("wf-m2-secret");
        let s1 = srv.register_player("p1", "sess-1", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 20);
        let r1 = srv.process_command(mk_env(
            &s1,
            "req-1",
            1,
            Operation::PlaceStructure {
                structure_id: "smelter-1".to_string(),
                archetype: "machine_smelter".to_string(),
                pos: Vec3Pos { x: 1.0, y: 0.0, z: 1.0 },
            },
        ));
        assert!(r1.accepted);

        let r_bad = srv.process_command(mk_env(
            &s1,
            "req-1",
            1,
            Operation::PlaceStructure {
                structure_id: "smelter-2".to_string(),
                archetype: "machine_smelter".to_string(),
                pos: Vec3Pos { x: 2.0, y: 0.0, z: 2.0 },
            },
        ));
        assert!(!r_bad.accepted);
        assert_eq!(r_bad.denial_reason, Some(DenialCode::IdempotencyKeyConflict));
        assert_eq!(srv.structures.len(), 1);
    }

    #[test]
    fn revoked_visitor_range_revision_and_forged_token_zero_mutation() {
        let mut srv = WorldEnvelopeServer::new("wf-m2-secret");
        let s_owner = srv.register_player("owner", "sess-o", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 20);
        let s_vis = srv.register_player("visitor", "sess-v", RoleTier::Visitor, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 20);

        let r_vis = srv.process_command(mk_env(
            &s_vis,
            "req-v1",
            1,
            Operation::PlaceStructure {
                structure_id: "illegal".to_string(),
                archetype: "bay".to_string(),
                pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 },
            },
        ));
        assert_eq!(r_vis.denial_reason, Some(DenialCode::PermissionDenied));

        let r_far = srv.process_command(mk_env(
            &s_owner,
            "req-o-far",
            1,
            Operation::PlaceStructure {
                structure_id: "far".to_string(),
                archetype: "bay".to_string(),
                pos: Vec3Pos { x: 25.0, y: 0.0, z: 0.0 },
            },
        ));
        assert_eq!(r_far.denial_reason, Some(DenialCode::OutOfRange));

        let mut forged = mk_env(&s_owner, "req-forge", 1, Operation::MoveIntent { delta: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } });
        forged.session_token = "forged".to_string();
        assert_eq!(srv.process_command(forged).denial_reason, Some(DenialCode::InvalidSessionToken));

        let r_stale = srv.process_command(mk_env(&s_owner, "req-stale", 99, Operation::MoveIntent { delta: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } }));
        assert_eq!(r_stale.denial_reason, Some(DenialCode::StaleRevision));

        srv.sessions.get_mut("sess-o").unwrap().revoked = true;
        let r_rev = srv.process_command(mk_env(&s_owner, "req-rev", 1, Operation::MoveIntent { delta: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } }));
        assert_eq!(r_rev.denial_reason, Some(DenialCode::SessionRevoked));

        assert_eq!(srv.revision, 1);
        assert!(srv.structures.is_empty());
    }

    #[test]
    fn competing_seven_plus_seven_on_stock_ten_and_overdeposit_denial() {
        let mut srv = WorldEnvelopeServer::new("wf-m2-secret");
        let mut s1 = srv.register_player("p1", "sess-1", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 50);
        let s2 = srv.register_player("p2", "sess-2", RoleTier::GroupMember, Vec3Pos { x: 1.0, y: 0.0, z: 0.0 }, 50);
        srv.seed_container("chest_1", "iron_ore", 10);

        let take1 = Operation::TakeItem {
            container_id: "chest_1".to_string(),
            item_id: "iron_ore".to_string(),
            quantity: 7,
            target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
        };
        let r1 = srv.process_command(mk_env(&s1, "p1_take", 1, take1.clone()));
        assert!(r1.accepted && r1.durable_committed && r1.post_revision == 2);

        let r2 = srv.process_command(mk_env(&s2, "p2_take", 2, take1.clone()));
        assert!(!r2.accepted && !r2.durable_committed);
        assert_eq!(r2.denial_reason, Some(DenialCode::InsufficientStock));
        assert_eq!(srv.ledger.available_of("chest_1", "iron_ore"), 3);
        assert!(srv.ledger.assert_conserved("iron_ore"));

        // Player 2 holds 0 iron_ore -> DepositItem 5 MUST deny with InsufficientStock and 0 stock minting!
        let r_overdep = srv.process_command(mk_env(
            &s2,
            "p2_overdep",
            2,
            Operation::DepositItem {
                container_id: "chest_1".to_string(),
                item_id: "iron_ore".to_string(),
                quantity: 5,
                target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
            },
        ));
        assert!(!r_overdep.accepted);
        assert_eq!(r_overdep.denial_reason, Some(DenialCode::InsufficientStock));
        assert_eq!(srv.ledger.available_of("chest_1", "iron_ore"), 3);
        assert_eq!(srv.ledger.initial_totals.get("iron_ore").copied(), Some(10));
        assert!(srv.ledger.assert_conserved("iron_ore"));

        // Unknown container deposit denied with UnknownTargetEntity and zero mutation
        let r_unk = srv.process_command(mk_env(
            &s1,
            "p1_unk_dep",
            2,
            Operation::DepositItem {
                container_id: "ghost_chest".to_string(),
                item_id: "iron_ore".to_string(),
                quantity: 1,
                target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
            },
        ));
        assert_eq!(r_unk.denial_reason, Some(DenialCode::UnknownTargetEntity));
        assert!(srv.ledger.assert_conserved("iron_ore"));

        s1 = srv.bump_reconnect_session("p1", "sess-1").unwrap();
        let mut r_sync = mk_env(&s1, "p1_sync", 2, Operation::ReconnectSync { client_known_revision: 1 });
        r_sync.expected_revision = 2;
        assert_eq!(srv.process_command(r_sync).post_revision, 2);

        let r1_dup = srv.process_command(mk_env(&s1, "p1_take", 1, take1));
        assert!(r1_dup.accepted && r1_dup.replayed_idempotent);
        assert_eq!(srv.ledger.available_of("chest_1", "iron_ore"), 3);
        assert!(srv.ledger.assert_conserved("iron_ore"));
        assert!(srv.journal.verify_chain());
    }

    #[test]
    fn ledger_rollback_take_deposit_and_duplicate_reservation_guards() {
        let mut ledger = TransactionLedger::default();
        ledger.seed_container("box_a", "steel", 12);

        ledger.reserve_take("r_take", "p1", "box_a", "steel", 5).unwrap();
        assert_eq!(ledger.available_of("box_a", "steel"), 7);
        assert_eq!(ledger.reserve_take("r_take", "p1", "box_a", "steel", 1), Err("DuplicateReservation"));
        assert!(ledger.assert_conserved("steel"));

        assert!(ledger.rollback_take("r_take"));
        assert_eq!(ledger.available_of("box_a", "steel"), 12);
        assert!(ledger.assert_conserved("steel"));

        ledger.reserve_take("r_take_ok", "p1", "box_a", "steel", 4).unwrap();
        ledger.commit_take("r_take_ok", "p1").unwrap();
        assert_eq!(ledger.player_holding_of("p1", "steel"), 4);

        ledger.reserve_deposit("r_dep", "p1", "box_a", "steel", 3).unwrap();
        assert_eq!(ledger.player_holding_of("p1", "steel"), 1);
        assert!(ledger.rollback_deposit("r_dep"));
        assert_eq!(ledger.player_holding_of("p1", "steel"), 4);
        assert!(ledger.assert_conserved("steel"));
    }

    #[test]
    fn extended_envelope_denials_and_200_op_unclamped_fuzz_conserve_stock() {
        let mut srv = WorldEnvelopeServer::new("wf-m2-secret");
        let mut s1 = srv.register_player("p1", "sess-1", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 5);
        srv.register_player("p_susp", "sess-susp", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 5);
        srv.identities.get_mut("p_susp").unwrap().moderation_state = ModerationState::Suspended;

        let mut bad_ver = mk_env(&s1, "bad_v", 1, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } });
        bad_ver.schema_version = 99;
        assert_eq!(srv.process_command(bad_ver).denial_reason, Some(DenialCode::UnsupportedSchemaVersion));

        let mut big = mk_env(&s1, "big", 1, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } });
        big.payload_bytes = 8192;
        assert_eq!(srv.process_command(big).denial_reason, Some(DenialCode::PayloadTooLarge));

        let susp_sess = srv.sessions["sess-susp"].clone();
        assert_eq!(srv.process_command(mk_env(&susp_sess, "susp", 1, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } })).denial_reason, Some(DenialCode::PlayerSuspended));

        for i in 0..5 {
            let r = srv.process_command(mk_env(&s1, &format!("rate_{i}"), srv.revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.0, y: 0.0, z: 0.0 } }));
            assert!(r.accepted);
        }
        assert_eq!(srv.process_command(mk_env(&s1, "rate_over", srv.revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.0, y: 0.0, z: 0.0 } })).denial_reason, Some(DenialCode::RateLimitExceeded));

        srv.tick += 100;
        assert!(srv.process_command(mk_env(&s1, "place_sm", srv.revision, Operation::PlaceStructure {
            structure_id: "sm_1".to_string(),
            archetype: "machine_smelter".to_string(),
            pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 },
        })).accepted);
        assert!(srv.process_command(mk_env(&s1, "cfg_sm", srv.revision, Operation::ConfigureMachine {
            machine_id: "sm_1".to_string(),
            recipe_id: "smelt_iron".to_string(),
            target_pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 },
        })).accepted);

        srv.perms.revoke_actor("p1");
        assert_eq!(srv.process_command(mk_env(&s1, "rev_actor", srv.revision, Operation::ConfigureMachine {
            machine_id: "sm_1".to_string(),
            recipe_id: "x".to_string(),
            target_pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 },
        })).denial_reason, Some(DenialCode::PermissionDenied));

        // Re-grant and run 200-op UNCLAMPED deterministic LCG fuzz take/deposit (invalid ops fail naturally via InsufficientStock)
        srv.perms.set_role("p1", RoleTier::Owner);
        srv.seed_container("vault", "copper_ingot", 100);
        let mut seed: u64 = 0x5EED_2026;
        for step in 0..200u64 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            srv.tick += 10;
            let qty = ((seed >> 32) % 15) as u32 + 1;
            let op = if (seed & 1) == 0 {
                Operation::TakeItem {
                    container_id: "vault".to_string(),
                    item_id: "copper_ingot".to_string(),
                    quantity: qty,
                    target_pos: Vec3Pos { x: 0.0, y: 0.0, z: 0.0 },
                }
            } else {
                Operation::DepositItem {
                    container_id: "vault".to_string(),
                    item_id: "copper_ingot".to_string(),
                    quantity: qty,
                    target_pos: Vec3Pos { x: 0.0, y: 0.0, z: 0.0 },
                }
            };
            let _ = srv.process_command(mk_env(&s1, &format!("fuzz_{step}"), srv.revision, op));
            assert_eq!(srv.ledger.initial_totals.get("copper_ingot").copied(), Some(100));
            assert!(srv.ledger.assert_conserved("copper_ingot"), "conservation failed at step {step}");
        }

        let s_old = s1.clone();
        s1 = srv.bump_reconnect_session("p1", "sess-1").unwrap();
        let mut stale_ep = mk_env(&s1, "old_ep", srv.revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.0, y: 0.0, z: 0.0 } });
        stale_ep.reconnect_epoch = s_old.reconnect_epoch;
        assert_eq!(srv.process_command(stale_ep).denial_reason, Some(DenialCode::StaleReconnectEpoch));

        // Verify TransactionJournal::verify_chain detects tampering on detail/denial/durable_committed
        let mut forged_journal = srv.journal.clone();
        forged_journal.entries[0].detail = "forged".to_string();
        assert!(!forged_journal.verify_chain());

        let mut unjournaled = srv.journal.clone();
        if let Some(acc) = unjournaled.entries.iter_mut().find(|e| e.accepted) {
            acc.durable_committed = false;
        }
        assert!(!unjournaled.verify_chain());
        assert!(srv.journal.verify_chain());
    }
}
