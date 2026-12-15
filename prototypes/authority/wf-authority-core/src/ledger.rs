use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use crate::identity::hex_digest;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReservationKind {
    Take,
    Deposit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerReservation {
    pub reservation_id: String,
    pub kind: ReservationKind,
    pub actor_player_id: String,
    pub container_id: String,
    pub item_id: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransactionLedger {
    /// Available (unreserved) stock per container and item.
    pub available: BTreeMap<String, BTreeMap<String, u32>>,
    /// In-flight reservations before commit or rollback.
    pub reserved: BTreeMap<String, LedgerReservation>,
    /// Authoritatively transferred holdings per player (conserved with container stock).
    pub player_holdings: BTreeMap<String, BTreeMap<String, u32>>,
    /// Initial total units seeded per item_id (conservation invariant).
    pub initial_totals: BTreeMap<String, u32>,
}

impl TransactionLedger {
    /// Bootstrap/world-seed only (never callable from player commands).
    pub fn seed_container(&mut self, container_id: &str, item_id: &str, qty: u32) {
        let entry = self
            .available
            .entry(container_id.to_string())
            .or_default()
            .entry(item_id.to_string())
            .or_insert(0);
        *entry += qty;
        *self.initial_totals.entry(item_id.to_string()).or_insert(0) += qty;
    }

    pub fn available_of(&self, container_id: &str, item_id: &str) -> u32 {
        self.available
            .get(container_id)
            .and_then(|m| m.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    pub fn player_holding_of(&self, player_id: &str, item_id: &str) -> u32 {
        self.player_holdings
            .get(player_id)
            .and_then(|m| m.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    pub fn total_conserved_of(&self, item_id: &str) -> u32 {
        let avail_sum: u32 = self
            .available
            .values()
            .map(|m| m.get(item_id).copied().unwrap_or(0))
            .sum();
        let res_sum: u32 = self
            .reserved
            .values()
            .filter(|r| r.item_id == item_id)
            .map(|r| r.quantity)
            .sum();
        let ply_sum: u32 = self
            .player_holdings
            .values()
            .map(|m| m.get(item_id).copied().unwrap_or(0))
            .sum();
        avail_sum + res_sum + ply_sum
    }

    pub fn assert_conserved(&self, item_id: &str) -> bool {
        self.total_conserved_of(item_id) == self.initial_totals.get(item_id).copied().unwrap_or(0)
    }

    pub fn reserve_take(
        &mut self,
        res_id: &str,
        actor_player_id: &str,
        container_id: &str,
        item_id: &str,
        qty: u32,
    ) -> Result<(), &'static str> {
        if qty == 0 {
            return Err("InvalidQuantity");
        }
        if self.reserved.contains_key(res_id) {
            return Err("DuplicateReservation");
        }
        if !self.available.contains_key(container_id) {
            return Err("UnknownTargetEntity");
        }
        let avail = self.available_of(container_id, item_id);
        if avail < qty {
            return Err("InsufficientStock");
        }
        self.available
            .get_mut(container_id)
            .unwrap()
            .insert(item_id.to_string(), avail - qty);
        self.reserved.insert(
            res_id.to_string(),
            LedgerReservation {
                reservation_id: res_id.to_string(),
                kind: ReservationKind::Take,
                actor_player_id: actor_player_id.to_string(),
                container_id: container_id.to_string(),
                item_id: item_id.to_string(),
                quantity: qty,
            },
        );
        Ok(())
    }

    pub fn commit_take(&mut self, res_id: &str, player_id: &str) -> Result<u32, &'static str> {
        let Some(res) = self.reserved.remove(res_id) else {
            return Err("UnknownReservation");
        };
        if res.kind != ReservationKind::Take || res.actor_player_id != player_id {
            self.reserved.insert(res_id.to_string(), res);
            return Err("ReservationActorOrKindMismatch");
        }
        let hold = self
            .player_holdings
            .entry(player_id.to_string())
            .or_default()
            .entry(res.item_id)
            .or_insert(0);
        *hold += res.quantity;
        Ok(res.quantity)
    }

    pub fn rollback_take(&mut self, res_id: &str) -> bool {
        let Some(res) = self.reserved.get(res_id).cloned() else {
            return false;
        };
        if res.kind != ReservationKind::Take {
            return false;
        }
        self.reserved.remove(res_id);
        let avail = self
            .available
            .entry(res.container_id)
            .or_default()
            .entry(res.item_id)
            .or_insert(0);
        *avail += res.quantity;
        true
    }

    pub fn reserve_deposit(
        &mut self,
        res_id: &str,
        actor_player_id: &str,
        container_id: &str,
        item_id: &str,
        qty: u32,
    ) -> Result<(), &'static str> {
        if qty == 0 {
            return Err("InvalidQuantity");
        }
        if self.reserved.contains_key(res_id) {
            return Err("DuplicateReservation");
        }
        if !self.available.contains_key(container_id) {
            return Err("UnknownTargetEntity");
        }
        let held = self.player_holding_of(actor_player_id, item_id);
        if held < qty {
            return Err("InsufficientStock");
        }
        self.player_holdings
            .get_mut(actor_player_id)
            .unwrap()
            .insert(item_id.to_string(), held - qty);
        self.reserved.insert(
            res_id.to_string(),
            LedgerReservation {
                reservation_id: res_id.to_string(),
                kind: ReservationKind::Deposit,
                actor_player_id: actor_player_id.to_string(),
                container_id: container_id.to_string(),
                item_id: item_id.to_string(),
                quantity: qty,
            },
        );
        Ok(())
    }

    pub fn commit_deposit(&mut self, res_id: &str) -> Result<u32, &'static str> {
        let Some(res) = self.reserved.remove(res_id) else {
            return Err("UnknownReservation");
        };
        if res.kind != ReservationKind::Deposit {
            self.reserved.insert(res_id.to_string(), res);
            return Err("ReservationActorOrKindMismatch");
        }
        let avail = self
            .available
            .entry(res.container_id)
            .or_default()
            .entry(res.item_id)
            .or_insert(0);
        *avail += res.quantity;
        Ok(res.quantity)
    }

    pub fn rollback_deposit(&mut self, res_id: &str) -> bool {
        let Some(res) = self.reserved.get(res_id).cloned() else {
            return false;
        };
        if res.kind != ReservationKind::Deposit {
            return false;
        }
        self.reserved.remove(res_id);
        let hold = self
            .player_holdings
            .entry(res.actor_player_id)
            .or_default()
            .entry(res.item_id)
            .or_insert(0);
        *hold += res.quantity;
        true
    }

    pub fn ledger_digest(&self) -> String {
        let bytes = serde_json::to_vec(self).unwrap_or_default();
        let mut h = Sha256::new();
        h.update(&bytes);
        hex_digest(h.finalize().as_slice())
    }
}
