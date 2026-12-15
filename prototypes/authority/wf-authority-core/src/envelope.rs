use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::identity::{hex_digest, AuthSession, ModerationState, PlayerIdentity, Vec3Pos};
use crate::permissions::{Capability, PermissionRegistry};

pub const SUPPORTED_ENVELOPE_VERSION: u32 = 1;
pub const MAX_PAYLOAD_BYTES: usize = 4096;
pub const MAX_INTERACTION_RANGE_M: f32 = 6.0;
pub const RATE_WINDOW_TICKS: u64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DenialCode {
    UnsupportedSchemaVersion,
    PayloadTooLarge,
    UnknownPlayerOrSession,
    InvalidSessionToken,
    SessionRevoked,
    PlayerSuspended,
    RateLimitExceeded,
    StaleReconnectEpoch,
    IdempotencyKeyConflict,
    OutOfRange,
    PermissionDenied,
    StaleRevision,
    InsufficientStock,
    InvalidQuantity,
    UnknownTargetEntity,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Operation {
    MoveIntent {
        delta: Vec3Pos,
    },
    TakeItem {
        container_id: String,
        item_id: String,
        quantity: u32,
        target_pos: Vec3Pos,
    },
    DepositItem {
        container_id: String,
        item_id: String,
        quantity: u32,
        target_pos: Vec3Pos,
    },
    PlaceStructure {
        structure_id: String,
        archetype: String,
        pos: Vec3Pos,
    },
    ConfigureMachine {
        machine_id: String,
        recipe_id: String,
        target_pos: Vec3Pos,
    },
    ReconnectSync {
        client_known_revision: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandEnvelope {
    pub schema_version: u32,
    pub actor_player_id: String,
    pub session_id: String,
    pub session_token: String,
    pub request_id: String,
    pub reconnect_epoch: u64,
    pub expected_revision: u64,
    pub payload_bytes: usize,
    pub operation: Operation,
}

impl CommandEnvelope {
    pub fn canonical_payload_digest(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.schema_version.to_be_bytes());
        hasher.update(self.actor_player_id.as_bytes());
        hasher.update(b"|");
        hasher.update(self.expected_revision.to_be_bytes());
        hasher.update(b"|");
        let serialized_op = serde_json::to_vec(&self.operation).unwrap_or_default();
        hasher.update(&serialized_op);
        hex_digest(hasher.finalize().as_slice())
    }

    pub fn required_capability(&self) -> Option<Capability> {
        match &self.operation {
            Operation::MoveIntent { .. } | Operation::ReconnectSync { .. } => None,
            Operation::TakeItem { .. } => Some(Capability::InventoryWithdraw),
            Operation::DepositItem { .. } => Some(Capability::InventoryDeposit),
            Operation::PlaceStructure { .. } => Some(Capability::StructureBuild),
            Operation::ConfigureMachine { .. } => Some(Capability::MachineConfigure),
        }
    }

    pub fn target_position(&self) -> Option<Vec3Pos> {
        match &self.operation {
            Operation::TakeItem { target_pos, .. }
            | Operation::DepositItem { target_pos, .. }
            | Operation::ConfigureMachine { target_pos, .. } => Some(*target_pos),
            Operation::PlaceStructure { pos, .. } => Some(*pos),
            Operation::MoveIntent { .. } | Operation::ReconnectSync { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandReceipt {
    pub request_id: String,
    pub actor_player_id: String,
    pub accepted: bool,
    pub denial_reason: Option<DenialCode>,
    pub replayed_idempotent: bool,
    pub pre_revision: u64,
    pub post_revision: u64,
    pub payload_digest: String,
    pub state_digest: String,
    pub durable_committed: bool,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct IdempotencyRecord {
    pub payload_digest: String,
    pub receipt: CommandReceipt,
}

pub struct AuthoritativeEnvelopeValidator<'a> {
    pub secret: &'a str,
    pub current_tick: u64,
    pub current_revision: u64,
    pub current_state_digest: &'a str,
}

pub enum PrecheckOutcome {
    ReplayCached(CommandReceipt),
    ValidatedNew { payload_digest: String },
    Denied(CommandReceipt),
}

pub fn precheck_envelope(
    ctx: &AuthoritativeEnvelopeValidator<'_>,
    env: &CommandEnvelope,
    identities: &std::collections::HashMap<String, PlayerIdentity>,
    sessions: &mut std::collections::HashMap<String, AuthSession>,
    perms: &PermissionRegistry,
    idempotency_cache: &std::collections::HashMap<(String, String), IdempotencyRecord>,
) -> PrecheckOutcome {
    let digest = env.canonical_payload_digest();
    let deny = |code: DenialCode, msg: &str| -> PrecheckOutcome {
        PrecheckOutcome::Denied(CommandReceipt {
            request_id: env.request_id.clone(),
            actor_player_id: env.actor_player_id.clone(),
            accepted: false,
            denial_reason: Some(code),
            replayed_idempotent: false,
            pre_revision: ctx.current_revision,
            post_revision: ctx.current_revision,
            payload_digest: digest.clone(),
            state_digest: ctx.current_state_digest.to_string(),
            durable_committed: false,
            detail: msg.to_string(),
        })
    };

    if env.schema_version != SUPPORTED_ENVELOPE_VERSION {
        return deny(DenialCode::UnsupportedSchemaVersion, "unsupported envelope schema_version");
    }
    if env.payload_bytes > MAX_PAYLOAD_BYTES {
        return deny(DenialCode::PayloadTooLarge, "payload exceeds 4096 byte bound");
    }

    let Some(identity) = identities.get(&env.actor_player_id) else {
        return deny(DenialCode::UnknownPlayerOrSession, "unknown actor_player_id");
    };
    if identity.moderation_state == ModerationState::Suspended {
        return deny(DenialCode::PlayerSuspended, "player suspended");
    }

    let Some(session) = sessions.get_mut(&env.session_id) else {
        return deny(DenialCode::UnknownPlayerOrSession, "unknown session_id");
    };
    if session.player_id != env.actor_player_id {
        return deny(DenialCode::InvalidSessionToken, "session belongs to another player");
    }
    if session.revoked {
        return deny(DenialCode::SessionRevoked, "session revoked");
    }
    if !session.verify_token(ctx.secret, &env.session_token) {
        return deny(DenialCode::InvalidSessionToken, "invalid session token");
    }
    if env.reconnect_epoch != session.reconnect_epoch {
        return deny(DenialCode::StaleReconnectEpoch, "stale reconnect_epoch");
    }
    if !session.check_and_increment_rate(ctx.current_tick, RATE_WINDOW_TICKS) {
        return deny(DenialCode::RateLimitExceeded, "rate limit exceeded");
    }

    // Check idempotency namespace (actor_player_id, request_id) before revision mutation checks
    if let Some(prev) = idempotency_cache.get(&(env.actor_player_id.clone(), env.request_id.clone())) {
        if prev.payload_digest == digest {
            let mut cached = prev.receipt.clone();
            cached.replayed_idempotent = true;
            return PrecheckOutcome::ReplayCached(cached);
        }
        return deny(
            DenialCode::IdempotencyKeyConflict,
            "request_id reused with different payload digest",
        );
    }

    if let Some(cap) = env.required_capability() {
        if !perms.check(&env.actor_player_id, cap) {
            return deny(DenialCode::PermissionDenied, "permission denied for operation");
        }
    }

    if let Some(target_pos) = env.target_position() {
        if identity.position.distance_to(target_pos) > MAX_INTERACTION_RANGE_M {
            return deny(DenialCode::OutOfRange, "target outside 6.0m server range");
        }
    }

    if !matches!(env.operation, Operation::ReconnectSync { .. }) && env.expected_revision != ctx.current_revision {
        return deny(DenialCode::StaleRevision, "expected_revision mismatch");
    }

    PrecheckOutcome::ValidatedNew { payload_digest: digest }
}
