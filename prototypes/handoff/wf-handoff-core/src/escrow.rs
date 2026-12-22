use crate::authority::AuthorityError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use wf_persistence_core::storage::atomic_write_bytes;
use wf_persistence_core::{
    append_wal_frame, read_and_verify_wal, sha256_hex, DurabilityClass,
    OpKind, WalFrame, WorldOp, GENESIS_PREV_HASH,
};

pub const INITIAL_SOURCE_QTY: u64 = 20;
pub const TRANSFER_QTY: u64 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EscrowState {
    Prepared,
    InTransit,
    Settled,
    Aborted,
}

/// R-122 bounded authoritative cargo manifest for cross-region handoff (IF-07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CargoManifest {
    pub manifest_id: String,
    pub version: String,
    pub item_id: String,
    pub qty: u64,
    pub owner_id: String,
    pub source_region: String,
    pub dest_region: String,
    pub owner_epoch: u64,
    pub tx_id: String,
    pub state: EscrowState,
    pub manifest_sha256: String,
}

impl CargoManifest {
    pub fn seal(mut self) -> Self {
        let raw = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{:?}",
            self.manifest_id,
            self.version,
            self.item_id,
            self.qty,
            self.owner_id,
            self.source_region,
            self.dest_region,
            self.owner_epoch,
            self.tx_id,
            self.state
        );
        self.manifest_sha256 = sha256_hex(raw.as_bytes());
        self
    }

    pub fn verify(&self) -> bool {
        let copy = self.clone().seal();
        copy.manifest_sha256 == self.manifest_sha256
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscrowLedgerState {
    pub source_qty: u64,
    pub dest_qty: u64,
    pub escrow_qty: u64,
    pub settled_txs: BTreeMap<String, EscrowState>,
    pub active_manifest: Option<CargoManifest>,
}

impl Default for EscrowLedgerState {
    fn default() -> Self {
        Self {
            source_qty: INITIAL_SOURCE_QTY,
            dest_qty: 0,
            escrow_qty: 0,
            settled_txs: BTreeMap::new(),
            active_manifest: None,
        }
    }
}

impl EscrowLedgerState {
    pub fn total_items(&self) -> u64 {
        self.source_qty + self.dest_qty + self.escrow_qty
    }

    pub fn state_sha256(&self) -> String {
        sha256_hex(&serde_json::to_vec(self).unwrap_or_default())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscrowRecoveryResult {
    pub final_state: EscrowState,
    pub source_qty: u64,
    pub dest_qty: u64,
    pub escrow_qty: u64,
    pub total_items: u64,
    pub orphaned_escrow: bool,
    pub double_settlement: bool,
    pub conserved: bool,
    pub wal_frames_verified: usize,
    pub state_sha256: String,
}

fn persist_escrow(dir: &Path, ledger: &EscrowLedgerState, seq: u64, prev_hash: &str, op: WorldOp) -> Result<String, AuthorityError> {
    let wal_path = dir.join("escrow.wal");
    let frame = WalFrame::build(seq, prev_hash, op);
    append_wal_frame(&wal_path, &frame, true)
        .map_err(|e| AuthorityError::new(&e.code, e.message))?;
    atomic_write_bytes(
        &dir.join("escrow-state.json"),
        &serde_json::to_vec_pretty(ledger).unwrap(),
    )
    .map_err(|e| AuthorityError::new(&e.code, e.message))?;
    Ok(frame.frame_hash)
}

/// Executes escrow transfer up to named crash point, prints "KILL_NOW\n" and blocks for real SIGKILL.
pub fn run_escrow_crash_step(dir: &Path, point: &str, block_for_sigkill: bool) -> Result<(), AuthorityError> {
    fs::create_dir_all(dir).map_err(|e| AuthorityError::new("IO_ERROR", e.to_string()))?;
    let mut ledger = EscrowLedgerState::default();
    let mut prev = GENESIS_PREV_HASH.to_string();

    let base_manifest = CargoManifest {
        manifest_id: "manifest:handoff:001".to_string(),
        version: "1.0".to_string(),
        item_id: "resource.iron_ore".to_string(),
        qty: TRANSFER_QTY,
        owner_id: "p1".to_string(),
        source_region: "reg:0_0".to_string(),
        dest_region: "reg:1_0".to_string(),
        owner_epoch: 2,
        tx_id: "tx:escrow:001".to_string(),
        state: EscrowState::Prepared,
        manifest_sha256: String::new(),
    }
    .seal();

    // Persist initial source baseline
    atomic_write_bytes(
        &dir.join("escrow-state.json"),
        &serde_json::to_vec_pretty(&ledger).unwrap(),
    )
    .map_err(|e| AuthorityError::new(&e.code, e.message))?;

    match point {
        "before_prepare" => {}
        "after_prepare_before_transit" => {
            ledger.source_qty -= TRANSFER_QTY;
            ledger.escrow_qty += TRANSFER_QTY;
            ledger.active_manifest = Some(base_manifest.clone());
            let op = WorldOp::new("tx:escrow:prep", DurabilityClass::Critical, "reg:0_0", OpKind::HandoffEscrow, "manifest:handoff:001", TRANSFER_QTY, 1);
            let _ = persist_escrow(dir, &ledger, 1, &prev, op)?;
        }
        "mid_in_transit" => {
            ledger.source_qty -= TRANSFER_QTY;
            ledger.escrow_qty += TRANSFER_QTY;
            ledger.active_manifest = Some(base_manifest.clone());
            let op1 = WorldOp::new("tx:escrow:prep", DurabilityClass::Critical, "reg:0_0", OpKind::HandoffEscrow, "manifest:handoff:001", TRANSFER_QTY, 1);
            prev = persist_escrow(dir, &ledger, 1, &prev, op1)?;

            let mut transit = base_manifest.clone();
            transit.state = EscrowState::InTransit;
            ledger.active_manifest = Some(transit.seal());
            let op2 = WorldOp::new("tx:escrow:transit", DurabilityClass::Critical, "reg:0_0", OpKind::HandoffEscrow, "manifest:handoff:001:in_transit", TRANSFER_QTY, 2);
            let _ = persist_escrow(dir, &ledger, 2, &prev, op2)?;
        }
        "after_settle_before_ack" | "after_settle_ack" => {
            ledger.source_qty -= TRANSFER_QTY;
            ledger.escrow_qty += TRANSFER_QTY;
            let op1 = WorldOp::new("tx:escrow:prep", DurabilityClass::Critical, "reg:0_0", OpKind::HandoffEscrow, "manifest:handoff:001", TRANSFER_QTY, 1);
            prev = persist_escrow(dir, &ledger, 1, &prev, op1)?;

            let mut transit = base_manifest.clone();
            transit.state = EscrowState::InTransit;
            ledger.active_manifest = Some(transit.seal());
            let op2 = WorldOp::new("tx:escrow:transit", DurabilityClass::Critical, "reg:0_0", OpKind::HandoffEscrow, "manifest:handoff:001:in_transit", TRANSFER_QTY, 2);
            prev = persist_escrow(dir, &ledger, 2, &prev, op2)?;

            ledger.escrow_qty -= TRANSFER_QTY;
            ledger.dest_qty += TRANSFER_QTY;
            let mut settled = base_manifest;
            settled.state = EscrowState::Settled;
            ledger.active_manifest = Some(settled.seal());
            ledger.settled_txs.insert("tx:escrow:001".to_string(), EscrowState::Settled);
            let op3 = WorldOp::new("tx:escrow:settle", DurabilityClass::Critical, "reg:1_0", OpKind::HandoffEscrow, "manifest:handoff:001:settled", TRANSFER_QTY, 3);
            let _ = persist_escrow(dir, &ledger, 3, &prev, op3)?;

            if point == "after_settle_ack" {
                println!("ACKED:tx:escrow:001");
                let _ = std::io::stdout().flush();
            }
        }
        other => return Err(AuthorityError::new("UNKNOWN_ESCROW_POINT", other)),
    }

    if block_for_sigkill {
        println!("KILL_NOW");
        let _ = std::io::stdout().flush();
        let mut buf = String::new();
        let _ = std::io::stdin().read_line(&mut buf);
    }
    Ok(())
}

/// Deterministic crash recovery reconciler:
/// - `Prepared` -> Aborted (items returned to source_qty, escrow cleared).
/// - `InTransit` -> Settled (committed once to dest_qty, escrow cleared).
/// - `Settled` -> Idempotent no-op (no double settlement).
pub fn recover_escrow(dir: &Path) -> Result<EscrowRecoveryResult, AuthorityError> {
    let wal_rep = read_and_verify_wal(&dir.join("escrow.wal"), Some(GENESIS_PREV_HASH))
        .map_err(|e| AuthorityError::new(&e.code, e.message))?;
    let bytes = fs::read(dir.join("escrow-state.json"))
        .map_err(|e| AuthorityError::new("IO_ERROR", e.to_string()))?;
    let mut ledger: EscrowLedgerState = serde_json::from_slice(&bytes)
        .map_err(|e| AuthorityError::new("CORRUPT_ESCROW_STATE", e.to_string()))?;

    let mut final_state = EscrowState::Aborted;
    if let Some(m) = ledger.active_manifest.clone() {
        if !m.verify() {
            return Err(AuthorityError::new("CORRUPT_CARGO_MANIFEST", m.manifest_id));
        }
        match m.state {
            EscrowState::Prepared => {
                // Roll back cleanly to source
                ledger.source_qty += ledger.escrow_qty;
                ledger.escrow_qty = 0;
                let mut ab = m;
                ab.state = EscrowState::Aborted;
                ledger.active_manifest = Some(ab.seal());
                ledger.settled_txs.insert("tx:escrow:001".to_string(), EscrowState::Aborted);
                final_state = EscrowState::Aborted;
            }
            EscrowState::InTransit => {
                // Complete forward once to destination
                ledger.dest_qty += ledger.escrow_qty;
                ledger.escrow_qty = 0;
                let mut st = m;
                st.state = EscrowState::Settled;
                ledger.active_manifest = Some(st.seal());
                ledger.settled_txs.insert("tx:escrow:001".to_string(), EscrowState::Settled);
                final_state = EscrowState::Settled;
            }
            EscrowState::Settled => {
                final_state = EscrowState::Settled;
            }
            EscrowState::Aborted => {
                final_state = EscrowState::Aborted;
            }
        }
    }

    // Re-check duplicate settlement idempotency
    let pre_dup_sha = ledger.state_sha256();
    let double_settlement = ledger.dest_qty > TRANSFER_QTY || ledger.total_items() != INITIAL_SOURCE_QTY;
    atomic_write_bytes(
        &dir.join("escrow-state.json"),
        &serde_json::to_vec_pretty(&ledger).unwrap(),
    )
    .map_err(|e| AuthorityError::new(&e.code, e.message))?;

    Ok(EscrowRecoveryResult {
        final_state,
        source_qty: ledger.source_qty,
        dest_qty: ledger.dest_qty,
        escrow_qty: ledger.escrow_qty,
        total_items: ledger.total_items(),
        orphaned_escrow: ledger.escrow_qty != 0,
        double_settlement,
        conserved: ledger.total_items() == INITIAL_SOURCE_QTY && ledger.escrow_qty == 0,
        wal_frames_verified: wal_rep.frames.len(),
        state_sha256: pre_dup_sha,
    })
}
