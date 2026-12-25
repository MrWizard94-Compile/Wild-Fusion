//! IF-08 Read-Only Presentation Projection Contract.
//! Enforces strict separation between authoritative simulation state and presentation display:
//! - Read-only snapshot consumption with schema version & canonical SHA-256 verification.
//! - Monotonic revision guard (stale snapshots discarded fail-closed).
//! - Client prediction intents can never self-commit; only authoritative reconciliation commits or rolls back.

use crate::canonical::CanonicalHasher;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const IF08_SCHEMA_VERSION: &str = "1.0";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractError {
    pub code: String,
    pub detail: String,
}

impl ContractError {
    pub fn new(code: &str, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineVisualState {
    Idle,
    Running,
    BlockedBufferFull,
    FaultPowerCut,
    FaultFuelEmpty,
    Restoring,
}

impl MachineVisualState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Running => "Running",
            Self::BlockedBufferFull => "BlockedBufferFull",
            Self::FaultPowerCut => "FaultPowerCut",
            Self::FaultFuelEmpty => "FaultFuelEmpty",
            Self::Restoring => "Restoring",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineProjectionView {
    pub machine_id: String,
    pub archetype_id: String,
    pub region_id: String,
    pub pos_mm: [i64; 3],
    pub state: MachineVisualState,
    pub reason_code: String,
    pub input_buffered: u64,
    pub output_buffered: u64,
    pub completed_jobs: u64,
    pub power_allocated_mw: u64,
    pub power_demand_mw: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerNetworkProjectionView {
    pub network_id: String,
    pub network_revision: u64,
    pub generation_mw: u64,
    pub demand_mw: u64,
    pub fuel_units_remaining: u64,
    pub grid_healthy: bool,
    pub fault_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscrowProjectionView {
    pub tx_id: String,
    pub item_id: String,
    pub qty: u64,
    pub source_region: String,
    pub dest_region: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntentOutcomeView {
    pub request_id: String,
    pub actor_id: String,
    pub operation: String,
    pub authoritative_accepted: bool,
    pub reason_code: String,
    pub committed_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaultDiagnosticView {
    pub fault_id: String,
    pub severity: String,
    pub region_id: String,
    pub code: String,
    pub accessible_label: String,
    pub non_color_shape: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadOnlyProjectionSnapshot {
    pub schema_version: String,
    pub snapshot_revision: u64,
    pub sim_tick: u64,
    pub region_id: String,
    pub viewer_player_id: String,
    pub viewer_role: String,
    pub machines: Vec<MachineProjectionView>,
    pub power_networks: Vec<PowerNetworkProjectionView>,
    pub escrow_transfers: Vec<EscrowProjectionView>,
    pub intent_outcomes: Vec<IntentOutcomeView>,
    pub active_faults: Vec<FaultDiagnosticView>,
    pub canonical_sha256: String,
}

impl ReadOnlyProjectionSnapshot {
    pub fn compute_canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-if08-projection-v1.0");
        h.write_str(&self.schema_version);
        h.write_u64(self.snapshot_revision);
        h.write_u64(self.sim_tick);
        h.write_str(&self.region_id);
        h.write_str(&self.viewer_player_id);
        h.write_str(&self.viewer_role);

        h.write_u64(self.machines.len() as u64);
        for m in &self.machines {
            h.write_str(&m.machine_id);
            h.write_str(&m.archetype_id);
            h.write_str(&m.region_id);
            h.write_i64(m.pos_mm[0]);
            h.write_i64(m.pos_mm[1]);
            h.write_i64(m.pos_mm[2]);
            h.write_str(m.state.as_str());
            h.write_str(&m.reason_code);
            h.write_u64(m.input_buffered);
            h.write_u64(m.output_buffered);
            h.write_u64(m.completed_jobs);
            h.write_u64(m.power_allocated_mw);
            h.write_u64(m.power_demand_mw);
        }

        h.write_u64(self.power_networks.len() as u64);
        for p in &self.power_networks {
            h.write_str(&p.network_id);
            h.write_u64(p.network_revision);
            h.write_u64(p.generation_mw);
            h.write_u64(p.demand_mw);
            h.write_u64(p.fuel_units_remaining);
            h.write_bool(p.grid_healthy);
            h.write_str(p.fault_reason.as_deref().unwrap_or(""));
        }

        h.write_u64(self.escrow_transfers.len() as u64);
        for e in &self.escrow_transfers {
            h.write_str(&e.tx_id);
            h.write_str(&e.item_id);
            h.write_u64(e.qty);
            h.write_str(&e.source_region);
            h.write_str(&e.dest_region);
            h.write_str(&e.state);
        }

        h.write_u64(self.intent_outcomes.len() as u64);
        for o in &self.intent_outcomes {
            h.write_str(&o.request_id);
            h.write_str(&o.actor_id);
            h.write_str(&o.operation);
            h.write_bool(o.authoritative_accepted);
            h.write_str(&o.reason_code);
            h.write_u64(o.committed_revision);
        }

        h.write_u64(self.active_faults.len() as u64);
        for f in &self.active_faults {
            h.write_str(&f.fault_id);
            h.write_str(&f.severity);
            h.write_str(&f.region_id);
            h.write_str(&f.code);
            h.write_str(&f.accessible_label);
            h.write_str(&f.non_color_shape);
        }

        h.finalize_hex()
    }

    pub fn seal(mut self) -> Self {
        self.canonical_sha256 = self.compute_canonical_sha256();
        self
    }

    pub fn verify_integrity(&self) -> Result<(), ContractError> {
        if self.schema_version != IF08_SCHEMA_VERSION {
            return Err(ContractError::new(
                "SCHEMA_VERSION_INCOMPATIBLE",
                format!(
                    "expected {}, got {}",
                    IF08_SCHEMA_VERSION, self.schema_version
                ),
            ));
        }
        let expected = self.compute_canonical_sha256();
        if self.canonical_sha256 != expected {
            return Err(ContractError::new(
                "PROJECTION_DIGEST_MISMATCH",
                format!("got {}, computed {}", self.canonical_sha256, expected),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresentationCommandIntent {
    pub request_id: String,
    pub actor_id: String,
    pub target_revision: u64,
    pub operation: String,
    pub payload_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PredictionLifecycle {
    PendingAuthoritativeAck,
    AuthoritativelyCommitted { committed_revision: u64 },
    RejectedRolledBack { reason_code: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingIntentRecord {
    pub intent: PresentationCommandIntent,
    pub lifecycle: PredictionLifecycle,
}

/// Strictly read-only presentation projection receiver.
/// Holds zero mutable handles to authoritative simulation state; can only ingest
/// sealed snapshots and track unconfirmed client intents until authoritative reconciliation.
#[derive(Debug, Default, Clone)]
pub struct ProjectionReceiver {
    latest_snapshot: Option<ReadOnlyProjectionSnapshot>,
    last_applied_revision: u64,
    stale_discard_count: u64,
    intents: BTreeMap<String, PendingIntentRecord>,
}

impl ProjectionReceiver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn last_applied_revision(&self) -> u64 {
        self.last_applied_revision
    }

    pub fn stale_discard_count(&self) -> u64 {
        self.stale_discard_count
    }

    pub fn latest_snapshot(&self) -> Option<&ReadOnlyProjectionSnapshot> {
        self.latest_snapshot.as_ref()
    }

    pub fn intent_record(&self, request_id: &str) -> Option<&PendingIntentRecord> {
        self.intents.get(request_id)
    }

    pub fn submit_predicted_intent(
        &mut self,
        intent: PresentationCommandIntent,
    ) -> Result<&PendingIntentRecord, ContractError> {
        if intent.request_id.trim().is_empty() || intent.actor_id.trim().is_empty() {
            return Err(ContractError::new(
                "INVALID_INTENT_ENVELOPE",
                "request_id and actor_id must be non-empty",
            ));
        }
        if self.intents.contains_key(&intent.request_id) {
            return Err(ContractError::new(
                "DUPLICATE_LOCAL_REQUEST_ID",
                format!("request {} already registered", intent.request_id),
            ));
        }
        let id = intent.request_id.clone();
        self.intents.insert(
            id.clone(),
            PendingIntentRecord {
                intent,
                lifecycle: PredictionLifecycle::PendingAuthoritativeAck,
            },
        );
        Ok(self.intents.get(&id).expect("inserted"))
    }

    /// Explicitly forbids client-side speculative success promotion without authoritative receipt.
    pub fn attempt_local_commit_without_authority(
        &self,
        request_id: &str,
    ) -> Result<(), ContractError> {
        Err(ContractError::new(
            "CLIENT_PREDICTION_CANNOT_COMMIT",
            format!(
                "request {} cannot commit on presentation client without authoritative snapshot ack",
                request_id
            ),
        ))
    }

    pub fn apply_authoritative_snapshot(
        &mut self,
        snapshot: ReadOnlyProjectionSnapshot,
    ) -> Result<(), ContractError> {
        snapshot.verify_integrity()?;
        if snapshot.snapshot_revision <= self.last_applied_revision {
            self.stale_discard_count += 1;
            return Err(ContractError::new(
                "STALE_REVISION_DISCARDED",
                format!(
                    "incoming revision {} <= last applied {}",
                    snapshot.snapshot_revision, self.last_applied_revision
                ),
            ));
        }

        for outcome in &snapshot.intent_outcomes {
            if let Some(rec) = self.intents.get_mut(&outcome.request_id) {
                rec.lifecycle = if outcome.authoritative_accepted {
                    PredictionLifecycle::AuthoritativelyCommitted {
                        committed_revision: outcome.committed_revision,
                    }
                } else {
                    PredictionLifecycle::RejectedRolledBack {
                        reason_code: outcome.reason_code.clone(),
                    }
                };
            }
        }

        self.last_applied_revision = snapshot.snapshot_revision;
        self.latest_snapshot = Some(snapshot);
        Ok(())
    }
}
