use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::identity::{compute_session_token, constant_time_eq, AuthSession};
use wf_world_core::{global_height_mm, FP_EXTENT_M, GENERATOR_VERSION};

pub const CHARACTER_ID: &str = "character.frontier_worker";
pub const CHARACTER_HEIGHT_MM: i64 = 1_750;
pub const HEALTH_MAX: u32 = 100;
pub const STAMINA_MAX_MILLI: i64 = 100_000;
pub const WALK_MM_PER_SEC: i64 = 3_500;
pub const SPRINT_MM_PER_SEC: i64 = 6_000;
pub const SPRINT_DRAIN_MILLI_PER_SEC: i64 = 12_000;
pub const STAMINA_REGEN_MILLI_PER_SEC: i64 = 15_000;
pub const RECOVERY_DELAY_MS: u64 = 2_000;
pub const INTERACTION_RANGE_MM: i64 = 3_000;
pub const INVENTORY_SLOTS_MAX: u32 = 24;
pub const HOTBAR_SLOTS_MAX: u32 = 8;
pub const JUMP_IMPULSE_MM_PER_SEC: i64 = 4_800;
pub const GRAVITY_MM_PER_SEC2: i64 = 9_800;
pub const JUMP_STAMINA_COST_MILLI: i64 = 8_000;
pub const TICK_HZ: u64 = 30;
pub const WORLD_EXTENT_MM: i64 = (FP_EXTENT_M as i64) * 1_000;
pub const MAX_STEP_TOLERANCE_MM: i64 = 4;

pub const ALLOWED_APPEARANCE_VARIANTS: &[&str] = &[
    "appearance.frontier_a",
    "appearance.frontier_b",
    "appearance.frontier_c",
];

pub const M6_ACTIVE_CLIPS: &[&str] = &[
    "idle",
    "walk",
    "run",
    "sprint",
    "jump",
    "fall",
    "land",
    "interact",
    "gather",
    "repair",
    "carry",
    "use_tool",
    "equip",
    "hurt",
    "death",
    "respawn",
];

pub const M7_DISALLOWED_CLIPS: &[&str] = &["sit_driver", "exit_vehicle"];

/// Deterministic 30 Hz step duration in milliseconds (33, 33, 34 repeating = exact 1000 ms per 30 ticks).
pub fn tick_dt_ms(tick: u64) -> u64 {
    if tick % 3 == 2 {
        34
    } else {
        33
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosMm {
    pub x_mm: i64,
    pub y_mm: i64,
    pub z_mm: i64,
}

impl PosMm {
    pub fn dist_sq_mm(self, other: Self) -> i128 {
        let dx = (self.x_mm - other.x_mm) as i128;
        let dy = (self.y_mm - other.y_mm) as i128;
        let dz = (self.z_mm - other.z_mm) as i128;
        dx * dx + dy * dy + dz * dz
    }

    pub fn horiz_dist_sq_mm(self, other: Self) -> i128 {
        let dx = (self.x_mm - other.x_mm) as i128;
        let dy = (self.y_mm - other.y_mm) as i128;
        dx * dx + dy * dy
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MovementDenial {
    UnauthorizedSession,
    SessionDisconnected,
    InvalidTickOrder,
    SpeedExceedsEnvelope {
        claimed_horiz_mm: i64,
        max_allowed_mm: i64,
    },
    AirJumpDenied,
    StaminaExhaustedForSprint,
    OutOfWorldBounds,
    VeteranStatBypassRejected,
    CosmeticAdvantageRejected,
    InvalidCapacityRejected,
    DisallowedEarlyFeatureRejected(String),
    ClientPredictionCannotGrantInventory,
    DuplicateSequenceConflict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveInputCommand {
    pub seq: u64,
    pub request_id: String,
    pub player_id: String,
    pub session_id: String,
    pub session_token: String,
    pub dx_mm: i64,
    pub dy_mm: i64,
    pub sprint: bool,
    pub jump: bool,
    pub claimed_veteran_speed_bonus_bps: u32,
    pub claimed_cosmetic_bonus_bps: u32,
    pub claimed_inventory_slots: Option<u32>,
    pub claimed_hotbar_slots: Option<u32>,
    pub claimed_early_feature: Option<String>,
    pub claimed_inventory_grant: Option<(String, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterState {
    pub player_id: String,
    pub appearance_variant: String,
    pub pos_mm: PosMm,
    pub vz_mm_per_sec: i64,
    pub grounded: bool,
    pub health: u32,
    pub stamina_milli: i64,
    pub recovery_cooldown_ms: u64,
    pub inventory_slots: u32,
    pub hotbar_slots: u32,
    pub last_confirmed_seq: u64,
    pub active_clip: String,
    pub connected: bool,
    pub reconnect_epoch: u64,
    pub tick: u64,
}

impl CharacterState {
    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f001-character-state/1.0");
        h.write_str(&self.player_id);
        h.write_str(&self.appearance_variant);
        h.write_i64(self.pos_mm.x_mm);
        h.write_i64(self.pos_mm.y_mm);
        h.write_i64(self.pos_mm.z_mm);
        h.write_i64(self.vz_mm_per_sec);
        h.write_bool(self.grounded);
        h.write_u64(self.health as u64);
        h.write_i64(self.stamina_milli);
        h.write_u64(self.recovery_cooldown_ms);
        h.write_u64(self.inventory_slots as u64);
        h.write_u64(self.hotbar_slots as u64);
        h.write_u64(self.last_confirmed_seq);
        h.write_str(&self.active_clip);
        h.write_bool(self.connected);
        h.write_u64(self.reconnect_epoch);
        h.write_u64(self.tick);
        h.finalize_hex()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovementReceipt {
    pub seq: u64,
    pub request_id: String,
    pub accepted: bool,
    pub idempotent_replay: bool,
    pub denial: Option<MovementDenial>,
    pub confirmed_pos_mm: PosMm,
    pub confirmed_stamina_milli: i64,
    pub confirmed_grounded: bool,
    pub active_clip: String,
    pub state_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PredictedClientBuffer {
    pub player_id: String,
    pub predicted_pos_mm: PosMm,
    pub predicted_stamina_milli: i64,
    pub pending_seqs: Vec<u64>,
    pub reconciled_count: u64,
    pub misprediction_snaps: u64,
    pub read_only_inventory_committed_count: u64,
}

impl PredictedClientBuffer {
    pub fn new(state: &CharacterState) -> Self {
        Self {
            player_id: state.player_id.clone(),
            predicted_pos_mm: state.pos_mm,
            predicted_stamina_milli: state.stamina_milli,
            pending_seqs: Vec::new(),
            reconciled_count: 0,
            misprediction_snaps: 0,
            read_only_inventory_committed_count: 0,
        }
    }

    /// Speculative client-side visual prediction ONLY — never grants inventory or world authority.
    pub fn predict_move(&mut self, seq: u64, dx_mm: i64, dy_mm: i64, ground_z_mm: i64) {
        self.predicted_pos_mm.x_mm = self.predicted_pos_mm.x_mm.saturating_add(dx_mm);
        self.predicted_pos_mm.y_mm = self.predicted_pos_mm.y_mm.saturating_add(dy_mm);
        self.predicted_pos_mm.z_mm = ground_z_mm;
        self.pending_seqs.push(seq);
    }

    pub fn reconcile(&mut self, authoritative: &CharacterState) {
        if self.predicted_pos_mm != authoritative.pos_mm
            || self.predicted_stamina_milli != authoritative.stamina_milli
        {
            self.misprediction_snaps += 1;
        }
        self.predicted_pos_mm = authoritative.pos_mm;
        self.predicted_stamina_milli = authoritative.stamina_milli;
        self.pending_seqs
            .retain(|&s| s > authoritative.last_confirmed_seq);
        self.reconciled_count += 1;
    }
}

pub struct AuthoritativeMovementServer {
    pub world_seed: u64,
    secret: String,
    pub sessions: BTreeMap<String, AuthSession>,
    pub characters: BTreeMap<String, CharacterState>,
    processed_requests: BTreeMap<String, (String, MovementReceipt)>,
    pub denied_inventory_grants: u64,
    pub allowed_m6_features: BTreeSet<String>,
}

impl AuthoritativeMovementServer {
    pub fn new(world_seed: u64, secret: impl Into<String>) -> Self {
        let mut allowed = BTreeSet::new();
        for f in ["walk", "sprint", "jump", "interact", "gather", "repair"] {
            allowed.insert(f.to_string());
        }
        Self {
            world_seed,
            secret: secret.into(),
            sessions: BTreeMap::new(),
            characters: BTreeMap::new(),
            processed_requests: BTreeMap::new(),
            denied_inventory_grants: 0,
            allowed_m6_features: allowed,
        }
    }

    pub fn ground_z_mm(&self, x_mm: i64, y_mm: i64) -> i64 {
        let max_coord = (FP_EXTENT_M as i64) - 1;
        let wx = (x_mm / 1_000).clamp(0, max_coord) as i32;
        let wy = (y_mm / 1_000).clamp(0, max_coord) as i32;
        global_height_mm(self.world_seed, GENERATOR_VERSION, wx, wy) as i64
    }

    pub fn spawn_player(
        &mut self,
        player_id: &str,
        session_id: &str,
        appearance_variant: &str,
        x_mm: i64,
        y_mm: i64,
    ) -> Result<(AuthSession, CharacterState), MovementDenial> {
        if !ALLOWED_APPEARANCE_VARIANTS.contains(&appearance_variant) {
            return Err(MovementDenial::CosmeticAdvantageRejected);
        }
        if x_mm < 0 || x_mm > WORLD_EXTENT_MM || y_mm < 0 || y_mm > WORLD_EXTENT_MM {
            return Err(MovementDenial::OutOfWorldBounds);
        }
        let session = AuthSession::issue(&self.secret, player_id, session_id, 1, 120);
        let z_mm = self.ground_z_mm(x_mm, y_mm);
        let state = CharacterState {
            player_id: player_id.to_string(),
            appearance_variant: appearance_variant.to_string(),
            pos_mm: PosMm { x_mm, y_mm, z_mm },
            vz_mm_per_sec: 0,
            grounded: true,
            health: HEALTH_MAX,
            stamina_milli: STAMINA_MAX_MILLI,
            recovery_cooldown_ms: 0,
            inventory_slots: INVENTORY_SLOTS_MAX,
            hotbar_slots: HOTBAR_SLOTS_MAX,
            last_confirmed_seq: 0,
            active_clip: "idle".to_string(),
            connected: true,
            reconnect_epoch: 1,
            tick: 0,
        };
        self.sessions.insert(session_id.to_string(), session.clone());
        self.characters.insert(player_id.to_string(), state.clone());
        Ok((session, state))
    }

    pub fn disconnect_player(&mut self, player_id: &str, session_id: &str) {
        if let Some(s) = self.sessions.get_mut(session_id) {
            s.revoked = true;
        }
        if let Some(c) = self.characters.get_mut(player_id) {
            c.connected = false;
            c.active_clip = "idle".to_string();
        }
    }

    pub fn reconnect_player(
        &mut self,
        player_id: &str,
        new_session_id: &str,
    ) -> Result<(AuthSession, CharacterState), MovementDenial> {
        let c = self
            .characters
            .get_mut(player_id)
            .ok_or(MovementDenial::UnauthorizedSession)?;
        c.reconnect_epoch += 1;
        c.connected = true;
        let session = AuthSession::issue(
            &self.secret,
            player_id,
            new_session_id,
            c.reconnect_epoch,
            120,
        );
        self.sessions
            .insert(new_session_id.to_string(), session.clone());
        Ok((session, c.clone()))
    }

    fn command_fingerprint(cmd: &MoveInputCommand) -> String {
        let mut h = CanonicalHasher::new("wf-f001-move-cmd/1.0");
        h.write_u64(cmd.seq);
        h.write_str(&cmd.request_id);
        h.write_str(&cmd.player_id);
        h.write_str(&cmd.session_id);
        h.write_i64(cmd.dx_mm);
        h.write_i64(cmd.dy_mm);
        h.write_bool(cmd.sprint);
        h.write_bool(cmd.jump);
        h.write_u64(cmd.claimed_veteran_speed_bonus_bps as u64);
        h.write_u64(cmd.claimed_cosmetic_bonus_bps as u64);
        h.finalize_hex()
    }

    pub fn apply_move(&mut self, cmd: &MoveInputCommand) -> MovementReceipt {
        let fp = Self::command_fingerprint(cmd);
        if let Some((prior_fp, prior_receipt)) = self.processed_requests.get(&cmd.request_id) {
            if prior_fp == &fp {
                let mut replay = prior_receipt.clone();
                replay.idempotent_replay = true;
                return replay;
            }
            let c = self.characters.get(&cmd.player_id);
            return MovementReceipt {
                seq: cmd.seq,
                request_id: cmd.request_id.clone(),
                accepted: false,
                idempotent_replay: false,
                denial: Some(MovementDenial::DuplicateSequenceConflict),
                confirmed_pos_mm: c.map(|x| x.pos_mm).unwrap_or(PosMm {
                    x_mm: 0,
                    y_mm: 0,
                    z_mm: 0,
                }),
                confirmed_stamina_milli: c.map(|x| x.stamina_milli).unwrap_or(0),
                confirmed_grounded: c.map(|x| x.grounded).unwrap_or(true),
                active_clip: c
                    .map(|x| x.active_clip.clone())
                    .unwrap_or_else(|| "idle".to_string()),
                state_sha256: c.map(|x| x.canonical_sha256()).unwrap_or_default(),
            };
        }

        let receipt = self.apply_move_inner(cmd);
        self.processed_requests
            .insert(cmd.request_id.clone(), (fp, receipt.clone()));
        receipt
    }

    fn deny_receipt(&self, cmd: &MoveInputCommand, denial: MovementDenial) -> MovementReceipt {
        let c = self.characters.get(&cmd.player_id);
        MovementReceipt {
            seq: cmd.seq,
            request_id: cmd.request_id.clone(),
            accepted: false,
            idempotent_replay: false,
            denial: Some(denial),
            confirmed_pos_mm: c.map(|x| x.pos_mm).unwrap_or(PosMm {
                x_mm: 0,
                y_mm: 0,
                z_mm: 0,
            }),
            confirmed_stamina_milli: c.map(|x| x.stamina_milli).unwrap_or(0),
            confirmed_grounded: c.map(|x| x.grounded).unwrap_or(true),
            active_clip: c
                .map(|x| x.active_clip.clone())
                .unwrap_or_else(|| "idle".to_string()),
            state_sha256: c.map(|x| x.canonical_sha256()).unwrap_or_default(),
        }
    }

    fn apply_move_inner(&mut self, cmd: &MoveInputCommand) -> MovementReceipt {
        // 1. Validate authenticated session token (IF-01)
        let session = match self.sessions.get(&cmd.session_id) {
            Some(s) => s.clone(),
            None => return self.deny_receipt(cmd, MovementDenial::UnauthorizedSession),
        };
        if session.revoked {
            return self.deny_receipt(cmd, MovementDenial::SessionDisconnected);
        }
        let expected_mac = compute_session_token(
            &self.secret,
            &session.player_id,
            &session.session_id,
            session.reconnect_epoch,
        );
        if session.player_id != cmd.player_id || !constant_time_eq(&cmd.session_token, &expected_mac) {
            return self.deny_receipt(cmd, MovementDenial::UnauthorizedSession);
        }

        // 2. RC-R-093 M6 bounded invariant gates (fail closed before state mutation)
        if cmd.claimed_veteran_speed_bonus_bps > 0 {
            return self.deny_receipt(cmd, MovementDenial::VeteranStatBypassRejected);
        }
        if cmd.claimed_cosmetic_bonus_bps > 0 {
            return self.deny_receipt(cmd, MovementDenial::CosmeticAdvantageRejected);
        }
        if let Some(slots) = cmd.claimed_inventory_slots {
            if slots != INVENTORY_SLOTS_MAX {
                return self.deny_receipt(cmd, MovementDenial::InvalidCapacityRejected);
            }
        }
        if let Some(hb) = cmd.claimed_hotbar_slots {
            if hb != HOTBAR_SLOTS_MAX {
                return self.deny_receipt(cmd, MovementDenial::InvalidCapacityRejected);
            }
        }
        if let Some(ref early) = cmd.claimed_early_feature {
            if !self.allowed_m6_features.contains(early) {
                return self.deny_receipt(
                    cmd,
                    MovementDenial::DisallowedEarlyFeatureRejected(early.clone()),
                );
            }
        }
        if cmd.claimed_inventory_grant.is_some() {
            self.denied_inventory_grants += 1;
            return self.deny_receipt(cmd, MovementDenial::ClientPredictionCannotGrantInventory);
        }

        let current = match self.characters.get(&cmd.player_id) {
            Some(c) => c.clone(),
            None => return self.deny_receipt(cmd, MovementDenial::UnauthorizedSession),
        };
        if !current.connected {
            return self.deny_receipt(cmd, MovementDenial::SessionDisconnected);
        }
        if cmd.seq <= current.last_confirmed_seq {
            return self.deny_receipt(cmd, MovementDenial::InvalidTickOrder);
        }

        let dt_ms = tick_dt_ms(current.tick);
        let moving = cmd.dx_mm != 0 || cmd.dy_mm != 0;

        // 3. Stamina & sprint legality
        let wants_sprint = cmd.sprint && moving;
        let sprint_cost = (SPRINT_DRAIN_MILLI_PER_SEC * (dt_ms as i64)) / 1_000;
        if wants_sprint && current.stamina_milli < sprint_cost {
            return self.deny_receipt(cmd, MovementDenial::StaminaExhaustedForSprint);
        }

        // 4. Jump legality (cannot jump in mid-air)
        if cmd.jump && !current.grounded {
            return self.deny_receipt(cmd, MovementDenial::AirJumpDenied);
        }

        // 5. Velocity envelope check (integer squared distance, zero floats)
        let speed_mm_per_sec = if wants_sprint {
            SPRINT_MM_PER_SEC
        } else {
            WALK_MM_PER_SEC
        };
        let max_horiz_mm = (speed_mm_per_sec * (dt_ms as i64)) / 1_000 + MAX_STEP_TOLERANCE_MM;
        let step_sq: i128 = (cmd.dx_mm as i128) * (cmd.dx_mm as i128)
            + (cmd.dy_mm as i128) * (cmd.dy_mm as i128);
        let max_sq: i128 = (max_horiz_mm as i128) * (max_horiz_mm as i128);
        if step_sq > max_sq {
            let claimed = isqrt_i128(step_sq) as i64;
            return self.deny_receipt(
                cmd,
                MovementDenial::SpeedExceedsEnvelope {
                    claimed_horiz_mm: claimed,
                    max_allowed_mm: max_horiz_mm,
                },
            );
        }

        // 6. World bounds check
        let nx = current.pos_mm.x_mm.saturating_add(cmd.dx_mm);
        let ny = current.pos_mm.y_mm.saturating_add(cmd.dy_mm);
        if nx < 0 || nx > WORLD_EXTENT_MM || ny < 0 || ny > WORLD_EXTENT_MM {
            return self.deny_receipt(cmd, MovementDenial::OutOfWorldBounds);
        }

        // 7. Vertical kinematics & terrain grounding (IF-05 deterministic heightmap)
        let ground_z = self.ground_z_mm(nx, ny);
        let mut vz = current.vz_mm_per_sec;
        let mut nz = current.pos_mm.z_mm;
        let mut grounded = current.grounded;
        let mut stamina = current.stamina_milli;
        let mut cooldown = current.recovery_cooldown_ms;

        if cmd.jump {
            vz = JUMP_IMPULSE_MM_PER_SEC;
            grounded = false;
            stamina = (stamina - JUMP_STAMINA_COST_MILLI).clamp(0, STAMINA_MAX_MILLI);
            cooldown = RECOVERY_DELAY_MS;
        }

        if !grounded {
            nz = nz.saturating_add((vz * (dt_ms as i64)) / 1_000);
            vz = vz.saturating_sub((GRAVITY_MM_PER_SEC2 * (dt_ms as i64)) / 1_000);
            if nz <= ground_z {
                nz = ground_z;
                vz = 0;
                grounded = true;
            }
        } else {
            nz = ground_z;
            vz = 0;
        }

        // 8. Stamina drain/recovery strictly clamped [0, 100_000]
        if wants_sprint {
            stamina = (stamina - sprint_cost).clamp(0, STAMINA_MAX_MILLI);
            cooldown = RECOVERY_DELAY_MS;
        } else if !cmd.jump {
            if cooldown > 0 {
                cooldown = cooldown.saturating_sub(dt_ms);
            } else if stamina < STAMINA_MAX_MILLI {
                let gain = (STAMINA_REGEN_MILLI_PER_SEC * (dt_ms as i64)) / 1_000;
                stamina = (stamina + gain).clamp(0, STAMINA_MAX_MILLI);
            }
        }

        let active_clip = if cmd.jump {
            "jump"
        } else if !grounded {
            if vz >= 0 {
                "jump"
            } else {
                "fall"
            }
        } else if !current.grounded && grounded {
            "land"
        } else if wants_sprint {
            "sprint"
        } else if moving {
            "walk"
        } else {
            "idle"
        };

        let updated = CharacterState {
            player_id: current.player_id,
            appearance_variant: current.appearance_variant,
            pos_mm: PosMm {
                x_mm: nx,
                y_mm: ny,
                z_mm: nz,
            },
            vz_mm_per_sec: vz,
            grounded,
            health: current.health,
            stamina_milli: stamina,
            recovery_cooldown_ms: cooldown,
            inventory_slots: INVENTORY_SLOTS_MAX,
            hotbar_slots: HOTBAR_SLOTS_MAX,
            last_confirmed_seq: cmd.seq,
            active_clip: active_clip.to_string(),
            connected: true,
            reconnect_epoch: current.reconnect_epoch,
            tick: current.tick + 1,
        };
        let state_sha256 = updated.canonical_sha256();
        let receipt = MovementReceipt {
            seq: cmd.seq,
            request_id: cmd.request_id.clone(),
            accepted: true,
            idempotent_replay: false,
            denial: None,
            confirmed_pos_mm: updated.pos_mm,
            confirmed_stamina_milli: updated.stamina_milli,
            confirmed_grounded: updated.grounded,
            active_clip: updated.active_clip.clone(),
            state_sha256,
        };
        self.characters.insert(cmd.player_id.clone(), updated);
        receipt
    }
}

fn isqrt_i128(n: i128) -> i128 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}
