use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wf_authority_core::identity::{compute_session_token, constant_time_eq, AuthSession};
use wf_authority_core::permissions::{PermissionRegistry, RoleTier};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivateOwnerTelemetry {
    pub player_id: String,
    pub session_id: String,
    pub secret_fingerprint: String,
}

/// Closes M2 loopback `owner_private_secret` echo boundary: requires a registered, non-revoked,
/// constant-time-verified `AuthSession` token recomputed from the server secret AND `RoleTier::Owner`
/// before returning private telemetry.
pub struct HardenedSessionTelemetry {
    secret: String,
    perms: PermissionRegistry,
    sessions: BTreeMap<String, AuthSession>,
}

impl HardenedSessionTelemetry {
    pub fn new(secret: impl Into<String>, perms: PermissionRegistry) -> Self {
        Self {
            secret: secret.into(),
            perms,
            sessions: BTreeMap::new(),
        }
    }

    pub fn register_session(&mut self, session: AuthSession) {
        self.sessions.insert(session.session_id.clone(), session);
    }

    pub fn revoke_session(&mut self, session_id: &str) {
        if let Some(s) = self.sessions.get_mut(session_id) {
            s.revoked = true;
        }
    }

    pub fn read_private_telemetry(
        &self,
        claimed_player_id: &str,
        session_id: &str,
        presented_token_mac: &str,
    ) -> Result<PrivateOwnerTelemetry, String> {
        let sess = self
            .sessions
            .get(session_id)
            .ok_or_else(|| "PRIVATE_TELEMETRY_DENIED".to_string())?;
        if sess.revoked || sess.player_id != claimed_player_id {
            return Err("PRIVATE_TELEMETRY_DENIED".to_string());
        }
        let expected_mac = compute_session_token(
            &self.secret,
            &sess.player_id,
            &sess.session_id,
            sess.reconnect_epoch,
        );
        if !constant_time_eq(&expected_mac, presented_token_mac)
            || !constant_time_eq(&sess.token_mac, presented_token_mac)
        {
            return Err("PRIVATE_TELEMETRY_DENIED".to_string());
        }
        if self.perms.role_of(claimed_player_id) != RoleTier::Owner {
            return Err("PRIVATE_TELEMETRY_DENIED".to_string());
        }
        Ok(PrivateOwnerTelemetry {
            player_id: claimed_player_id.to_string(),
            session_id: session_id.to_string(),
            secret_fingerprint: sess.token_mac.chars().take(12).collect(),
        })
    }
}
