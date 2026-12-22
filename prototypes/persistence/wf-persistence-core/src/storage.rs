use crate::journal::{
    append_partial_torn_frame, append_wal_frame, fsync_dir, read_and_verify_wal, WalFrame,
    GENESIS_PREV_HASH,
};
use crate::state::{
    sha256_hex, DurabilityClass, OpKind, PersistError, PersistedWorldState, WorldOp,
    EXPECTED_CATALOG_SHA256,
};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StorageLayout {
    SnapshotPlusWal,
    RegionShardedWal,
    FullSnapshotAtomic,
}

impl StorageLayout {
    pub fn parse(s: &str) -> Result<Self, PersistError> {
        match s {
            "SNAPSHOT_PLUS_WAL" => Ok(StorageLayout::SnapshotPlusWal),
            "REGION_SHARDED_WAL" => Ok(StorageLayout::RegionShardedWal),
            "FULL_SNAPSHOT_ATOMIC" => Ok(StorageLayout::FullSnapshotAtomic),
            other => Err(PersistError::new("UNKNOWN_LAYOUT", other)),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            StorageLayout::SnapshotPlusWal => "SNAPSHOT_PLUS_WAL",
            StorageLayout::RegionShardedWal => "REGION_SHARDED_WAL",
            StorageLayout::FullSnapshotAtomic => "FULL_SNAPSHOT_ATOMIC",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotEnvelope {
    pub schema_version: String,
    pub wal_seq: u64,
    pub wal_hash: String,
    pub state_sha256: String,
    pub envelope_sha256: String,
    pub state: PersistedWorldState,
}

impl SnapshotEnvelope {
    pub fn seal(state: PersistedWorldState, wal_seq: u64, wal_hash: &str) -> Self {
        let state_sha = state.canonical_sha256();
        let raw = format!("{}|{}|{}|{}", state.metadata.schema_version, wal_seq, wal_hash, state_sha);
        Self {
            schema_version: state.metadata.schema_version.clone(),
            wal_seq,
            wal_hash: wal_hash.to_string(),
            state_sha256: state_sha,
            envelope_sha256: sha256_hex(raw.as_bytes()),
            state,
        }
    }

    pub fn verify(&self) -> Result<(), PersistError> {
        let actual_state_sha = self.state.canonical_sha256();
        if actual_state_sha != self.state_sha256 {
            return Err(PersistError::new("CORRUPT_SNAPSHOT", "state_sha256 mismatch"));
        }
        let raw = format!("{}|{}|{}|{}", self.schema_version, self.wal_seq, self.wal_hash, self.state_sha256);
        if self.envelope_sha256 != sha256_hex(raw.as_bytes()) {
            return Err(PersistError::new("CORRUPT_SNAPSHOT", "envelope_sha256 mismatch"));
        }
        Ok(())
    }
}

pub fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> Result<(), PersistError> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = File::create(&tmp).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        f.write_all(bytes).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        f.flush().map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        f.sync_all().map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    if let Some(parent) = path.parent() {
        fsync_dir(parent);
    }
    Ok(())
}

pub fn write_snapshot(path: &Path, env: &SnapshotEnvelope) -> Result<usize, PersistError> {
    let bytes = serde_json::to_vec_pretty(env).map_err(|e| PersistError::new("SERDE_ERROR", e.to_string()))?;
    atomic_write_bytes(path, &bytes)?;
    Ok(bytes.len())
}

pub fn read_snapshot(path: &Path) -> Result<SnapshotEnvelope, PersistError> {
    let bytes = fs::read(path).map_err(|e| PersistError::new("CORRUPT_SNAPSHOT", e.to_string()))?;
    let env: SnapshotEnvelope = serde_json::from_slice(&bytes)
        .map_err(|e| PersistError::new("CORRUPT_SNAPSHOT", format!("parse error: {}", e)))?;
    env.verify()?;
    Ok(env)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryReport {
    pub layout: String,
    pub schema_version: String,
    pub revision: u64,
    pub committed_tx_ids: Vec<String>,
    pub torn_tail_bytes_discarded: usize,
    pub state_sha256: String,
    pub replayed_frames: usize,
    pub duplicate_frames_skipped: usize,
}

fn wal_paths(layout: StorageLayout, dir: &Path) -> Vec<std::path::PathBuf> {
    match layout {
        StorageLayout::SnapshotPlusWal => vec![dir.join("journal.wal")],
        StorageLayout::RegionShardedWal => vec![
            dir.join("wal_reg_0_0.wal"),
            dir.join("wal_reg_1_0.wal"),
        ],
        StorageLayout::FullSnapshotAtomic => vec![],
    }
}

pub fn recover_layout(layout: StorageLayout, dir: &Path) -> Result<(PersistedWorldState, RecoveryReport), PersistError> {
    let snap_path = dir.join("snapshot.json");
    let snap = read_snapshot(&snap_path)?;
    let snap_schema = snap.schema_version;
    let snap_wal_seq = snap.wal_seq;
    let snap_wal_hash = snap.wal_hash;
    let mut state = snap.state;
    let mut total_torn = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;

    for wp in wal_paths(layout, dir) {
        let rep = read_and_verify_wal(&wp, None)?;
        if layout == StorageLayout::SnapshotPlusWal {
            if let Some(first) = rep.frames.first() {
                if first.seq == 1 && first.prev_hash != GENESIS_PREV_HASH {
                    return Err(PersistError::new("CORRUPT_WAL_CHAIN", "uncompacted WAL genesis mismatch"));
                }
                if first.seq > snap_wal_seq + 1 {
                    return Err(PersistError::new("CORRUPT_WAL_CHAIN", "missing WAL frame after snapshot"));
                }
                if snap_wal_seq > 0 && first.seq == snap_wal_seq + 1 && first.prev_hash != snap_wal_hash {
                    return Err(PersistError::new("CORRUPT_WAL_CHAIN", "compacted WAL prev_hash does not match snapshot"));
                }
            }
        }
        total_torn += rep.torn_tail_bytes_discarded;
        for frame in rep.frames {
            match state.apply_op(&frame.op)? {
                true => replayed += 1,
                false => skipped += 1,
            }
        }
    }

    let committed: Vec<String> = state.applied_ops_log.iter().cloned().collect();
    let state_sha = state.canonical_sha256();
    Ok((
        state,
        RecoveryReport {
            layout: layout.as_str().to_string(),
            schema_version: snap_schema,
            revision: committed.len() as u64,
            committed_tx_ids: committed,
            torn_tail_bytes_discarded: total_torn,
            state_sha256: state_sha,
            replayed_frames: replayed,
            duplicate_frames_skipped: skipped,
        },
    ))
}

fn target_wal(layout: StorageLayout, dir: &Path, region_id: &str) -> std::path::PathBuf {
    match layout {
        StorageLayout::SnapshotPlusWal => dir.join("journal.wal"),
        StorageLayout::RegionShardedWal => {
            if region_id == "reg:1_0" {
                dir.join("wal_reg_1_0.wal")
            } else {
                dir.join("wal_reg_0_0.wal")
            }
        }
        StorageLayout::FullSnapshotAtomic => dir.join("snapshot.json"),
    }
}

pub fn commit_op(
    layout: StorageLayout,
    dir: &Path,
    state: &mut PersistedWorldState,
    prev_hash: &mut String,
    seq: &mut u64,
    op: WorldOp,
    do_fsync: bool,
) -> Result<bool, PersistError> {
    match layout {
        StorageLayout::FullSnapshotAtomic => {
            let applied = state.apply_op(&op)?;
            if applied {
                *seq += 1;
                let env = SnapshotEnvelope::seal(state.clone(), *seq, prev_hash);
                write_snapshot(&dir.join("snapshot.json"), &env)?;
            }
            Ok(applied)
        }
        StorageLayout::SnapshotPlusWal | StorageLayout::RegionShardedWal => {
            let wp = target_wal(layout, dir, &op.region_id);
            let next_seq = *seq + 1;
            let frame_prev = if layout == StorageLayout::RegionShardedWal {
                read_and_verify_wal(&wp, None)?.last_hash
            } else {
                prev_hash.clone()
            };
            let frame = WalFrame::build(next_seq, &frame_prev, op.clone());
            append_wal_frame(&wp, &frame, do_fsync)?;
            let applied = state.apply_op(&op)?;
            *seq = next_seq;
            if layout == StorageLayout::SnapshotPlusWal {
                *prev_hash = frame.frame_hash;
            }
            Ok(applied)
        }
    }
}

pub fn sample_ops() -> (WorldOp, WorldOp, WorldOp) {
    let op0 = WorldOp::new("tx:op0", DurabilityClass::Critical, "reg:0_0", OpKind::ExtractDeposit, "dep:r0_0:iron_ore", 4, 0);
    let op1 = WorldOp::new("tx:op1", DurabilityClass::Critical, "reg:0_0", OpKind::CompleteMachine, "machine:smelter:0", 2, 1);
    let op2 = WorldOp::new("tx:op2", DurabilityClass::Critical, "reg:1_0", OpKind::PlaceStructure, "struct:storage:1", 1, 2);
    (op0, op1, op2)
}

pub fn expected_prefix_sha(count: usize) -> String {
    let mut s = PersistedWorldState::initial(EXPECTED_CATALOG_SHA256);
    let (op0, op1, op2) = sample_ops();
    let list = [op0, op1, op2];
    for op in list.iter().take(count) {
        s.apply_op(op).unwrap();
    }
    s.canonical_sha256()
}

/// Runs up to the named crash point, flushes "KILL_NOW\n" to stdout, and blocks on stdin
/// so the parent harness sends a real OS SIGKILL.
pub fn run_crash_step(layout: StorageLayout, dir: &Path, crash_point: &str, block_for_sigkill: bool) -> Result<(), PersistError> {
    fs::create_dir_all(dir).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    let mut state = PersistedWorldState::initial(EXPECTED_CATALOG_SHA256);
    let mut prev_hash = GENESIS_PREV_HASH.to_string();
    let mut seq = 0u64;

    // Seed initial snapshot at revision 0
    write_snapshot(&dir.join("snapshot.json"), &SnapshotEnvelope::seal(state.clone(), 0, GENESIS_PREV_HASH))?;
    let (op0, op1, op2) = sample_ops();

    // Commit op0 durably across all crash points
    commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op0.clone(), true)?;

    match crash_point {
        "before_reservation" => {
            // op0 committed; op1 not even reserved
        }
        "after_reservation_before_append" => {
            // write intent file only; WAL untouched
            let res_path = dir.join("reservation.intent");
            fs::write(&res_path, serde_json::to_vec(&op1).unwrap()).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        }
        "mid_journal_append_partial_frame" => {
            if layout == StorageLayout::FullSnapshotAtomic {
                let tmp = dir.join("snapshot.tmp");
                fs::write(&tmp, b"{\"partial\":true").map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
            } else {
                let wp = target_wal(layout, dir, &op1.region_id);
                let frame_prev = read_and_verify_wal(&wp, None)?.last_hash;
                let partial = WalFrame::build(seq + 1, &frame_prev, op1.clone());
                let _ = append_partial_torn_frame(&wp, &partial)?;
            }
        }
        "after_append_before_fsync" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1.clone(), false)?;
        }
        "after_durable_commit_before_ack" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1.clone(), true)?;
        }
        "after_ack" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1.clone(), true)?;
            println!("ACKED:tx:op1");
            let _ = std::io::stdout().flush();
        }
        "mid_snapshot_tmp_write" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1.clone(), true)?;
            let tmp = dir.join("snapshot.tmp");
            fs::write(&tmp, b"{\"incomplete_snapshot\":1").map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        }
        "after_snapshot_before_compaction" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1.clone(), true)?;
            write_snapshot(&dir.join("snapshot.json"), &SnapshotEnvelope::seal(state.clone(), seq, &prev_hash))?;
            // Intentionally leave WAL uncompacted so recovery must skip op0 & op1 idempotently!
        }
        "after_compaction" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1.clone(), true)?;
            write_snapshot(&dir.join("snapshot.json"), &SnapshotEnvelope::seal(state.clone(), seq, &prev_hash))?;
            for wp in wal_paths(layout, dir) {
                let _ = fs::remove_file(wp);
            }
            fsync_dir(dir);
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op2.clone(), true)?;
            println!("ACKED:tx:op2");
            let _ = std::io::stdout().flush();
        }
        other => return Err(PersistError::new("UNKNOWN_CRASH_POINT", other)),
    }

    if block_for_sigkill {
        println!("KILL_NOW");
        let _ = std::io::stdout().flush();
        let mut buf = String::new();
        let _ = std::io::stdin().read_line(&mut buf);
    }
    Ok(())
}

/// RC-R-007 specific 2-op snapshot+journal crash-boundary driver.
pub fn run_rc_r007_step(dir: &Path, boundary: &str, block_for_sigkill: bool) -> Result<(), PersistError> {
    fs::create_dir_all(dir).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    let layout = StorageLayout::SnapshotPlusWal;
    let mut state = PersistedWorldState::initial(EXPECTED_CATALOG_SHA256);
    let mut prev_hash = GENESIS_PREV_HASH.to_string();
    let mut seq = 0u64;
    write_snapshot(&dir.join("snapshot.json"), &SnapshotEnvelope::seal(state.clone(), 0, GENESIS_PREV_HASH))?;
    let (op1, op2, _) = sample_ops();

    match boundary {
        "after_op1_before_op2" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1, true)?;
            println!("ACKED:tx:op0");
        }
        "mid_op2_partial" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1, true)?;
            println!("ACKED:tx:op0");
            let wp = dir.join("journal.wal");
            let frame = WalFrame::build(seq + 1, &prev_hash, op2);
            let _ = append_partial_torn_frame(&wp, &frame)?;
        }
        "after_op2_commit_before_ack" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1, true)?;
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op2, true)?;
            println!("ACKED:tx:op0");
        }
        "after_op2_ack" => {
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op1, true)?;
            commit_op(layout, dir, &mut state, &mut prev_hash, &mut seq, op2, true)?;
            println!("ACKED:tx:op0,tx:op1");
        }
        other => return Err(PersistError::new("UNKNOWN_BOUNDARY", other)),
    }
    let _ = std::io::stdout().flush();
    if block_for_sigkill {
        println!("KILL_NOW");
        let _ = std::io::stdout().flush();
        let mut buf = String::new();
        let _ = std::io::stdin().read_line(&mut buf);
    }
    Ok(())
}
