use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA_VERSION_V1_0: &str = "1.0";
pub const SCHEMA_VERSION_V1_1: &str = "1.1";
pub const BUILD_VERSION: &str = "wf-m4/0.1.0";
pub const GENERATOR_VERSION: &str = "wf-worldgen/1.0";
pub const RULESET_VERSION: &str = "wf-rules/1.0";
pub const EXPECTED_CATALOG_SHA256: &str =
    "ddd4abbb51ae480a7f85b1d9aaee7e6169da0a88f62f69b1576cd29b319af600";
pub const MAX_PERIODIC_LOSS_MS: u64 = 5000;
pub const MAX_PERIODIC_LOSS_OPS: u64 = 16;

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut out = String::with_capacity(64);
    for b in d {
        use std::fmt::Write;
        let _ = write!(&mut out, "{:02x}", b);
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistError {
    pub code: String,
    pub message: String,
}

impl PersistError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DurabilityClass {
    Critical,
    Periodic,
    Reconstructible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldMetadata {
    pub schema_version: String,
    pub build_version: String,
    pub content_catalog_sha256: String,
    pub generator_version: String,
    pub ruleset_version: String,
    #[serde(default)]
    pub migration_note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpKind {
    ExtractDeposit,
    CompleteMachine,
    PlaceStructure,
    TransferInventory,
    ConsumeFuel,
    HandoffEscrow,
    UpdatePositionPeriodic,
    AuditNote,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldOp {
    pub tx_id: String,
    pub durability: DurabilityClass,
    pub region_id: String,
    pub kind: OpKind,
    pub key: String,
    pub value: u64,
    pub expected_revision: u64,
    pub payload_sha256: String,
}

impl WorldOp {
    pub fn compute_payload_sha256(&self) -> String {
        let raw = format!(
            "{}|{:?}|{}|{:?}|{}|{}|{}",
            self.tx_id, self.durability, self.region_id, self.kind, self.key, self.value, self.expected_revision
        );
        sha256_hex(raw.as_bytes())
    }

    pub fn verify_payload(&self) -> bool {
        self.payload_sha256 == self.compute_payload_sha256()
    }

    pub fn new(
        tx_id: &str,
        durability: DurabilityClass,
        region_id: &str,
        kind: OpKind,
        key: &str,
        value: u64,
        expected_revision: u64,
    ) -> Self {
        let mut op = Self {
            tx_id: tx_id.to_string(),
            durability,
            region_id: region_id.to_string(),
            kind,
            key: key.to_string(),
            value,
            expected_revision,
            payload_sha256: String::new(),
        };
        op.payload_sha256 = op.compute_payload_sha256();
        op
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedWorldState {
    pub metadata: WorldMetadata,
    pub revision: u64,
    pub player_inventory: BTreeMap<String, u64>,
    pub player_position_mm: (i32, i32, i32),
    pub structures: BTreeMap<String, String>,
    pub machine_jobs: BTreeMap<String, u64>,
    pub conveyor_buffers: BTreeMap<String, u64>,
    pub power_fuel_mj: u64,
    pub deposits: BTreeMap<String, u64>,
    pub permissions: BTreeMap<String, String>,
    pub audit_events: Vec<String>,
    pub region_revisions: BTreeMap<String, u64>,
    pub committed_tx_digests: BTreeMap<String, String>,
    pub applied_ops_log: BTreeSet<String>,
    pub periodic_telemetry_seq: u64,
}

impl PersistedWorldState {
    pub fn initial(catalog_sha256: &str) -> Self {
        let mut player_inventory = BTreeMap::new();
        player_inventory.insert("resource.iron_ore".to_string(), 10);
        player_inventory.insert("resource.coal".to_string(), 5);
        let mut deposits = BTreeMap::new();
        deposits.insert("dep:r0_0:iron_ore".to_string(), 200);
        deposits.insert("dep:r1_0:copper_ore".to_string(), 150);
        let mut permissions = BTreeMap::new();
        permissions.insert("p1".to_string(), format!("{:?}", wf_authority_core::permissions::RoleTier::Owner).to_lowercase());
        let mut region_revisions = BTreeMap::new();
        region_revisions.insert("reg:0_0".to_string(), 0);
        region_revisions.insert("reg:1_0".to_string(), 0);
        let baseline_audit = format!(
            "scope={:?}|belt_mode={:?}",
            wf_content_core::schema::ScopeTag::M6,
            wf_industry_core::BeltMode::Passive
        );

        Self {
            metadata: WorldMetadata {
                schema_version: SCHEMA_VERSION_V1_0.to_string(),
                build_version: BUILD_VERSION.to_string(),
                content_catalog_sha256: catalog_sha256.to_string(),
                generator_version: GENERATOR_VERSION.to_string(),
                ruleset_version: RULESET_VERSION.to_string(),
                migration_note: None,
            },
            revision: 0,
            player_inventory,
            player_position_mm: (128_000, 128_000, 10_000),
            structures: BTreeMap::new(),
            machine_jobs: BTreeMap::new(),
            conveyor_buffers: BTreeMap::new(),
            power_fuel_mj: wf_power_core::COAL_ENERGY_MJ as u64, // 1 coal (wf-power-core parity)
            deposits,
            permissions,
            audit_events: vec![baseline_audit],
            region_revisions,
            committed_tx_digests: BTreeMap::new(),
            applied_ops_log: BTreeSet::new(),
            periodic_telemetry_seq: 0,
        }
    }

    pub fn canonical_sha256(&self) -> String {
        sha256_hex(&serde_json::to_vec(self).unwrap_or_default())
    }

    /// Applies an operation idempotently. Returns Ok(true) if newly applied, Ok(false) if exact duplicate replay.
    pub fn apply_op(&mut self, op: &WorldOp) -> Result<bool, PersistError> {
        if !op.verify_payload() {
            return Err(PersistError::new(
                "CORRUPT_OP_PAYLOAD",
                format!("tx_id {} payload_sha256 mismatch", op.tx_id),
            ));
        }
        if let Some(prev_digest) = self.committed_tx_digests.get(&op.tx_id) {
            if prev_digest == &op.payload_sha256 {
                return Ok(false);
            }
            return Err(PersistError::new(
                "DUPLICATE_TX_PAYLOAD_MISMATCH",
                format!("tx_id {} replayed with mismatched payload", op.tx_id),
            ));
        }

        match op.kind {
            OpKind::ExtractDeposit => {
                let rem = self.deposits.get(&op.key).copied().unwrap_or(0);
                if op.value > rem {
                    return Err(PersistError::new("NEGATIVE_DEPOSIT", op.key.clone()));
                }
                self.deposits.insert(op.key.clone(), rem - op.value);
                let cur = self.player_inventory.get("resource.iron_ore").copied().unwrap_or(0);
                self.player_inventory.insert("resource.iron_ore".to_string(), cur.saturating_add(op.value));
            }
            OpKind::CompleteMachine => {
                let cur = self.machine_jobs.get(&op.key).copied().unwrap_or(0);
                self.machine_jobs.insert(op.key.clone(), cur.saturating_add(op.value));
                let buf = self.conveyor_buffers.get("belt:r0_to_r1").copied().unwrap_or(0);
                self.conveyor_buffers.insert("belt:r0_to_r1".to_string(), buf.saturating_add(op.value));
            }
            OpKind::PlaceStructure => {
                self.structures.insert(op.key.clone(), format!("owner:p1:rev{}", op.value));
            }
            OpKind::TransferInventory => {
                let cur = self.player_inventory.get(&op.key).copied().unwrap_or(0);
                if op.value > cur {
                    return Err(PersistError::new("INSUFFICIENT_INVENTORY", op.key.clone()));
                }
                self.player_inventory.insert(op.key.clone(), cur - op.value);
                let buf = self.conveyor_buffers.get(&op.key).copied().unwrap_or(0);
                self.conveyor_buffers.insert(op.key.clone(), buf.saturating_add(op.value));
            }
            OpKind::ConsumeFuel => {
                if op.value > self.power_fuel_mj {
                    return Err(PersistError::new("NEGATIVE_FUEL", op.key.clone()));
                }
                self.power_fuel_mj -= op.value;
            }
            OpKind::HandoffEscrow => {
                let cur = self.conveyor_buffers.get(&op.key).copied().unwrap_or(0);
                self.conveyor_buffers.insert(op.key.clone(), cur.saturating_add(op.value));
            }
            OpKind::UpdatePositionPeriodic => {
                self.player_position_mm.0 = self.player_position_mm.0.saturating_add(op.value as i32);
                self.periodic_telemetry_seq = self.periodic_telemetry_seq.saturating_add(1);
            }
            OpKind::AuditNote => {
                self.audit_events.push(format!("{}:{}", op.key, op.value));
            }
        }

        self.revision = self.revision.saturating_add(1);
        let rrev = self.region_revisions.get(&op.region_id).copied().unwrap_or(0);
        self.region_revisions.insert(op.region_id.clone(), rrev.saturating_add(1));
        self.committed_tx_digests.insert(op.tx_id.clone(), op.payload_sha256.clone());
        self.applied_ops_log.insert(op.tx_id.clone());
        Ok(true)
    }
}
