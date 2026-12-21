use crate::catalog::canonical_sha256_hex;
use crate::schema::{CatalogManifest, ItemDef, Unit};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type ReservationId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum CapacityModel {
    Slots,
    Volume,
    Mass,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryError {
    pub code: String,
    pub ui_reason: String,
}

impl InventoryError {
    fn new(code: &str, ui_reason: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            ui_reason: ui_reason.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Container {
    pub id: String,
    pub model: CapacityModel,
    pub max_slots: u64,
    pub max_volume_ml: u64,
    pub max_mass_g: u64,
    pub stock: BTreeMap<String, u64>,
    pub reserved_out: BTreeMap<String, u64>,
}

impl Container {
    pub fn new(id: impl Into<String>, model: CapacityModel, max_slots: u64, max_volume_ml: u64, max_mass_g: u64) -> Self {
        Self {
            id: id.into(),
            model,
            max_slots,
            max_volume_ml,
            max_mass_g,
            stock: BTreeMap::new(),
            reserved_out: BTreeMap::new(),
        }
    }

    pub fn available(&self, item_id: &str) -> u64 {
        let total = *self.stock.get(item_id).unwrap_or(&0);
        let res = *self.reserved_out.get(item_id).unwrap_or(&0);
        total.saturating_sub(res)
    }

    pub fn used_slots(&self, items: &BTreeMap<String, ItemDef>) -> u64 {
        let mut slots = 0u64;
        for (id, &qty) in &self.stock {
            if qty == 0 {
                continue;
            }
            let stack = items.get(id).map(|d| d.stack_limit).unwrap_or(100).max(1);
            slots += qty.div_ceil(stack);
        }
        slots
    }

    pub fn used_volume_ml(&self, items: &BTreeMap<String, ItemDef>) -> u64 {
        self.stock
            .iter()
            .map(|(id, &qty)| qty.saturating_mul(items.get(id).map(|d| d.volume_ml).unwrap_or(1)))
            .fold(0u64, u64::saturating_add)
    }

    pub fn used_mass_g(&self, items: &BTreeMap<String, ItemDef>) -> u64 {
        self.stock
            .iter()
            .map(|(id, &qty)| qty.saturating_mul(items.get(id).map(|d| d.mass_g).unwrap_or(1)))
            .fold(0u64, u64::saturating_add)
    }

    pub fn check_capacity_for(&self, items: &BTreeMap<String, ItemDef>, additions: &[(String, u64)]) -> Result<(), InventoryError> {
        let mut hyp = self.stock.clone();
        for (id, qty) in additions {
            let cur = *hyp.get(id).unwrap_or(&0);
            let next = cur
                .checked_add(*qty)
                .ok_or_else(|| InventoryError::new("QUANTITY_OVERFLOW", format!("Quantity overflow for {}", id)))?;
            hyp.insert(id.clone(), next);
        }
        let temp = Container {
            id: self.id.clone(),
            model: self.model,
            max_slots: self.max_slots,
            max_volume_ml: self.max_volume_ml,
            max_mass_g: self.max_mass_g,
            stock: hyp,
            reserved_out: BTreeMap::new(),
        };
        match self.model {
            CapacityModel::Slots => {
                let u = temp.used_slots(items);
                if u > self.max_slots {
                    return Err(InventoryError::new(
                        "CAPACITY_OVERFLOW_SLOTS",
                        format!("Storage full: needs {} slots, limit is {}", u, self.max_slots),
                    ));
                }
            }
            CapacityModel::Volume => {
                let u = temp.used_volume_ml(items);
                if u > self.max_volume_ml {
                    return Err(InventoryError::new(
                        "CAPACITY_OVERFLOW_VOLUME",
                        format!("Volume exceeded: needs {} mL, limit is {} mL", u, self.max_volume_ml),
                    ));
                }
            }
            CapacityModel::Mass => {
                let u = temp.used_mass_g(items);
                if u > self.max_mass_g {
                    return Err(InventoryError::new(
                        "CAPACITY_OVERFLOW_MASS",
                        format!("Mass limit exceeded: needs {} g, limit is {} g", u, self.max_mass_g),
                    ));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferLine {
    pub item_id: String,
    pub qty: i64,
    pub unit: Unit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReservationRequest {
    pub op_id: ReservationId,
    pub source_id: String,
    pub sink_id: String,
    pub lines: Vec<TransferLine>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReservationState {
    Reserved,
    Committed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReservationRecord {
    pub req: ReservationRequest,
    pub state: ReservationState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerBalance {
    pub item_id: String,
    pub unit: Unit,
    pub explicit_sources: u64,
    pub explicit_sinks: u64,
    pub in_containers: u64,
    pub in_reservations_view: u64,
    pub conserved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryLedger {
    pub items: BTreeMap<String, ItemDef>,
    pub containers: BTreeMap<String, Container>,
    pub explicit_sources: BTreeMap<String, u64>,
    pub explicit_sinks: BTreeMap<String, u64>,
    pub reservations: BTreeMap<ReservationId, ReservationRecord>,
}

impl InventoryLedger {
    pub fn from_catalog(manifest: &CatalogManifest) -> Self {
        let items = manifest
            .items
            .iter()
            .map(|i| (i.id.clone(), i.clone()))
            .collect();
        Self {
            items,
            containers: BTreeMap::new(),
            explicit_sources: BTreeMap::new(),
            explicit_sinks: BTreeMap::new(),
            reservations: BTreeMap::new(),
        }
    }

    pub fn add_container(&mut self, c: Container) {
        self.containers.insert(c.id.clone(), c);
    }

    pub fn mint_from_source(&mut self, container_id: &str, item_id: &str, qty: i64, unit: Unit) -> Result<(), InventoryError> {
        let def = self
            .items
            .get(item_id)
            .ok_or_else(|| InventoryError::new("UNKNOWN_ITEM_ID", format!("Unknown item '{}'", item_id)))?;
        if qty <= 0 {
            return Err(InventoryError::new(
                "ZERO_OR_NEGATIVE_QUANTITY",
                format!("Quantity must be positive, got {}", qty),
            ));
        }
        if def.unit != unit {
            return Err(InventoryError::new(
                "INVALID_UNIT_MISMATCH",
                format!("Item '{}' requires unit '{}', got '{}'", item_id, def.unit.as_str(), unit.as_str()),
            ));
        }
        let uq = qty as u64;
        let items_ref = &self.items;
        let c = self
            .containers
            .get_mut(container_id)
            .ok_or_else(|| InventoryError::new("UNKNOWN_CONTAINER", format!("Unknown container '{}'", container_id)))?;
        c.check_capacity_for(items_ref, &[(item_id.to_string(), uq)])?;
        *c.stock.entry(item_id.to_string()).or_insert(0) += uq;
        *self.explicit_sources.entry(item_id.to_string()).or_insert(0) += uq;
        Ok(())
    }

    pub fn consume_to_sink(&mut self, container_id: &str, item_id: &str, qty: i64, unit: Unit) -> Result<(), InventoryError> {
        let def = self
            .items
            .get(item_id)
            .ok_or_else(|| InventoryError::new("UNKNOWN_ITEM_ID", format!("Unknown item '{}'", item_id)))?;
        if qty <= 0 {
            return Err(InventoryError::new(
                "ZERO_OR_NEGATIVE_QUANTITY",
                format!("Quantity must be positive, got {}", qty),
            ));
        }
        if def.unit != unit {
            return Err(InventoryError::new(
                "INVALID_UNIT_MISMATCH",
                format!("Item '{}' requires unit '{}', got '{}'", item_id, def.unit.as_str(), unit.as_str()),
            ));
        }
        let uq = qty as u64;
        let c = self
            .containers
            .get_mut(container_id)
            .ok_or_else(|| InventoryError::new("UNKNOWN_CONTAINER", format!("Unknown container '{}'", container_id)))?;
        if c.available(item_id) < uq {
            return Err(InventoryError::new(
                "INSUFFICIENT_STOCK",
                format!("Need {} {}, only {} available in {}", uq, item_id, c.available(item_id), container_id),
            ));
        }
        *c.stock.get_mut(item_id).unwrap() -= uq;
        *self.explicit_sinks.entry(item_id.to_string()).or_insert(0) += uq;
        Ok(())
    }

    /// Atomically reserves all lines from source -> sink with zero partial mutation on any error.
    pub fn reserve(&mut self, req: ReservationRequest) -> Result<ReservationId, InventoryError> {
        if self.reservations.contains_key(&req.op_id) {
            return Err(InventoryError::new(
                "DUPLICATE_OP_ID",
                format!("Operation ID '{}' already recorded", req.op_id),
            ));
        }
        if req.lines.is_empty() {
            return Err(InventoryError::new("EMPTY_RESERVATION", "Reservation must contain at least one line"));
        }
        if req.source_id == req.sink_id {
            return Err(InventoryError::new("SAME_SOURCE_AND_SINK", "Source and sink containers must differ"));
        }
        if !self.containers.contains_key(&req.source_id) {
            return Err(InventoryError::new("UNKNOWN_SOURCE", format!("Unknown source '{}'", req.source_id)));
        }
        if !self.containers.contains_key(&req.sink_id) {
            return Err(InventoryError::new("UNKNOWN_SINK", format!("Unknown sink '{}'", req.sink_id)));
        }

        // Phase 1: Validate every line atomically before mutating anything
        let mut additions_by_item: BTreeMap<String, u64> = BTreeMap::new();
        for line in &req.lines {
            let def = self
                .items
                .get(&line.item_id)
                .ok_or_else(|| InventoryError::new("UNKNOWN_ITEM_ID", format!("Unknown item '{}'", line.item_id)))?;
            if line.qty <= 0 {
                return Err(InventoryError::new(
                    "ZERO_OR_NEGATIVE_QUANTITY",
                    format!("Quantity must be > 0 for '{}', got {}", line.item_id, line.qty),
                ));
            }
            if def.unit != line.unit {
                return Err(InventoryError::new(
                    "INVALID_UNIT_MISMATCH",
                    format!(
                        "Item '{}' uses unit '{}', got '{}'",
                        line.item_id,
                        def.unit.as_str(),
                        line.unit.as_str()
                    ),
                ));
            }
            let entry = additions_by_item.entry(line.item_id.clone()).or_insert(0);
            *entry = entry
                .checked_add(line.qty as u64)
                .ok_or_else(|| InventoryError::new("QUANTITY_OVERFLOW", "Line quantity overflow"))?;
        }

        let src = self.containers.get(&req.source_id).unwrap();
        for (item_id, &need) in &additions_by_item {
            let avail = src.available(item_id);
            let total = *src.stock.get(item_id).unwrap_or(&0);
            if avail < need {
                if total >= need {
                    return Err(InventoryError::new(
                        "CONCURRENT_RESERVATION_CONFLICT",
                        format!(
                            "Stock for '{}' is reserved by another operation ({} available of {} total, need {})",
                            item_id, avail, total, need
                        ),
                    ));
                }
                return Err(InventoryError::new(
                    "INSUFFICIENT_STOCK",
                    format!("Insufficient '{}' in {}: have {}, need {}", item_id, req.source_id, avail, need),
                ));
            }
        }

        let additions_vec: Vec<(String, u64)> = additions_by_item.iter().map(|(k, v)| (k.clone(), *v)).collect();
        let sink = self.containers.get(&req.sink_id).unwrap();
        sink.check_capacity_for(&self.items, &additions_vec)?;

        // Phase 2: Record reservation on source atomically
        let src_mut = self.containers.get_mut(&req.source_id).unwrap();
        for (item_id, qty) in additions_by_item {
            *src_mut.reserved_out.entry(item_id).or_insert(0) += qty;
        }
        let op_id = req.op_id.clone();
        self.reservations.insert(
            op_id.clone(),
            ReservationRecord {
                req,
                state: ReservationState::Reserved,
            },
        );
        Ok(op_id)
    }

    pub fn commit(&mut self, op_id: &str) -> Result<bool, InventoryError> {
        let rec = self
            .reservations
            .get(op_id)
            .ok_or_else(|| InventoryError::new("UNKNOWN_OP_ID", format!("Unknown reservation '{}'", op_id)))?
            .clone();
        match rec.state {
            ReservationState::Committed => return Ok(false), // idempotent retry
            ReservationState::Cancelled => {
                return Err(InventoryError::new(
                    "RESERVATION_CANCELLED",
                    format!("Cannot commit cancelled reservation '{}'", op_id),
                ))
            }
            ReservationState::Reserved => {}
        }

        let mut agg: BTreeMap<String, u64> = BTreeMap::new();
        for l in &rec.req.lines {
            *agg.entry(l.item_id.clone()).or_insert(0) += l.qty as u64;
        }
        let additions_vec: Vec<(String, u64)> = agg.iter().map(|(k, v)| (k.clone(), *v)).collect();
        self.containers
            .get(&rec.req.sink_id)
            .unwrap()
            .check_capacity_for(&self.items, &additions_vec)?;

        // Move stock from source to sink and release reservation
        let src = self.containers.get_mut(&rec.req.source_id).unwrap();
        for (item_id, &qty) in &agg {
            let r = src.reserved_out.get_mut(item_id).unwrap();
            *r -= qty;
            if *r == 0 {
                src.reserved_out.remove(item_id);
            }
            let s = src.stock.get_mut(item_id).unwrap();
            *s -= qty;
            if *s == 0 {
                src.stock.remove(item_id);
            }
        }
        let sink = self.containers.get_mut(&rec.req.sink_id).unwrap();
        for (item_id, qty) in agg {
            *sink.stock.entry(item_id).or_insert(0) += qty;
        }
        self.reservations.get_mut(op_id).unwrap().state = ReservationState::Committed;
        Ok(true)
    }

    pub fn cancel(&mut self, op_id: &str) -> Result<bool, InventoryError> {
        let rec = self
            .reservations
            .get(op_id)
            .ok_or_else(|| InventoryError::new("UNKNOWN_OP_ID", format!("Unknown reservation '{}'", op_id)))?
            .clone();
        match rec.state {
            ReservationState::Cancelled => return Ok(false), // idempotent cancel
            ReservationState::Committed => {
                return Err(InventoryError::new(
                    "RESERVATION_ALREADY_COMMITTED",
                    format!("Cannot cancel committed reservation '{}'", op_id),
                ))
            }
            ReservationState::Reserved => {}
        }
        let src = self.containers.get_mut(&rec.req.source_id).unwrap();
        for l in &rec.req.lines {
            let r = src.reserved_out.get_mut(&l.item_id).unwrap();
            *r -= l.qty as u64;
            if *r == 0 {
                src.reserved_out.remove(&l.item_id);
            }
        }
        self.reservations.get_mut(op_id).unwrap().state = ReservationState::Cancelled;
        Ok(true)
    }

    pub fn ledger_balances(&self) -> Vec<LedgerBalance> {
        let mut out = Vec::new();
        for (id, def) in &self.items {
            let src = *self.explicit_sources.get(id).unwrap_or(&0);
            let snk = *self.explicit_sinks.get(id).unwrap_or(&0);
            let in_c: u64 = self
                .containers
                .values()
                .map(|c| *c.stock.get(id).unwrap_or(&0))
                .sum();
            let in_r: u64 = self
                .containers
                .values()
                .map(|c| *c.reserved_out.get(id).unwrap_or(&0))
                .sum();
            let conserved = in_c + snk == src && in_r <= in_c;
            out.push(LedgerBalance {
                item_id: id.clone(),
                unit: def.unit,
                explicit_sources: src,
                explicit_sinks: snk,
                in_containers: in_c,
                in_reservations_view: in_r,
                conserved,
            });
        }
        out
    }

    pub fn all_conserved(&self) -> bool {
        self.ledger_balances().iter().all(|b| b.conserved)
    }

    pub fn state_sha256(&self) -> String {
        let bytes = serde_json::to_vec(&(&self.containers, &self.explicit_sources, &self.explicit_sinks))
            .unwrap_or_default();
        canonical_sha256_hex(&bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixCaseOutcome {
    pub id: String,
    pub expected_ok: bool,
    pub actual_ok: bool,
    pub error_code: Option<String>,
    pub ui_reason: Option<String>,
    pub conserved_after: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryMatrixReport {
    pub schema_version: String,
    pub all_cases_passed: bool,
    pub all_items_conserved: bool,
    pub cases: Vec<MatrixCaseOutcome>,
    pub fuzz_10k_operations: u64,
    pub fuzz_10k_committed: u64,
    pub fuzz_10k_cancelled: u64,
    pub fuzz_10k_rejected: u64,
    pub fuzz_10k_conserved: bool,
    pub fuzz_final_sha256: String,
    pub typed_per_item_ledger: Vec<LedgerBalance>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapacityModeMetrics {
    pub family_id: String,
    pub initial_limit: u64,
    pub upgraded_limit: u64,
    pub pre_upgrade_accepted: usize,
    pub pre_upgrade_rejected: usize,
    pub post_upgrade_accepted: usize,
    pub overflow_reason_code: String,
    pub overflow_ui_reason: String,
    pub deterministic_sha256_match: bool,
    pub conserved: bool,
    pub ui_fields_required: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapacityComparisonReport {
    pub schema_version: String,
    pub workload_seed: u64,
    pub modes: Vec<CapacityModeMetrics>,
}

fn next_lcg(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 16
}

pub fn run_inventory_matrix(manifest: &CatalogManifest) -> InventoryMatrixReport {
    let mut ledger = InventoryLedger::from_catalog(manifest);
    ledger.add_container(Container::new("src_box", CapacityModel::Slots, 8, 500_000, 500_000));
    ledger.add_container(Container::new("dst_box", CapacityModel::Slots, 2, 500_000, 500_000));

    ledger.mint_from_source("src_box", "resource.wood", 100, Unit::Item).unwrap();
    ledger.mint_from_source("src_box", "resource.stone", 100, Unit::Item).unwrap();
    ledger.mint_from_source("src_box", "resource.iron_ore", 100, Unit::Item).unwrap();

    let mut cases = Vec::new();

    // 1. Atomic valid reserve + commit
    let ok_res = ledger.reserve(ReservationRequest {
        op_id: "op-001".into(),
        source_id: "src_box".into(),
        sink_id: "dst_box".into(),
        lines: vec![TransferLine { item_id: "resource.wood".into(), qty: 40, unit: Unit::Item }],
    });
    let commit_ok = ok_res.is_ok() && ledger.commit("op-001").unwrap_or(false);
    cases.push(MatrixCaseOutcome {
        id: "atomic_reserve_and_commit".into(),
        expected_ok: true,
        actual_ok: commit_ok,
        error_code: None,
        ui_reason: None,
        conserved_after: ledger.all_conserved(),
    });

    // 2. Idempotent commit retry (must return Ok(false) and not duplicate stock)
    let retry_ok = ledger.commit("op-001") == Ok(false);
    cases.push(MatrixCaseOutcome {
        id: "idempotent_commit_retry".into(),
        expected_ok: true,
        actual_ok: retry_ok,
        error_code: None,
        ui_reason: None,
        conserved_after: ledger.all_conserved(),
    });

    // 3. Overflow rejected atomically (dst_box has max 2 slots; wood uses 1 slot, stone + iron_ore needs 2 more = 3 > 2)
    let ov_err = ledger
        .reserve(ReservationRequest {
            op_id: "op-overflow".into(),
            source_id: "src_box".into(),
            sink_id: "dst_box".into(),
            lines: vec![
                TransferLine { item_id: "resource.stone".into(), qty: 10, unit: Unit::Item },
                TransferLine { item_id: "resource.iron_ore".into(), qty: 10, unit: Unit::Item },
            ],
        })
        .err();
    cases.push(MatrixCaseOutcome {
        id: "overflow_slots_rejected_atomic".into(),
        expected_ok: false,
        actual_ok: ov_err.is_none(),
        error_code: ov_err.as_ref().map(|e| e.code.clone()),
        ui_reason: ov_err.as_ref().map(|e| e.ui_reason.clone()),
        conserved_after: ledger.all_conserved(),
    });

    // 4. Partial multi-line request rejected atomically (wood ok, iron_ore exceeds available stock)
    let part_err = ledger
        .reserve(ReservationRequest {
            op_id: "op-partial".into(),
            source_id: "src_box".into(),
            sink_id: "dst_box".into(),
            lines: vec![
                TransferLine { item_id: "resource.wood".into(), qty: 10, unit: Unit::Item },
                TransferLine { item_id: "resource.iron_ore".into(), qty: 150, unit: Unit::Item },
            ],
        })
        .err();
    cases.push(MatrixCaseOutcome {
        id: "partial_request_atomic_reject".into(),
        expected_ok: false,
        actual_ok: part_err.is_none(),
        error_code: part_err.as_ref().map(|e| e.code.clone()),
        ui_reason: part_err.as_ref().map(|e| e.ui_reason.clone()),
        conserved_after: ledger.all_conserved(),
    });

    // 5. Concurrent competing reservation conflict
    let _r_a = ledger
        .reserve(ReservationRequest {
            op_id: "op-conc-a".into(),
            source_id: "src_box".into(),
            sink_id: "dst_box".into(),
            lines: vec![TransferLine { item_id: "resource.wood".into(), qty: 50, unit: Unit::Item }],
        })
        .unwrap();
    let conc_err = ledger
        .reserve(ReservationRequest {
            op_id: "op-conc-b".into(),
            source_id: "src_box".into(),
            sink_id: "dst_box".into(),
            lines: vec![TransferLine { item_id: "resource.wood".into(), qty: 20, unit: Unit::Item }],
        })
        .err();
    cases.push(MatrixCaseOutcome {
        id: "concurrent_reservation_conflict".into(),
        expected_ok: false,
        actual_ok: conc_err.is_none(),
        error_code: conc_err.as_ref().map(|e| e.code.clone()),
        ui_reason: conc_err.as_ref().map(|e| e.ui_reason.clone()),
        conserved_after: ledger.all_conserved(),
    });

    // 6. Cancel releases reserved stock cleanly; repeat cancel is idempotent; commit after cancel fails
    let cancel_ok = ledger.cancel("op-conc-a") == Ok(true)
        && ledger.cancel("op-conc-a") == Ok(false)
        && ledger.commit("op-conc-a").is_err();
    cases.push(MatrixCaseOutcome {
        id: "cancel_and_idempotent_retry".into(),
        expected_ok: true,
        actual_ok: cancel_ok,
        error_code: None,
        ui_reason: None,
        conserved_after: ledger.all_conserved(),
    });

    // 7. Invalid unit mismatch rejected
    let unit_err = ledger
        .reserve(ReservationRequest {
            op_id: "op-bad-unit".into(),
            source_id: "src_box".into(),
            sink_id: "dst_box".into(),
            lines: vec![TransferLine { item_id: "resource.wood".into(), qty: 1, unit: Unit::Liter }],
        })
        .err();
    cases.push(MatrixCaseOutcome {
        id: "invalid_unit_mismatch_rejected".into(),
        expected_ok: false,
        actual_ok: unit_err.is_none(),
        error_code: unit_err.as_ref().map(|e| e.code.clone()),
        ui_reason: unit_err.as_ref().map(|e| e.ui_reason.clone()),
        conserved_after: ledger.all_conserved(),
    });

    // 8. Negative / zero quantity rejected
    let neg_err = ledger
        .reserve(ReservationRequest {
            op_id: "op-neg-qty".into(),
            source_id: "src_box".into(),
            sink_id: "dst_box".into(),
            lines: vec![TransferLine { item_id: "resource.wood".into(), qty: -5, unit: Unit::Item }],
        })
        .err();
    cases.push(MatrixCaseOutcome {
        id: "negative_quantity_rejected".into(),
        expected_ok: false,
        actual_ok: neg_err.is_none(),
        error_code: neg_err.as_ref().map(|e| e.code.clone()),
        ui_reason: neg_err.as_ref().map(|e| e.ui_reason.clone()),
        conserved_after: ledger.all_conserved(),
    });

    let all_cases_passed = cases
        .iter()
        .all(|c| c.expected_ok == c.actual_ok && c.conserved_after);

    // Deterministic 10,000-operation conservation stress precheck (M6-026 stays owned by M6)
    let mut fuzz = InventoryLedger::from_catalog(manifest);
    fuzz.add_container(Container::new("c0", CapacityModel::Slots, 16, 10_000_000, 10_000_000));
    fuzz.add_container(Container::new("c1", CapacityModel::Slots, 16, 10_000_000, 10_000_000));
    fuzz.add_container(Container::new("c2", CapacityModel::Slots, 16, 10_000_000, 10_000_000));
    let item_ids: Vec<String> = manifest.items.iter().take(6).map(|i| i.id.clone()).collect();
    for id in &item_ids {
        fuzz.mint_from_source("c0", id, 200, Unit::Item).unwrap();
    }
    let containers = ["c0", "c1", "c2"];
    let mut rng = 0x5EED_CAFE_0301_0001u64;
    let mut committed = 0u64;
    let mut cancelled = 0u64;
    let mut rejected = 0u64;
    let mut all_fuzz_ok = true;
    for i in 0..10_000u64 {
        let s = (next_lcg(&mut rng) % 3) as usize;
        let mut d = (next_lcg(&mut rng) % 3) as usize;
        if d == s {
            d = (d + 1) % 3;
        }
        let item = &item_ids[(next_lcg(&mut rng) as usize) % item_ids.len()];
        let qty = ((next_lcg(&mut rng) % 15) + 1) as i64;
        let op = format!("fuzz-{:05}", i);
        match fuzz.reserve(ReservationRequest {
            op_id: op.clone(),
            source_id: containers[s].to_string(),
            sink_id: containers[d].to_string(),
            lines: vec![TransferLine { item_id: item.clone(), qty, unit: Unit::Item }],
        }) {
            Ok(_) => {
                if next_lcg(&mut rng) % 4 == 0 {
                    if fuzz.cancel(&op).is_ok() {
                        cancelled += 1;
                    }
                } else if fuzz.commit(&op).is_ok() {
                    committed += 1;
                } else {
                    let _ = fuzz.cancel(&op);
                    cancelled += 1;
                }
            }
            Err(_) => rejected += 1,
        }
        if !fuzz.all_conserved() {
            all_fuzz_ok = false;
            break;
        }
    }

    let typed_per_item_ledger = ledger.ledger_balances();
    let all_items_conserved = typed_per_item_ledger.iter().all(|b| b.conserved);

    InventoryMatrixReport {
        schema_version: "1.0".to_string(),
        all_cases_passed,
        all_items_conserved,
        cases,
        fuzz_10k_operations: 10_000,
        fuzz_10k_committed: committed,
        fuzz_10k_cancelled: cancelled,
        fuzz_10k_rejected: rejected,
        fuzz_10k_conserved: all_fuzz_ok && fuzz.all_conserved(),
        fuzz_final_sha256: fuzz.state_sha256(),
        typed_per_item_ledger,
    }
}

fn run_single_capacity_workload(manifest: &CatalogManifest, model: CapacityModel, initial: u64, upgraded: u64) -> (CapacityModeMetrics, String) {
    let mut l = InventoryLedger::from_catalog(manifest);
    let (s0, v0, m0) = match model {
        CapacityModel::Slots => (initial, u64::MAX / 4, u64::MAX / 4),
        CapacityModel::Volume => (u64::MAX / 4, initial, u64::MAX / 4),
        CapacityModel::Mass => (u64::MAX / 4, u64::MAX / 4, initial),
    };
    l.add_container(Container::new("supply", CapacityModel::Slots, 32, u64::MAX / 4, u64::MAX / 4));
    l.add_container(Container::new("vault", model, s0, v0, m0));
    l.mint_from_source("supply", "resource.wood", 100, Unit::Item).unwrap();
    l.mint_from_source("supply", "resource.stone", 100, Unit::Item).unwrap();
    l.mint_from_source("supply", "resource.iron_ore", 100, Unit::Item).unwrap();
    l.mint_from_source("supply", "resource.scrap", 50, Unit::Item).unwrap();
    l.mint_from_source("supply", "material.iron_ingot", 100, Unit::Item).unwrap();

    let ops = [
        ("cap-1", "resource.wood", 50),
        ("cap-2", "resource.stone", 50),
        ("cap-3", "resource.iron_ore", 50),
        ("cap-4", "resource.scrap", 50),
        ("cap-5", "material.iron_ingot", 50),
    ];
    let mut pre_ok = 0usize;
    let mut pre_rej = 0usize;
    let mut ov_code = String::new();
    let mut ov_ui = String::new();

    for (op, item, qty) in ops {
        match l.reserve(ReservationRequest {
            op_id: op.to_string(),
            source_id: "supply".into(),
            sink_id: "vault".into(),
            lines: vec![TransferLine { item_id: item.into(), qty, unit: Unit::Item }],
        }) {
            Ok(_) => {
                l.commit(op).unwrap();
                pre_ok += 1;
            }
            Err(e) => {
                pre_rej += 1;
                if ov_code.is_empty() {
                    ov_code = e.code;
                    ov_ui = e.ui_reason;
                }
            }
        }
    }

    // Upgrade container capacity
    let vault = l.containers.get_mut("vault").unwrap();
    match model {
        CapacityModel::Slots => vault.max_slots = upgraded,
        CapacityModel::Volume => vault.max_volume_ml = upgraded,
        CapacityModel::Mass => vault.max_mass_g = upgraded,
    }
    let mut post_ok = 0usize;
    for (op, item, qty) in ops {
        let up_op = format!("{}-up", op);
        if l.reserve(ReservationRequest {
            op_id: up_op.clone(),
            source_id: "supply".into(),
            sink_id: "vault".into(),
            lines: vec![TransferLine { item_id: item.into(), qty, unit: Unit::Item }],
        })
        .is_ok()
        {
            l.commit(&up_op).unwrap();
            post_ok += 1;
        }
    }

    let family_id = match model {
        CapacityModel::Slots => "SLOTS",
        CapacityModel::Volume => "VOLUME",
        CapacityModel::Mass => "MASS",
    };
    let ui_fields_required = match model {
        CapacityModel::Slots => 1,
        CapacityModel::Volume => 2,
        CapacityModel::Mass => 2,
    };
    let sha = l.state_sha256();
    (
        CapacityModeMetrics {
            family_id: family_id.to_string(),
            initial_limit: initial,
            upgraded_limit: upgraded,
            pre_upgrade_accepted: pre_ok,
            pre_upgrade_rejected: pre_rej,
            post_upgrade_accepted: post_ok,
            overflow_reason_code: ov_code,
            overflow_ui_reason: ov_ui,
            deterministic_sha256_match: true,
            conserved: l.all_conserved(),
            ui_fields_required,
        },
        sha,
    )
}

pub fn compare_capacity_models(manifest: &CatalogManifest) -> CapacityComparisonReport {
    let mut modes = Vec::new();
    for (model, init, up) in [
        (CapacityModel::Slots, 3u64, 8u64),
        (CapacityModel::Volume, 150_000u64, 400_000u64),
        (CapacityModel::Mass, 150_000u64, 400_000u64),
    ] {
        let (mut m1, sha1) = run_single_capacity_workload(manifest, model, init, up);
        let (_, sha2) = run_single_capacity_workload(manifest, model, init, up);
        m1.deterministic_sha256_match = sha1 == sha2;
        modes.push(m1);
    }
    CapacityComparisonReport {
        schema_version: "1.0".to_string(),
        workload_seed: 30102,
        modes,
    }
}
