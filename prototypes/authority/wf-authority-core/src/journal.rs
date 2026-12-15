use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::envelope::{CommandReceipt, DenialCode};
use crate::identity::hex_digest;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub seq: u64,
    pub idempotency_key: String,
    pub actor_player_id: String,
    pub request_id: String,
    pub accepted: bool,
    pub denial_reason: Option<DenialCode>,
    pub pre_revision: u64,
    pub post_revision: u64,
    pub pre_state_digest: String,
    pub post_state_digest: String,
    pub prev_chain_digest: String,
    pub entry_chain_digest: String,
    pub durable_committed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionJournal {
    pub chain_head_digest: String,
    pub entries: Vec<JournalEntry>,
}

impl Default for TransactionJournal {
    fn default() -> Self {
        Self::new()
    }
}

fn hash_entry_fields(
    prev_chain_digest: &str,
    seq: u64,
    idempotency_key: &str,
    accepted: bool,
    denial_reason: &Option<DenialCode>,
    pre_revision: u64,
    post_revision: u64,
    pre_state_digest: &str,
    post_state_digest: &str,
    durable_committed: bool,
    detail: &str,
) -> String {
    let mut h = Sha256::new();
    h.update(prev_chain_digest.as_bytes());
    h.update(b"|");
    h.update(seq.to_be_bytes());
    h.update(b"|");
    h.update(idempotency_key.as_bytes());
    h.update(b"|");
    h.update([u8::from(accepted)]);
    h.update(b"|");
    let denial_bytes = serde_json::to_vec(denial_reason).unwrap_or_default();
    h.update((denial_bytes.len() as u32).to_be_bytes());
    h.update(&denial_bytes);
    h.update(pre_revision.to_be_bytes());
    h.update(post_revision.to_be_bytes());
    h.update(pre_state_digest.as_bytes());
    h.update(b"|");
    h.update(post_state_digest.as_bytes());
    h.update(b"|");
    h.update([u8::from(durable_committed)]);
    h.update((detail.len() as u32).to_be_bytes());
    h.update(detail.as_bytes());
    hex_digest(h.finalize().as_slice())
}

impl TransactionJournal {
    pub fn new() -> Self {
        Self {
            chain_head_digest: "0".repeat(64),
            entries: Vec::new(),
        }
    }

    pub fn append_from_receipt(
        &mut self,
        receipt: &CommandReceipt,
        pre_state_digest: &str,
        post_state_digest: &str,
    ) -> JournalEntry {
        let seq = (self.entries.len() as u64) + 1;
        let idem_key = format!("({},{})", receipt.actor_player_id, receipt.request_id);
        let prev = self.chain_head_digest.clone();
        let entry_digest = hash_entry_fields(
            &prev,
            seq,
            &idem_key,
            receipt.accepted,
            &receipt.denial_reason,
            receipt.pre_revision,
            receipt.post_revision,
            pre_state_digest,
            post_state_digest,
            receipt.durable_committed,
            &receipt.detail,
        );

        let entry = JournalEntry {
            seq,
            idempotency_key: idem_key,
            actor_player_id: receipt.actor_player_id.clone(),
            request_id: receipt.request_id.clone(),
            accepted: receipt.accepted,
            denial_reason: receipt.denial_reason.clone(),
            pre_revision: receipt.pre_revision,
            post_revision: receipt.post_revision,
            pre_state_digest: pre_state_digest.to_string(),
            post_state_digest: post_state_digest.to_string(),
            prev_chain_digest: prev,
            entry_chain_digest: entry_digest.clone(),
            durable_committed: receipt.durable_committed,
            detail: receipt.detail.clone(),
        };
        self.chain_head_digest = entry_digest;
        self.entries.push(entry.clone());
        entry
    }

    pub fn verify_chain(&self) -> bool {
        let mut expected_prev = "0".repeat(64);
        for (idx, e) in self.entries.iter().enumerate() {
            if e.seq != (idx as u64) + 1 || e.prev_chain_digest != expected_prev {
                return false;
            }
            if e.accepted && !e.durable_committed {
                return false;
            }
            let recomputed = hash_entry_fields(
                &expected_prev,
                e.seq,
                &e.idempotency_key,
                e.accepted,
                &e.denial_reason,
                e.pre_revision,
                e.post_revision,
                &e.pre_state_digest,
                &e.post_state_digest,
                e.durable_committed,
                &e.detail,
            );
            if recomputed != e.entry_chain_digest {
                return false;
            }
            expected_prev = e.entry_chain_digest.clone();
        }
        expected_prev == self.chain_head_digest
    }
}
