pub mod envelope;
pub mod identity;
pub mod permissions;

use std::collections::HashMap;

use crate::envelope::{
    precheck_envelope, AuthoritativeEnvelopeValidator, CommandEnvelope, CommandReceipt,
    DenialCode, IdempotencyRecord, Operation, PrecheckOutcome,
};
use crate::identity::{hex_digest, AuthSession, ModerationState, PlayerIdentity, Vec3Pos};
use crate::permissions::{Capability, PermissionRegistry, RoleTier};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StructureRecord {
    pub structure_id: String,
    pub archetype: String,
    pub owner_player_id: String,
    pub pos: Vec3Pos,
}

pub struct WorldEnvelopeServer {
    pub secret: String,
    pub tick: u64,
    pub revision: u64,
    pub identities: HashMap<String, PlayerIdentity>,
    pub sessions: HashMap<String, AuthSession>,
    pub perms: PermissionRegistry,
    pub structures: HashMap<String, StructureRecord>,
    pub containers: HashMap<String, HashMap<String, u32>>,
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
            containers: HashMap::new(),
            idempotency: HashMap::new(),
        }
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
        let mut c_keys: Vec<_> = self.containers.keys().cloned().collect();
        c_keys.sort();
        for ck in c_keys {
            hasher.update(ck.as_bytes());
            let inv = &self.containers[&ck];
            let mut i_keys: Vec<_> = inv.keys().cloned().collect();
            i_keys.sort();
            for ik in i_keys {
                hasher.update(ik.as_bytes());
                hasher.update(inv[&ik].to_be_bytes());
            }
        }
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

    pub fn process_command(&mut self, env: CommandEnvelope) -> CommandReceipt {
        let current_digest = self.state_digest();
        let ctx = AuthoritativeEnvelopeValidator {
            secret: &self.secret,
            current_tick: self.tick,
            current_revision: self.revision,
            current_state_digest: &current_digest,
        };
        let payload_digest = match precheck_envelope(
            &ctx,
            &env,
            &self.identities,
            &mut self.sessions,
            &self.perms,
            &self.idempotency,
        ) {
            PrecheckOutcome::ReplayCached(r) | PrecheckOutcome::Denied(r) => return r,
            PrecheckOutcome::ValidatedNew { payload_digest } => payload_digest,
        };

        let pre_rev = self.revision;
        let receipt = match &env.operation {
            Operation::MoveIntent { delta } => {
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
                if *quantity == 0 {
                    return CommandReceipt {
                        request_id: env.request_id,
                        actor_player_id: env.actor_player_id,
                        accepted: false,
                        denial_reason: Some(DenialCode::InvalidQuantity),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest,
                        state_digest: current_digest,
                        durable_committed: false,
                        detail: "zero quantity rejected".to_string(),
                    };
                }
                let Some(inv) = self.containers.get_mut(container_id) else {
                    return CommandReceipt {
                        request_id: env.request_id,
                        actor_player_id: env.actor_player_id,
                        accepted: false,
                        denial_reason: Some(DenialCode::UnknownTargetEntity),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest,
                        state_digest: current_digest,
                        durable_committed: false,
                        detail: "unknown container".to_string(),
                    };
                };
                let avail = inv.get(item_id).copied().unwrap_or(0);
                if avail < *quantity {
                    return CommandReceipt {
                        request_id: env.request_id,
                        actor_player_id: env.actor_player_id,
                        accepted: false,
                        denial_reason: Some(DenialCode::InsufficientStock),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest,
                        state_digest: current_digest,
                        durable_committed: false,
                        detail: format!("insufficient stock: need={quantity} avail={avail}"),
                    };
                }
                inv.insert(item_id.clone(), avail - *quantity);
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
                    detail: format!("took:{quantity}:{item_id}"),
                }
            }
            Operation::DepositItem { container_id, item_id, quantity, .. } => {
                if *quantity == 0 {
                    return CommandReceipt {
                        request_id: env.request_id,
                        actor_player_id: env.actor_player_id,
                        accepted: false,
                        denial_reason: Some(DenialCode::InvalidQuantity),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest,
                        state_digest: current_digest,
                        durable_committed: false,
                        detail: "zero quantity rejected".to_string(),
                    };
                }
                let inv = self.containers.entry(container_id.clone()).or_default();
                let next = inv.get(item_id).copied().unwrap_or(0) + *quantity;
                inv.insert(item_id.clone(), next);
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
                    detail: format!("deposited:{quantity}:{item_id}"),
                }
            }
            Operation::ConfigureMachine { machine_id, recipe_id, .. } => {
                if !self.structures.contains_key(machine_id) {
                    return CommandReceipt {
                        request_id: env.request_id,
                        actor_player_id: env.actor_player_id,
                        accepted: false,
                        denial_reason: Some(DenialCode::UnknownTargetEntity),
                        replayed_idempotent: false,
                        pre_revision: pre_rev,
                        post_revision: pre_rev,
                        payload_digest,
                        state_digest: current_digest,
                        durable_committed: false,
                        detail: format!("unknown machine:{machine_id}"),
                    };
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
                    detail: format!("configured:{machine_id}:{recipe_id}"),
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
                state_digest: current_digest,
                durable_committed: true,
                detail: "reconnect_baseline_sent".to_string(),
            },
        };

        if receipt.accepted {
            self.idempotency.insert(
                (env.actor_player_id, env.request_id),
                IdempotencyRecord {
                    payload_digest,
                    receipt: receipt.clone(),
                },
            );
        }
        let _ = Capability::StructureView; // ensure Capability variant coverage without warnings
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

        // Unauthorized visitor placement denied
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

        // Out-of-range owner placement denied (>6.0m)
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

        // Forged token denied
        let mut forged = mk_env(&s_owner, "req-forge", 1, Operation::MoveIntent { delta: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } });
        forged.session_token = "forged".to_string();
        assert_eq!(srv.process_command(forged).denial_reason, Some(DenialCode::InvalidSessionToken));

        // Stale revision denied
        let r_stale = srv.process_command(mk_env(&s_owner, "req-stale", 99, Operation::MoveIntent { delta: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } }));
        assert_eq!(r_stale.denial_reason, Some(DenialCode::StaleRevision));

        // Revoked session immediate invalidation
        srv.sessions.get_mut("sess-o").unwrap().revoked = true;
        let r_rev = srv.process_command(mk_env(&s_owner, "req-rev", 1, Operation::MoveIntent { delta: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } }));
        assert_eq!(r_rev.denial_reason, Some(DenialCode::SessionRevoked));

        assert_eq!(srv.revision, 1);
        assert!(srv.structures.is_empty());
    }
}
