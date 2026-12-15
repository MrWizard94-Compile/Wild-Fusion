use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModerationState {
    Active,
    Muted,
    Suspended,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3Pos {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3Pos {
    pub fn distance_to(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerIdentity {
    pub player_id: String,
    pub display_name: String,
    pub moderation_state: ModerationState,
    pub group_ids: Vec<String>,
    pub reconnect_epoch: u64,
    pub position: Vec3Pos,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSession {
    pub session_id: String,
    pub player_id: String,
    pub token_mac: String,
    pub revoked: bool,
    pub reconnect_epoch: u64,
    pub rate_window_start_tick: u64,
    pub rate_count: u32,
    pub max_requests_per_window: u32,
}

pub fn compute_session_token(secret: &str, player_id: &str, session_id: &str, epoch: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(b"|");
    hasher.update(player_id.as_bytes());
    hasher.update(b"|");
    hasher.update(session_id.as_bytes());
    hasher.update(b"|");
    hasher.update(epoch.to_be_bytes());
    hex_digest(hasher.finalize().as_slice())
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn hex_digest(bytes: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(LUT[(b >> 4) as usize] as char);
        out.push(LUT[(b & 0x0f) as usize] as char);
    }
    out
}

impl AuthSession {
    pub fn issue(
        secret: &str,
        player_id: impl Into<String>,
        session_id: impl Into<String>,
        reconnect_epoch: u64,
        max_requests_per_window: u32,
    ) -> Self {
        let player_id = player_id.into();
        let session_id = session_id.into();
        let token_mac = compute_session_token(secret, &player_id, &session_id, reconnect_epoch);
        Self {
            session_id,
            player_id,
            token_mac,
            revoked: false,
            reconnect_epoch,
            rate_window_start_tick: 0,
            rate_count: 0,
            max_requests_per_window,
        }
    }

    pub fn verify_token(&self, secret: &str, presented_token: &str) -> bool {
        let expected = compute_session_token(
            secret,
            &self.player_id,
            &self.session_id,
            self.reconnect_epoch,
        );
        constant_time_eq(&expected, &self.token_mac) && constant_time_eq(&self.token_mac, presented_token)
    }

    pub fn check_and_increment_rate(&mut self, current_tick: u64, window_ticks: u64) -> bool {
        if current_tick.saturating_sub(self.rate_window_start_tick) >= window_ticks {
            self.rate_window_start_tick = current_tick;
            self.rate_count = 0;
        }
        if self.rate_count >= self.max_requests_per_window {
            return false;
        }
        self.rate_count += 1;
        true
    }
}
