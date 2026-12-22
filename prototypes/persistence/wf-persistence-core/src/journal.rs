use crate::state::{sha256_hex, PersistError, WorldOp};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;

pub const GENESIS_PREV_HASH: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalFrame {
    pub seq: u64,
    pub prev_hash: String,
    pub frame_hash: String,
    pub op: WorldOp,
}

impl WalFrame {
    pub fn build(seq: u64, prev_hash: &str, op: WorldOp) -> Self {
        let mut frame = Self {
            seq,
            prev_hash: prev_hash.to_string(),
            frame_hash: String::new(),
            op,
        };
        let raw = format!("{}|{}|{}", frame.seq, frame.prev_hash, frame.op.payload_sha256);
        frame.frame_hash = sha256_hex(raw.as_bytes());
        frame
    }

    pub fn verify(&self) -> bool {
        if !self.op.verify_payload() {
            return false;
        }
        let raw = format!("{}|{}|{}", self.seq, self.prev_hash, self.op.payload_sha256);
        self.frame_hash == sha256_hex(raw.as_bytes())
    }
}

pub fn fsync_dir(dir: &Path) {
    if let Ok(d) = File::open(dir) {
        let _ = d.sync_all();
    }
}

pub fn append_wal_frame(path: &Path, frame: &WalFrame, do_fsync: bool) -> Result<(), PersistError> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    let line = serde_json::to_string(frame).map_err(|e| PersistError::new("SERDE_ERROR", e.to_string()))?;
    file.write_all(line.as_bytes()).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    file.write_all(b"\n").map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    file.flush().map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    if do_fsync {
        file.sync_all().map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        if let Some(parent) = path.parent() {
            fsync_dir(parent);
        }
    }
    Ok(())
}

pub fn append_partial_torn_frame(path: &Path, frame: &WalFrame) -> Result<usize, PersistError> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    let line = serde_json::to_string(frame).map_err(|e| PersistError::new("SERDE_ERROR", e.to_string()))?;
    let cut = (line.len() / 2).max(1);
    file.write_all(&line.as_bytes()[..cut]).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    file.flush().map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    file.sync_all().map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    Ok(cut)
}

#[derive(Debug, Clone)]
pub struct ReplayResult {
    pub frames: Vec<WalFrame>,
    pub torn_tail_bytes_discarded: usize,
    pub last_seq: u64,
    pub last_hash: String,
}

/// Replays a hash-chained JSONL WAL file. A single incomplete trailing frame without newline
/// is safely discarded as a torn tail; any mid-file corruption or hash mismatch fails closed.
pub fn read_and_verify_wal(path: &Path, expected_start_hash: Option<&str>) -> Result<ReplayResult, PersistError> {
    if !path.exists() {
        return Ok(ReplayResult {
            frames: Vec::new(),
            torn_tail_bytes_discarded: 0,
            last_seq: 0,
            last_hash: expected_start_hash.unwrap_or(GENESIS_PREV_HASH).to_string(),
        });
    }
    let bytes = fs::read(path).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    if bytes.is_empty() {
        return Ok(ReplayResult {
            frames: Vec::new(),
            torn_tail_bytes_discarded: 0,
            last_seq: 0,
            last_hash: expected_start_hash.unwrap_or(GENESIS_PREV_HASH).to_string(),
        });
    }

    let mut frames: Vec<WalFrame> = Vec::new();
    let mut torn_tail_bytes_discarded = 0usize;
    let mut prev_hash = expected_start_hash.map(|s| s.to_string());
    let mut pos = 0usize;

    while pos < bytes.len() {
        match bytes[pos..].iter().position(|b| *b == b'\n') {
            Some(rel_nl) => {
                let slice = &bytes[pos..pos + rel_nl];
                pos += rel_nl + 1;
                if slice.is_empty() {
                    continue;
                }
                let frame: WalFrame = serde_json::from_slice(slice)
                    .map_err(|e| PersistError::new("CORRUPT_WAL_FRAME", format!("invalid JSON frame: {}", e)))?;
                if !frame.verify() {
                    return Err(PersistError::new(
                        "CORRUPT_WAL_HASH",
                        format!("frame seq {} hash mismatch", frame.seq),
                    ));
                }
                if let Some(ref exp_prev) = prev_hash {
                    if &frame.prev_hash != exp_prev {
                        return Err(PersistError::new(
                            "CORRUPT_WAL_CHAIN",
                            format!("frame seq {} prev_hash chain broken", frame.seq),
                        ));
                    }
                }
                prev_hash = Some(frame.frame_hash.clone());
                frames.push(frame);
            }
            None => {
                // Incomplete trailing bytes without newline: torn write from crash mid-append
                torn_tail_bytes_discarded = bytes.len() - pos;
                break;
            }
        }
    }

    let last_seq = frames.last().map(|f| f.seq).unwrap_or(0);
    let last_hash = prev_hash.unwrap_or_else(|| GENESIS_PREV_HASH.to_string());
    Ok(ReplayResult {
        frames,
        torn_tail_bytes_discarded,
        last_seq,
        last_hash,
    })
}
