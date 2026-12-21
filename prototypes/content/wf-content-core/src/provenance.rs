use crate::catalog::canonical_sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceKind {
    Craft,
    Transfer,
    Trade,
    TheftReport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditRole {
    AuthorizedAuditor,
    UnauthorizedPlayer,
    Anonymous,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceError {
    pub code: String,
    pub message: String,
}

impl ProvenanceError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceEntry {
    pub seq: u64,
    pub op_id: String,
    pub kind: ProvenanceKind,
    pub item_id: String,
    pub qty: u64,
    pub from_actor: String,
    pub to_actor: String,
    pub origin_op_id: String,
    pub prev_hash: String,
    pub entry_hash: String,
    /// Sensitive metadata stored server-side ONLY; never emitted in AuditTrace.
    #[serde(skip_serializing)]
    pub private_session_secret: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicAuditEvent {
    pub seq: u64,
    pub op_id: String,
    pub kind: ProvenanceKind,
    pub item_id: String,
    pub qty: u64,
    pub from_actor: String,
    pub to_actor: String,
    pub origin_op_id: String,
    pub entry_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditTrace {
    pub origin_op_id: String,
    pub item_id: String,
    pub owner_chain: Vec<String>,
    pub operation_ids: Vec<String>,
    pub events: Vec<PublicAuditEvent>,
    pub private_fields_redacted: bool,
    pub chain_verified: bool,
}

#[derive(Debug, Default, Clone)]
pub struct ProvenanceLog {
    entries: Vec<ProvenanceEntry>,
    seen_ops: BTreeSet<String>,
}

impl ProvenanceLog {
    pub fn new() -> Self {
        Self::default()
    }

    fn compute_hash(
        seq: u64,
        op_id: &str,
        kind: ProvenanceKind,
        item_id: &str,
        qty: u64,
        from_actor: &str,
        to_actor: &str,
        origin_op_id: &str,
        prev_hash: &str,
    ) -> String {
        let payload = format!(
            "{}|{}|{:?}|{}|{}|{}|{}|{}|{}",
            seq, op_id, kind, item_id, qty, from_actor, to_actor, origin_op_id, prev_hash
        );
        canonical_sha256_hex(payload.as_bytes())
    }

    pub fn append(
        &mut self,
        op_id: &str,
        kind: ProvenanceKind,
        item_id: &str,
        qty: u64,
        from_actor: &str,
        to_actor: &str,
        origin_op_id: &str,
        private_session_secret: &str,
    ) -> Result<String, ProvenanceError> {
        if self.seen_ops.contains(op_id) {
            return Err(ProvenanceError::new(
                "DUPLICATE_PROVENANCE_OP",
                format!("duplicate provenance op_id '{}'", op_id),
            ));
        }
        let seq = (self.entries.len() as u64) + 1;
        let prev_hash = self
            .entries
            .last()
            .map(|e| e.entry_hash.clone())
            .unwrap_or_else(|| "0".repeat(64));
        let entry_hash = Self::compute_hash(
            seq,
            op_id,
            kind,
            item_id,
            qty,
            from_actor,
            to_actor,
            origin_op_id,
            &prev_hash,
        );
        self.seen_ops.insert(op_id.to_string());
        self.entries.push(ProvenanceEntry {
            seq,
            op_id: op_id.to_string(),
            kind,
            item_id: item_id.to_string(),
            qty,
            from_actor: from_actor.to_string(),
            to_actor: to_actor.to_string(),
            origin_op_id: origin_op_id.to_string(),
            prev_hash,
            entry_hash: entry_hash.clone(),
            private_session_secret: private_session_secret.to_string(),
        });
        Ok(entry_hash)
    }

    pub fn drop_middle_for_test(&mut self, index: usize) {
        if index < self.entries.len() {
            self.entries.remove(index);
        }
    }

    pub fn verify_chain(&self) -> Result<(), ProvenanceError> {
        let mut expected_seq = 1u64;
        let mut expected_prev = "0".repeat(64);
        let mut seen = BTreeSet::new();
        for e in &self.entries {
            if !seen.insert(e.op_id.clone()) {
                return Err(ProvenanceError::new(
                    "DUPLICATE_PROVENANCE_OP",
                    format!("duplicate op_id '{}' in provenance log", e.op_id),
                ));
            }
            if e.seq != expected_seq || e.prev_hash != expected_prev {
                return Err(ProvenanceError::new(
                    "MISSING_PROVENANCE_EVENT",
                    format!(
                        "chain gap detected at seq={} (expected {}), prev_hash mismatch",
                        e.seq, expected_seq
                    ),
                ));
            }
            let recomputed = Self::compute_hash(
                e.seq,
                &e.op_id,
                e.kind,
                &e.item_id,
                e.qty,
                &e.from_actor,
                &e.to_actor,
                &e.origin_op_id,
                &e.prev_hash,
            );
            if recomputed != e.entry_hash {
                return Err(ProvenanceError::new(
                    "PROVENANCE_HASH_TAMPERED",
                    format!("hash mismatch at seq={}", e.seq),
                ));
            }
            expected_seq += 1;
            expected_prev = e.entry_hash.clone();
        }
        Ok(())
    }

    pub fn audit_trace(&self, role: AuditRole, origin_op_id: &str) -> Result<AuditTrace, ProvenanceError> {
        if role != AuditRole::AuthorizedAuditor {
            return Err(ProvenanceError::new(
                "UNAUTHORIZED_AUDIT_ACCESS",
                format!("role {:?} is not permitted to inspect provenance traces", role),
            ));
        }
        self.verify_chain()?;
        let mut events = Vec::new();
        let mut owner_chain = Vec::new();
        let mut op_ids = Vec::new();
        let mut item_id = String::new();
        for e in &self.entries {
            if e.origin_op_id == origin_op_id {
                if item_id.is_empty() {
                    item_id = e.item_id.clone();
                }
                if owner_chain.is_empty() {
                    owner_chain.push(e.from_actor.clone());
                }
                if owner_chain.last().map(|s| s.as_str()) != Some(&e.to_actor) {
                    owner_chain.push(e.to_actor.clone());
                }
                op_ids.push(e.op_id.clone());
                events.push(PublicAuditEvent {
                    seq: e.seq,
                    op_id: e.op_id.clone(),
                    kind: e.kind,
                    item_id: e.item_id.clone(),
                    qty: e.qty,
                    from_actor: e.from_actor.clone(),
                    to_actor: e.to_actor.clone(),
                    origin_op_id: e.origin_op_id.clone(),
                    entry_hash: e.entry_hash.clone(),
                });
            }
        }
        if events.is_empty() {
            return Err(ProvenanceError::new(
                "ORIGIN_NOT_FOUND",
                format!("no provenance events found for origin '{}'", origin_op_id),
            ));
        }
        Ok(AuditTrace {
            origin_op_id: origin_op_id.to_string(),
            item_id,
            owner_chain,
            operation_ids: op_ids,
            events,
            private_fields_redacted: true,
            chain_verified: true,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RcR100Report {
    pub schema_version: String,
    pub case_id: String,
    pub owner_wp: String,
    pub gate: String,
    pub owner_phase_scope: String,
    pub later_clause_phases: Vec<String>,
    pub verdict: String,
    pub private_leakage_detected: bool,
    pub negative_controls_rejected: BTreeSet<String>,
    pub trace: AuditTrace,
}

pub fn run_rc_r100_provenance(inject_negative: &str) -> Result<RcR100Report, ProvenanceError> {
    let secret_ip = "PRIVATE_IP_203.0.113.42_SESSION_NONCE_XYZ999";
    let mut log = ProvenanceLog::new();
    log.append(
        "op-craft-001",
        ProvenanceKind::Craft,
        "component.basic_circuit",
        2,
        "machine.assembler.01",
        "player.alice",
        "op-craft-001",
        secret_ip,
    )?;
    log.append(
        "op-transfer-002",
        ProvenanceKind::Transfer,
        "component.basic_circuit",
        2,
        "player.alice",
        "storage.guild_vault",
        "op-craft-001",
        "PRIVATE_TOKEN_STORAGE_888",
    )?;
    log.append(
        "op-trade-003",
        ProvenanceKind::Trade,
        "component.basic_circuit",
        2,
        "storage.guild_vault",
        "player.bob",
        "op-craft-001",
        "PRIVATE_IP_198.51.100.7_TRADE",
    )?;
    log.append(
        "op-theft-004",
        ProvenanceKind::TheftReport,
        "component.basic_circuit",
        2,
        "player.bob",
        "player.eve",
        "op-craft-001",
        "PRIVATE_IP_192.0.2.15_REPORT",
    )?;

    match inject_negative {
        "none" => {}
        "duplicate" => {
            log.append(
                "op-trade-003",
                ProvenanceKind::Trade,
                "component.basic_circuit",
                2,
                "storage.guild_vault",
                "player.bob",
                "op-craft-001",
                secret_ip,
            )?;
            return Err(ProvenanceError::new("INJECTED_DUPLICATE_NOT_CAUGHT", "unexpected"));
        }
        "missing" => {
            log.drop_middle_for_test(1);
            let _ = log.audit_trace(AuditRole::AuthorizedAuditor, "op-craft-001")?;
            return Err(ProvenanceError::new("INJECTED_MISSING_NOT_CAUGHT", "unexpected"));
        }
        "unauthorized" => {
            let _ = log.audit_trace(AuditRole::UnauthorizedPlayer, "op-craft-001")?;
            return Err(ProvenanceError::new("INJECTED_UNAUTH_NOT_CAUGHT", "unexpected"));
        }
        other => {
            return Err(ProvenanceError::new(
                "UNKNOWN_NEGATIVE_MODE",
                format!("unknown inject-negative mode '{}'", other),
            ));
        }
    }

    let trace = log.audit_trace(AuditRole::AuthorizedAuditor, "op-craft-001")?;
    let serialized = serde_json::to_string(&trace).unwrap_or_default();
    let leaked = serialized.contains("PRIVATE_")
        || serialized.contains("203.0.113.42")
        || serialized.contains("198.51.100.7")
        || serialized.contains("192.0.2.15")
        || serialized.contains("private_session_secret");

    // Confirm negative controls reject cleanly in self-check
    let mut neg_rejected = BTreeSet::new();
    if log
        .append(
            "op-craft-001",
            ProvenanceKind::Craft,
            "component.basic_circuit",
            2,
            "machine.assembler.01",
            "player.alice",
            "op-craft-001",
            secret_ip,
        )
        .is_err()
    {
        neg_rejected.insert("duplicate_provenance_op".to_string());
    }
    let mut gap_log = log.clone();
    gap_log.drop_middle_for_test(1);
    if gap_log
        .audit_trace(AuditRole::AuthorizedAuditor, "op-craft-001")
        .is_err()
    {
        neg_rejected.insert("missing_provenance_event".to_string());
    }
    if log
        .audit_trace(AuditRole::UnauthorizedPlayer, "op-craft-001")
        .is_err()
    {
        neg_rejected.insert("unauthorized_audit_access".to_string());
    }

    let pass = !leaked
        && trace.chain_verified
        && trace.events.len() == 4
        && neg_rejected.len() == 3;

    Ok(RcR100Report {
        schema_version: "1.0".to_string(),
        case_id: "RC-R-100".to_string(),
        owner_wp: "WP-301".to_string(),
        gate: "M3".to_string(),
        owner_phase_scope: "M3 generic transaction provenance only; actual M8 trade/theft evidence and M10 administrative privacy regression remain later gates.".to_string(),
        later_clause_phases: vec!["M8".to_string(), "M10".to_string()],
        verdict: if pass { "PASS" } else { "FAIL" }.to_string(),
        private_leakage_detected: leaked,
        negative_controls_rejected: neg_rejected,
        trace,
    })
}
