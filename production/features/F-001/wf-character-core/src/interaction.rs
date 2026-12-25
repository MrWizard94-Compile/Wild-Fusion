use crate::movement::{AuthoritativeMovementServer, PosMm, INTERACTION_RANGE_MM};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::identity::{compute_session_token, constant_time_eq};
use wf_authority_core::permissions::{Capability, PermissionRegistry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum InputAction {
    MoveForward,
    MoveBackward,
    MoveLeft,
    MoveRight,
    Sprint,
    Jump,
    Interact,
    BuildMode,
    Inventory,
    CraftMenu,
    PowerOverlay,
    Help,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivationMode {
    Hold,
    Toggle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingSlot {
    pub primary_key: String,
    pub alternate_key: Option<String>,
    pub activation_mode: ActivationMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemapError {
    KeybindConflict {
        key: String,
        existing_action: InputAction,
    },
    EmptyKeyRejected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputBindingProfile {
    pub bindings: BTreeMap<InputAction, BindingSlot>,
    pub focus_ring_order: Vec<String>,
    pub active_focus_index: usize,
    pub toggle_sprint_engaged: bool,
}

impl InputBindingProfile {
    pub fn default_m6() -> Self {
        let mut b = BTreeMap::new();
        let defaults = [
            (InputAction::MoveForward, "KeyW", Some("ArrowUp"), ActivationMode::Hold),
            (InputAction::MoveBackward, "KeyS", Some("ArrowDown"), ActivationMode::Hold),
            (InputAction::MoveLeft, "KeyA", Some("ArrowLeft"), ActivationMode::Hold),
            (InputAction::MoveRight, "KeyD", Some("ArrowRight"), ActivationMode::Hold),
            (InputAction::Sprint, "ShiftLeft", Some("ShiftRight"), ActivationMode::Hold),
            (InputAction::Jump, "Space", None, ActivationMode::Hold),
            (InputAction::Interact, "KeyE", Some("KeyF"), ActivationMode::Hold),
            (InputAction::BuildMode, "KeyB", None, ActivationMode::Toggle),
            (InputAction::Inventory, "Tab", Some("KeyI"), ActivationMode::Toggle),
            (InputAction::CraftMenu, "KeyC", None, ActivationMode::Toggle),
            (InputAction::PowerOverlay, "KeyP", None, ActivationMode::Toggle),
            (InputAction::Help, "F1", Some("KeyH"), ActivationMode::Toggle),
            (InputAction::Cancel, "Escape", None, ActivationMode::Hold),
        ];
        for (act, p, a, mode) in defaults {
            b.insert(
                act,
                BindingSlot {
                    primary_key: p.to_string(),
                    alternate_key: a.map(str::to_string),
                    activation_mode: mode,
                },
            );
        }
        Self {
            bindings: b,
            focus_ring_order: vec![
                "prompt.interact".to_string(),
                "hud.hotbar".to_string(),
                "hud.objectives".to_string(),
                "hud.connection".to_string(),
            ],
            active_focus_index: 0,
            toggle_sprint_engaged: false,
        }
    }

    pub fn remap_primary(
        &mut self,
        action: InputAction,
        new_key: &str,
    ) -> Result<(), RemapError> {
        if new_key.trim().is_empty() {
            return Err(RemapError::EmptyKeyRejected);
        }
        for (&other_act, slot) in &self.bindings {
            if other_act != action
                && (slot.primary_key == new_key
                    || slot.alternate_key.as_deref() == Some(new_key))
            {
                return Err(RemapError::KeybindConflict {
                    key: new_key.to_string(),
                    existing_action: other_act,
                });
            }
        }
        if let Some(slot) = self.bindings.get_mut(&action) {
            slot.primary_key = new_key.to_string();
        }
        Ok(())
    }

    pub fn set_activation_mode(&mut self, action: InputAction, mode: ActivationMode) {
        if let Some(slot) = self.bindings.get_mut(&action) {
            slot.activation_mode = mode;
        }
    }

    pub fn resolve_key(&self, key_code: &str) -> Option<InputAction> {
        for (&act, slot) in &self.bindings {
            if slot.primary_key == key_code || slot.alternate_key.as_deref() == Some(key_code) {
                return Some(act);
            }
        }
        None
    }

    pub fn cycle_focus(&mut self) -> &str {
        self.active_focus_index = (self.active_focus_index + 1) % self.focus_ring_order.len();
        &self.focus_ring_order[self.active_focus_index]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractableTarget {
    pub target_id: String,
    pub label: String,
    pub pos_mm: PosMm,
    pub revision: u64,
    pub required_capability: Capability,
    pub interaction_count: u64,
    pub m6_scoped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InteractionDenial {
    UnauthorizedSession,
    SessionDisconnected,
    TargetNotFound,
    OutOfRange {
        dist_mm_sq: i128,
        max_range_mm: i64,
    },
    StaleTargetRevision {
        expected: u64,
        provided: u64,
    },
    PermissionDenied,
    DisallowedOutOfScopeTarget,
    UnboundKeyRejected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionIntent {
    pub request_id: String,
    pub player_id: String,
    pub session_id: String,
    pub session_token: String,
    pub key_code: String,
    pub target_id: String,
    pub expected_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionReceipt {
    pub request_id: String,
    pub accepted: bool,
    pub idempotent_replay: bool,
    pub denial: Option<InteractionDenial>,
    pub prompt_text: String,
    pub target_revision_after: u64,
    pub world_sha256: String,
}

pub struct InteractionRouter {
    secret: String,
    pub permissions: PermissionRegistry,
    pub targets: BTreeMap<String, InteractableTarget>,
    processed: BTreeMap<String, InteractionReceipt>,
}

impl InteractionRouter {
    pub fn new(secret: impl Into<String>, permissions: PermissionRegistry) -> Self {
        Self {
            secret: secret.into(),
            permissions,
            targets: BTreeMap::new(),
            processed: BTreeMap::new(),
        }
    }

    pub fn register_target(&mut self, target: InteractableTarget) {
        self.targets.insert(target.target_id.clone(), target);
    }

    pub fn world_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f001-interaction-world/1.0");
        for t in self.targets.values() {
            h.write_str(&t.target_id);
            h.write_u64(t.revision);
            h.write_u64(t.interaction_count);
            h.write_bool(t.m6_scoped);
        }
        h.finalize_hex()
    }

    pub fn submit_interaction(
        &mut self,
        server: &AuthoritativeMovementServer,
        profile: &InputBindingProfile,
        intent: &InteractionIntent,
    ) -> InteractionReceipt {
        if let Some(prior) = self.processed.get(&intent.request_id) {
            let mut replay = prior.clone();
            replay.idempotent_replay = true;
            return replay;
        }

        let receipt = self.submit_inner(server, profile, intent);
        self.processed
            .insert(intent.request_id.clone(), receipt.clone());
        receipt
    }

    fn deny(
        &self,
        intent: &InteractionIntent,
        denial: InteractionDenial,
        prompt: &str,
        rev: u64,
    ) -> InteractionReceipt {
        InteractionReceipt {
            request_id: intent.request_id.clone(),
            accepted: false,
            idempotent_replay: false,
            denial: Some(denial),
            prompt_text: prompt.to_string(),
            target_revision_after: rev,
            world_sha256: self.world_sha256(),
        }
    }

    fn submit_inner(
        &mut self,
        server: &AuthoritativeMovementServer,
        profile: &InputBindingProfile,
        intent: &InteractionIntent,
    ) -> InteractionReceipt {
        if profile.resolve_key(&intent.key_code) != Some(InputAction::Interact) {
            return self.deny(
                intent,
                InteractionDenial::UnboundKeyRejected,
                "ACTION_UNBOUND: Bind Interact key to act",
                0,
            );
        }

        let session = match server.sessions.get(&intent.session_id) {
            Some(s) => s,
            None => {
                return self.deny(
                    intent,
                    InteractionDenial::UnauthorizedSession,
                    "AUTH_DENIED: Invalid session",
                    0,
                )
            }
        };
        if session.revoked {
            return self.deny(
                intent,
                InteractionDenial::SessionDisconnected,
                "DISCONNECTED: Reconnect to confirm action",
                0,
            );
        }
        let expected_mac = compute_session_token(
            &self.secret,
            &session.player_id,
            &session.session_id,
            session.reconnect_epoch,
        );
        if session.player_id != intent.player_id
            || !constant_time_eq(&intent.session_token, &expected_mac)
        {
            return self.deny(
                intent,
                InteractionDenial::UnauthorizedSession,
                "AUTH_DENIED: Session token mismatch",
                0,
            );
        }

        let player = match server.characters.get(&intent.player_id) {
            Some(c) if c.connected => c,
            Some(_) => {
                return self.deny(
                    intent,
                    InteractionDenial::SessionDisconnected,
                    "DISCONNECTED: Action queued locally cannot commit",
                    0,
                )
            }
            None => {
                return self.deny(
                    intent,
                    InteractionDenial::UnauthorizedSession,
                    "AUTH_DENIED: Unknown player",
                    0,
                )
            }
        };

        let target_snapshot = match self.targets.get(&intent.target_id) {
            Some(t) => t.clone(),
            None => {
                return self.deny(
                    intent,
                    InteractionDenial::TargetNotFound,
                    "TARGET_MISSING: Target no longer exists",
                    0,
                )
            }
        };

        if !target_snapshot.m6_scoped {
            return self.deny(
                intent,
                InteractionDenial::DisallowedOutOfScopeTarget,
                "SCOPE_DENIED: Feature excluded from M6 First Playable",
                target_snapshot.revision,
            );
        }

        if target_snapshot.revision != intent.expected_revision {
            return self.deny(
                intent,
                InteractionDenial::StaleTargetRevision {
                    expected: target_snapshot.revision,
                    provided: intent.expected_revision,
                },
                "STALE_TARGET: Refresh target state before interacting",
                target_snapshot.revision,
            );
        }

        let dist_sq = player.pos_mm.dist_sq_mm(target_snapshot.pos_mm);
        let max_sq = (INTERACTION_RANGE_MM as i128) * (INTERACTION_RANGE_MM as i128);
        if dist_sq > max_sq {
            return self.deny(
                intent,
                InteractionDenial::OutOfRange {
                    dist_mm_sq: dist_sq,
                    max_range_mm: INTERACTION_RANGE_MM,
                },
                "OUT_OF_RANGE: Move within 3.0 m to interact",
                target_snapshot.revision,
            );
        }

        if !self
            .permissions
            .check(&intent.player_id, target_snapshot.required_capability)
        {
            return self.deny(
                intent,
                InteractionDenial::PermissionDenied,
                "PERMISSION_DENIED: Required capability not granted",
                target_snapshot.revision,
            );
        }

        let target = self.targets.get_mut(&intent.target_id).unwrap();
        target.interaction_count += 1;
        target.revision += 1;
        let rev_after = target.revision;
        let label = target.label.clone();

        InteractionReceipt {
            request_id: intent.request_id.clone(),
            accepted: true,
            idempotent_replay: false,
            denial: None,
            prompt_text: format!("CONFIRMED: Interacted with {} (rev {})", label, rev_after),
            target_revision_after: rev_after,
            world_sha256: self.world_sha256(),
        }
    }
}
