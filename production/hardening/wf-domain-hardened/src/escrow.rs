use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use wf_handoff_core::{AuthorityError, EscrowState};
use wf_persistence_core::storage::atomic_write_bytes;
use wf_persistence_core::{
    append_wal_frame, read_and_verify_wal, sha256_hex, DurabilityClass, OpKind, WalFrame, WorldOp,
    GENESIS_PREV_HASH,
};

fn lp(s: &str) -> String {
    format!("{}:{}", s.len(), s)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardenedCargoManifest {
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

impl HardenedCargoManifest {
    /// Length-prefixed canonical framing prevents delimiter injection across fields.
    pub fn seal(mut self) -> Self {
        let state_str = match self.state {
            EscrowState::Prepared => "prepared",
            EscrowState::InTransit => "in_transit",
            EscrowState::Settled => "settled",
            EscrowState::Aborted => "aborted",
        };
        let qty_s = self.qty.to_string();
        let epoch_s = self.owner_epoch.to_string();
        let raw = format!(
            "{}{}{}{}{}{}{}{}{}{}",
            lp(&self.manifest_id),
            lp(&self.version),
            lp(&self.item_id),
            lp(&qty_s),
            lp(&self.owner_id),
            lp(&self.source_region),
            lp(&self.dest_region),
            lp(&epoch_s),
            lp(&self.tx_id),
            lp(state_str),
        );
        self.manifest_sha256 = sha256_hex(raw.as_bytes());
        self
    }

    pub fn verify(&self) -> bool {
        self.clone().seal().manifest_sha256 == self.manifest_sha256
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardenedEscrowLedger {
    pub initial_total: u64,
    pub source_qty: u64,
    pub dest_qty: u64,
    pub escrow_qty: u64,
    pub last_wal_seq: u64,
    pub last_wal_hash: String,
    pub settled_txs: BTreeMap<String, EscrowState>,
    pub active_manifest: Option<HardenedCargoManifest>,
}

impl HardenedEscrowLedger {
    pub fn new(initial_total: u64) -> Self {
        Self {
            initial_total,
            source_qty: initial_total,
            dest_qty: 0,
            escrow_qty: 0,
            last_wal_seq: 0,
            last_wal_hash: GENESIS_PREV_HASH.to_string(),
            settled_txs: BTreeMap::new(),
            active_manifest: None,
        }
    }

    pub fn total_items(&self) -> u64 {
        self.source_qty + self.dest_qty + self.escrow_qty
    }

    pub fn state_sha256(&self) -> String {
        sha256_hex(&serde_json::to_vec(self).unwrap_or_default())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardenedEscrowRecoveryResult {
    pub tx_id: String,
    pub item_id: String,
    pub final_state: EscrowState,
    pub source_qty: u64,
    pub dest_qty: u64,
    pub escrow_qty: u64,
    pub total_items: u64,
    pub orphaned_escrow: bool,
    pub double_settlement: bool,
    pub conserved: bool,
    pub wal_frames_verified: usize,
    pub wal_frames_replayed: usize,
    pub state_sha256: String,
}

fn encode_key(tx_id: &str, item_id: &str, phase: &str) -> String {
    format!("{}|{}|{}", tx_id, item_id, phase)
}

fn decode_key(key: &str) -> (String, String, String) {
    let mut it = key.splitn(3, '|');
    let tx_id = it.next().unwrap_or("tx:unknown").to_string();
    let item_id = it.next().unwrap_or("resource.iron_ore").to_string();
    let phase = it.next().unwrap_or("prep").to_string();
    (tx_id, item_id, phase)
}

fn append_and_maybe_write(
    dir: &Path,
    ledger: &mut HardenedEscrowLedger,
    op: WorldOp,
    write_state_file: bool,
) -> Result<(), AuthorityError> {
    let seq = ledger.last_wal_seq + 1;
    let frame = WalFrame::build(seq, &ledger.last_wal_hash, op);
    append_wal_frame(&dir.join("escrow.wal"), &frame, true)
        .map_err(|e| AuthorityError::new(&e.code, e.message))?;
    ledger.last_wal_seq = seq;
    ledger.last_wal_hash = frame.frame_hash;
    if write_state_file {
        atomic_write_bytes(
            &dir.join("escrow-state.json"),
            &serde_json::to_vec_pretty(ledger).unwrap(),
        )
        .map_err(|e| AuthorityError::new(&e.code, e.message))?;
    }
    Ok(())
}

/// Runs hardened escrow step up to named crash point; supports crashing STRICTLY between
/// `append_wal_frame` and `atomic_write_bytes(escrow-state.json)` and WAL-only recovery.
#[allow(clippy::too_many_arguments)]
pub fn run_hardened_escrow_crash_step(
    dir: &Path,
    point: &str,
    block_for_sigkill: bool,
    tx_id: &str,
    item_id: &str,
    initial_total: u64,
    transfer_qty: u64,
) -> Result<(), AuthorityError> {
    if transfer_qty > initial_total || transfer_qty == 0 {
        return Err(AuthorityError::new("INVALID_TRANSFER_QTY", format!("{} > {}", transfer_qty, initial_total)));
    }
    fs::create_dir_all(dir).map_err(|e| AuthorityError::new("IO_ERROR", e.to_string()))?;
    let mut ledger = HardenedEscrowLedger::new(initial_total);
    let base_manifest = HardenedCargoManifest {
        manifest_id: format!("manifest:{}", tx_id),
        version: "1.0".to_string(),
        item_id: item_id.to_string(),
        qty: transfer_qty,
        owner_id: "owner-1".to_string(),
        source_region: "reg:0_0".to_string(),
        dest_region: "reg:1_0".to_string(),
        owner_epoch: 2,
        tx_id: tx_id.to_string(),
        state: EscrowState::Prepared,
        manifest_sha256: String::new(),
    }
    .seal();

    // Seed initial durable baseline state file
    atomic_write_bytes(
        &dir.join("escrow-state.json"),
        &serde_json::to_vec_pretty(&ledger).unwrap(),
    )
    .map_err(|e| AuthorityError::new(&e.code, e.message))?;

    let mk_op = |suffix: &str, phase: &str, region: &str, rev: u64| {
        WorldOp::new(
            &format!("{}:{}", tx_id, suffix),
            DurabilityClass::Critical,
            region,
            OpKind::HandoffEscrow,
            &encode_key(tx_id, item_id, phase),
            transfer_qty,
            rev,
        )
    };

    match point {
        "before_prepare" => {}
        "after_prepare_before_transit" => {
            ledger.source_qty -= transfer_qty;
            ledger.escrow_qty += transfer_qty;
            ledger.active_manifest = Some(base_manifest.clone());
            append_and_maybe_write(dir, &mut ledger, mk_op("prep", "prep", "reg:0_0", 1), true)?;
        }
        "between_wal_and_state_write_prep" => {
            // Write WAL frame for prep WITHOUT updating escrow-state.json (simulates crash strictly inside window)
            let op = mk_op("prep", "prep", "reg:0_0", 1);
            append_and_maybe_write(dir, &mut ledger, op, false)?;
        }
        "mid_in_transit" => {
            ledger.source_qty -= transfer_qty;
            ledger.escrow_qty += transfer_qty;
            ledger.active_manifest = Some(base_manifest.clone());
            append_and_maybe_write(dir, &mut ledger, mk_op("prep", "prep", "reg:0_0", 1), true)?;

            let mut transit = base_manifest.clone();
            transit.state = EscrowState::InTransit;
            ledger.active_manifest = Some(transit.seal());
            append_and_maybe_write(dir, &mut ledger, mk_op("transit", "in_transit", "reg:0_0", 2), true)?;
        }
        "between_wal_and_state_write_transit" => {
            // Persist prep cleanly to both WAL and state, then write transit to WAL ONLY
            ledger.source_qty -= transfer_qty;
            ledger.escrow_qty += transfer_qty;
            ledger.active_manifest = Some(base_manifest.clone());
            append_and_maybe_write(dir, &mut ledger, mk_op("prep", "prep", "reg:0_0", 1), true)?;

            let op2 = mk_op("transit", "in_transit", "reg:0_0", 2);
            append_and_maybe_write(dir, &mut ledger, op2, false)?;
        }
        "missing_state_file_wal_only" => {
            ledger.source_qty -= transfer_qty;
            ledger.escrow_qty += transfer_qty;
            ledger.active_manifest = Some(base_manifest.clone());
            append_and_maybe_write(dir, &mut ledger, mk_op("prep", "prep", "reg:0_0", 1), false)?;
            append_and_maybe_write(dir, &mut ledger, mk_op("transit", "in_transit", "reg:0_0", 2), false)?;
            let _ = fs::remove_file(dir.join("escrow-state.json"));
        }
        "after_settle_ack" => {
            ledger.source_qty -= transfer_qty;
            ledger.escrow_qty += transfer_qty;
            ledger.active_manifest = Some(base_manifest.clone());
            append_and_maybe_write(dir, &mut ledger, mk_op("prep", "prep", "reg:0_0", 1), true)?;

            let mut transit = base_manifest.clone();
            transit.state = EscrowState::InTransit;
            ledger.active_manifest = Some(transit.seal());
            append_and_maybe_write(dir, &mut ledger, mk_op("transit", "in_transit", "reg:0_0", 2), true)?;

            ledger.escrow_qty -= transfer_qty;
            ledger.dest_qty += transfer_qty;
            let mut settled = base_manifest;
            settled.state = EscrowState::Settled;
            ledger.active_manifest = Some(settled.seal());
            ledger.settled_txs.insert(tx_id.to_string(), EscrowState::Settled);
            append_and_maybe_write(dir, &mut ledger, mk_op("settle", "settled", "reg:1_0", 3), true)?;
            println!("ACKED:{}", tx_id);
            let _ = std::io::stdout().flush();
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

/// Hardened crash recovery reconciler:
/// - Verifies `escrow.wal` hash chain anchored to GENESIS_PREV_HASH.
/// - Reconstructs default ledger when `escrow-state.json` is missing but WAL frames exist.
/// - Replays every WAL frame with `seq > ledger.last_wal_seq` BEFORE reconciliation.
/// - Verifies manifest SHA-256 and `manifest.qty == ledger.escrow_qty` for active transfers.
/// - Appends a durable recovery frame to `escrow.wal` if state changed, then atomically writes state JSON.
pub fn recover_escrow_hardened(
    dir: &Path,
    fallback_initial_total: u64,
) -> Result<HardenedEscrowRecoveryResult, AuthorityError> {
    let wal_rep = read_and_verify_wal(&dir.join("escrow.wal"), Some(GENESIS_PREV_HASH))
        .map_err(|e| AuthorityError::new(&e.code, e.message))?;

    let state_path = dir.join("escrow-state.json");
    let mut ledger: HardenedEscrowLedger = if state_path.exists() {
        let bytes = fs::read(&state_path).map_err(|e| AuthorityError::new("IO_ERROR", e.to_string()))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| AuthorityError::new("CORRUPT_ESCROW_STATE", e.to_string()))?
    } else if !wal_rep.frames.is_empty() {
        HardenedEscrowLedger::new(fallback_initial_total)
    } else {
        return Err(AuthorityError::new("MISSING_ESCROW_STATE_AND_WAL", dir.display().to_string()));
    };

    // 1. Replay any WAL frames newer than state JSON
    let mut replayed = 0usize;
    let mut last_tx_id = "tx:none".to_string();
    let mut last_item_id = "none".to_string();
    for frame in &wal_rep.frames {
        if frame.seq <= ledger.last_wal_seq {
            continue;
        }
        let (tx_id, item_id, phase) = decode_key(&frame.op.key);
        last_tx_id = tx_id.clone();
        last_item_id = item_id.clone();
        let qty = frame.op.value;
        match phase.as_str() {
            "prep" => {
                if ledger.source_qty >= qty && ledger.active_manifest.is_none() {
                    ledger.source_qty -= qty;
                    ledger.escrow_qty += qty;
                    let m = HardenedCargoManifest {
                        manifest_id: format!("manifest:{}", tx_id),
                        version: "1.0".to_string(),
                        item_id: item_id.clone(),
                        qty,
                        owner_id: "owner-1".to_string(),
                        source_region: "reg:0_0".to_string(),
                        dest_region: "reg:1_0".to_string(),
                        owner_epoch: 2,
                        tx_id: tx_id.clone(),
                        state: EscrowState::Prepared,
                        manifest_sha256: String::new(),
                    }
                    .seal();
                    ledger.active_manifest = Some(m);
                }
            }
            "in_transit" => {
                if let Some(mut m) = ledger.active_manifest.clone() {
                    if m.tx_id == tx_id && m.state == EscrowState::Prepared {
                        m.state = EscrowState::InTransit;
                        ledger.active_manifest = Some(m.seal());
                    }
                }
            }
            "settled" => {
                if ledger.escrow_qty >= qty && ledger.settled_txs.get(&tx_id) != Some(&EscrowState::Settled) {
                    ledger.escrow_qty -= qty;
                    ledger.dest_qty += qty;
                    ledger.settled_txs.insert(tx_id.clone(), EscrowState::Settled);
                    if let Some(mut m) = ledger.active_manifest.clone() {
                        m.state = EscrowState::Settled;
                        ledger.active_manifest = Some(m.seal());
                    }
                }
            }
            "aborted" => {
                if ledger.escrow_qty >= qty && ledger.settled_txs.get(&tx_id) != Some(&EscrowState::Aborted) {
                    ledger.escrow_qty -= qty;
                    ledger.source_qty += qty;
                    ledger.settled_txs.insert(tx_id.clone(), EscrowState::Aborted);
                    if let Some(mut m) = ledger.active_manifest.clone() {
                        m.state = EscrowState::Aborted;
                        ledger.active_manifest = Some(m.seal());
                    }
                }
            }
            _ => {}
        }
        ledger.last_wal_seq = frame.seq;
        ledger.last_wal_hash = frame.frame_hash.clone();
        replayed += 1;
    }

    // 2. Validate active manifest & reconcile non-terminal state
    let mut final_state = EscrowState::Aborted;
    let mut state_mutated = false;
    if let Some(m) = ledger.active_manifest.clone() {
        if !m.verify() {
            return Err(AuthorityError::new("CORRUPT_CARGO_MANIFEST", m.manifest_id));
        }
        last_tx_id = m.tx_id.clone();
        last_item_id = m.item_id.clone();
        match m.state {
            EscrowState::Prepared => {
                if m.qty != ledger.escrow_qty {
                    return Err(AuthorityError::new(
                        "ESCROW_QTY_MANIFEST_MISMATCH",
                        format!("manifest={} escrow={}", m.qty, ledger.escrow_qty),
                    ));
                }
                ledger.source_qty += ledger.escrow_qty;
                ledger.escrow_qty = 0;
                let mut ab = m.clone();
                ab.state = EscrowState::Aborted;
                ledger.active_manifest = Some(ab.seal());
                ledger.settled_txs.insert(m.tx_id.clone(), EscrowState::Aborted);
                final_state = EscrowState::Aborted;
                let rec_op = WorldOp::new(
                    &format!("{}:recover_abort", m.tx_id),
                    DurabilityClass::Critical,
                    "reg:0_0",
                    OpKind::HandoffEscrow,
                    &encode_key(&m.tx_id, &m.item_id, "aborted"),
                    m.qty,
                    ledger.last_wal_seq + 1,
                );
                append_and_maybe_write(dir, &mut ledger, rec_op, false)?;
                state_mutated = true;
            }
            EscrowState::InTransit => {
                if m.qty != ledger.escrow_qty {
                    return Err(AuthorityError::new(
                        "ESCROW_QTY_MANIFEST_MISMATCH",
                        format!("manifest={} escrow={}", m.qty, ledger.escrow_qty),
                    ));
                }
                ledger.dest_qty += ledger.escrow_qty;
                ledger.escrow_qty = 0;
                let mut st = m.clone();
                st.state = EscrowState::Settled;
                ledger.active_manifest = Some(st.seal());
                ledger.settled_txs.insert(m.tx_id.clone(), EscrowState::Settled);
                final_state = EscrowState::Settled;
                let rec_op = WorldOp::new(
                    &format!("{}:recover_settle", m.tx_id),
                    DurabilityClass::Critical,
                    "reg:1_0",
                    OpKind::HandoffEscrow,
                    &encode_key(&m.tx_id, &m.item_id, "settled"),
                    m.qty,
                    ledger.last_wal_seq + 1,
                );
                append_and_maybe_write(dir, &mut ledger, rec_op, false)?;
                state_mutated = true;
            }
            EscrowState::Settled => {
                final_state = EscrowState::Settled;
            }
            EscrowState::Aborted => {
                final_state = EscrowState::Aborted;
            }
        }
    }

    let expected_dest = match (&ledger.active_manifest, final_state) {
        (Some(m), EscrowState::Settled) => m.qty,
        _ => 0,
    };
    let double_settlement = ledger.dest_qty != expected_dest || ledger.total_items() != ledger.initial_total;

    if state_mutated || replayed > 0 || !state_path.exists() {
        atomic_write_bytes(&state_path, &serde_json::to_vec_pretty(&ledger).unwrap())
            .map_err(|e| AuthorityError::new(&e.code, e.message))?;
    }

    Ok(HardenedEscrowRecoveryResult {
        tx_id: last_tx_id,
        item_id: last_item_id,
        final_state,
        source_qty: ledger.source_qty,
        dest_qty: ledger.dest_qty,
        escrow_qty: ledger.escrow_qty,
        total_items: ledger.total_items(),
        orphaned_escrow: ledger.escrow_qty != 0,
        double_settlement,
        conserved: ledger.total_items() == ledger.initial_total && ledger.escrow_qty == 0,
        wal_frames_verified: wal_rep.frames.len(),
        wal_frames_replayed: replayed,
        state_sha256: ledger.state_sha256(),
    })
}
