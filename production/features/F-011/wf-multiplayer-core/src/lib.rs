use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::identity::AuthSession;
use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};
use wf_persistence_core::{
    sha256_hex, EXPECTED_CATALOG_SHA256, GENESIS_PREV_HASH, SCHEMA_VERSION_V1_0,
    SCHEMA_VERSION_V1_1,
};

pub const M6_WORLD_SCHEMA_VERSION: &str = SCHEMA_VERSION_V1_1;
pub const M6_LEGACY_SCHEMA_VERSION: &str = SCHEMA_VERSION_V1_0;
pub const M6_GENERATOR_VERSION: &str = "wf-worldgen/1.0";
pub const M6_AUTH_SECRET: &str = "wf-m6-authoritative-session-secret";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MpError {
    pub code: String,
    pub message: String,
}

impl MpError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

/// Domain 1: Player identity, position/spawn, and reconnect epoch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerRecord {
    pub player_id: String,
    pub x_mm: i64,
    pub y_mm: i64,
    pub z_mm: i64,
    pub spawn_x_mm: i64,
    pub spawn_y_mm: i64,
    pub spawn_z_mm: i64,
    pub reconnect_epoch: u64,
}

/// Domain 2 (equipment side): Equipment & tool durability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentRecord {
    pub player_id: String,
    pub equipped_tool: String,
    pub durability: u32,
}

/// Domain 3: Placed structures and ownership.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedStructureRecord {
    pub entity_id: String,
    pub build_id: String,
    pub owner_player_id: String,
    pub x_mm: i64,
    pub y_mm: i64,
    pub z_mm: i64,
    pub yaw_deg: i32,
}

/// Domain 4: Machine configuration, progress, and inventories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineRecord {
    pub machine_id: String,
    pub recipe_id: String,
    pub status: String,
    pub progress_ms: u64,
    pub active_op_id: Option<String>,
    pub input_buf: BTreeMap<String, u64>,
    pub reserved_inputs: BTreeMap<String, u64>,
    pub output_buf: BTreeMap<String, u64>,
    pub completed_ops: BTreeSet<String>,
}

/// Domain 5: Conveyor topology and buffered items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConveyorRecord {
    pub conveyor_id: String,
    pub from_entity_id: String,
    pub to_entity_id: String,
    pub buffered_items: Vec<String>,
}

/// Domain 6: Power network topology and generator/consumer fuel state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerStateRecord {
    pub topology_revision: u64,
    pub generator_id: String,
    pub coal_stock: u64,
    pub remaining_fuel_mj: u128,
    pub connected_nodes: BTreeSet<String>,
}

/// Domain 7: Resource deposit state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositRecord {
    pub deposit_id: String,
    pub resource_id: String,
    pub initial_units: u64,
    pub remaining_units: u64,
}

/// Domain 8: Group / permission assignments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionsRecord {
    pub roles: BTreeMap<String, String>,
    pub shared_group_members: BTreeSet<String>,
}

/// Domain 9: World seed and generator/content/schema versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldMetaRecord {
    pub world_seed: u64,
    pub generator_version: String,
    pub content_catalog_sha256: String,
    pub schema_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ClientActionKind {
    GatherDeposit {
        deposit_id: String,
        qty: u64,
    },
    PlaceStructure {
        entity_id: String,
        build_id: String,
        x_mm: i64,
        y_mm: i64,
        z_mm: i64,
        yaw_deg: i32,
    },
    ContributeMachineInput {
        machine_id: String,
        item_id: String,
        qty: u64,
    },
    StartMachineBatch {
        machine_id: String,
        op_id: String,
    },
    CompleteMachineBatch {
        machine_id: String,
        op_id: String,
    },
    TakeMachineOutput {
        machine_id: String,
        item_id: String,
        qty: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct M6ClientRequest {
    pub request_id: String,
    pub actor_player_id: String,
    pub session_id: String,
    pub session_token: String,
    pub reconnect_epoch: u64,
    pub action: ClientActionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionReceipt {
    pub request_id: String,
    pub actor_player_id: String,
    pub accepted: bool,
    pub replayed_idempotent: bool,
    pub denial_code: Option<String>,
    pub detail: String,
    pub revision: u64,
    pub world_sha256: String,
}

/// Complete docs/02 §13 9-domain authoritative persisted world state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct M6PersistedWorld {
    pub revision: u64,
    pub players: BTreeMap<String, PlayerRecord>,
    pub inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub equipment: BTreeMap<String, EquipmentRecord>,
    pub structures: BTreeMap<String, PlacedStructureRecord>,
    pub machines: BTreeMap<String, MachineRecord>,
    pub conveyors: BTreeMap<String, ConveyorRecord>,
    pub power_state: PowerStateRecord,
    pub deposits: BTreeMap<String, DepositRecord>,
    pub permissions: PermissionsRecord,
    pub world_meta: WorldMetaRecord,
    pub processed: BTreeMap<String, (String, ActionReceipt)>,
    pub processed_chain_sha256: String,
    pub source_credits: BTreeMap<String, u64>,
    pub sink_debits: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedWorldSnapshot {
    pub world: M6PersistedWorld,
    pub digest_sha256: String,
}

impl M6PersistedWorld {
    pub fn seeded_m6_world(world_seed: u64) -> Self {
        let mut players = BTreeMap::new();
        let mut inventories = BTreeMap::new();
        let mut equipment = BTreeMap::new();
        let mut roles = BTreeMap::new();
        let mut shared_group_members = BTreeSet::new();

        for (pid, role, x_mm) in [
            ("player_alpha", "Owner", 100_000i64),
            ("player_beta", "GroupMember", 102_000i64),
            ("player_gamma", "GroupMember", 104_000i64),
            ("player_intruder", "Unauthorized", 106_000i64),
        ] {
            players.insert(
                pid.to_string(),
                PlayerRecord {
                    player_id: pid.to_string(),
                    x_mm,
                    y_mm: 100_000,
                    z_mm: 10_000,
                    spawn_x_mm: 100_000,
                    spawn_y_mm: 100_000,
                    spawn_z_mm: 10_000,
                    reconnect_epoch: 1,
                },
            );
            inventories.insert(pid.to_string(), BTreeMap::new());
            equipment.insert(
                pid.to_string(),
                EquipmentRecord {
                    player_id: pid.to_string(),
                    equipped_tool: "tool.starter_pick".to_string(),
                    durability: 100,
                },
            );
            roles.insert(pid.to_string(), role.to_string());
            if role == "Owner" || role == "GroupMember" {
                shared_group_members.insert(pid.to_string());
            }
        }

        let mut source_credits = BTreeMap::new();
        let alpha_inv = inventories.get_mut("player_alpha").unwrap();
        for (item, qty) in [
            ("resource.stone", 12u64),
            ("resource.scrap", 4u64),
            ("resource.wood", 4u64),
        ] {
            alpha_inv.insert(item.to_string(), qty);
            *source_credits.entry(item.to_string()).or_insert(0) += qty;
        }

        let mut deposits = BTreeMap::new();
        for (did, res, units) in [
            ("dep.iron.01", "resource.iron_ore", 40u64),
            ("dep.coal.01", "resource.coal", 20u64),
            ("dep.wood.01", "resource.wood", 30u64),
        ] {
            deposits.insert(
                did.to_string(),
                DepositRecord {
                    deposit_id: did.to_string(),
                    resource_id: res.to_string(),
                    initial_units: units,
                    remaining_units: units,
                },
            );
        }

        let mut structures = BTreeMap::new();
        structures.insert(
            "build.foundation:0001".to_string(),
            PlacedStructureRecord {
                entity_id: "build.foundation:0001".to_string(),
                build_id: "build.foundation".to_string(),
                owner_player_id: "player_alpha".to_string(),
                x_mm: 100_000,
                y_mm: 100_000,
                z_mm: 10_000,
                yaw_deg: 0,
            },
        );

        let mut conveyors = BTreeMap::new();
        conveyors.insert(
            "conv.starter.01".to_string(),
            ConveyorRecord {
                conveyor_id: "conv.starter.01".to_string(),
                from_entity_id: "smelter.shared.01".to_string(),
                to_entity_id: "storage.shared.01".to_string(),
                buffered_items: vec!["material.iron_ingot".to_string()],
            },
        );
        *source_credits.entry("material.iron_ingot".to_string()).or_insert(0) += 1;

        let power_state = PowerStateRecord {
            topology_revision: 1,
            generator_id: "gen.starter.01".to_string(),
            coal_stock: 2,
            remaining_fuel_mj: 300_000_000,
            connected_nodes: BTreeSet::from([
                "gen.starter.01".to_string(),
                "relay.starter.01".to_string(),
                "ext.starter.01".to_string(),
            ]),
        };

        Self {
            revision: 1,
            players,
            inventories,
            equipment,
            structures,
            machines: BTreeMap::new(),
            conveyors,
            power_state,
            deposits,
            permissions: PermissionsRecord {
                roles,
                shared_group_members,
            },
            world_meta: WorldMetaRecord {
                world_seed,
                generator_version: M6_GENERATOR_VERSION.to_string(),
                content_catalog_sha256: EXPECTED_CATALOG_SHA256.to_string(),
                schema_version: M6_WORLD_SCHEMA_VERSION.to_string(),
            },
            processed: BTreeMap::new(),
            processed_chain_sha256: GENESIS_PREV_HASH.to_string(),
            source_credits,
            sink_debits: BTreeMap::new(),
        }
    }

    pub fn build_permission_registry(&self) -> PermissionRegistry {
        let mut reg = PermissionRegistry::default();
        for (pid, role) in &self.permissions.roles {
            let tier = match role.as_str() {
                "Owner" => RoleTier::Owner,
                "GroupMember" => RoleTier::GroupMember,
                "Visitor" => RoleTier::Visitor,
                _ => RoleTier::Unauthorized,
            };
            reg.set_role(pid, tier);
        }
        reg
    }

    pub fn populated_domain_count(&self) -> usize {
        let mut n = 0usize;
        if !self.players.is_empty() { n += 1; }
        if !self.inventories.is_empty() && !self.equipment.is_empty() { n += 1; }
        if !self.structures.is_empty() { n += 1; }
        if !self.machines.is_empty() { n += 1; }
        if !self.conveyors.is_empty() { n += 1; }
        if !self.power_state.connected_nodes.is_empty() { n += 1; }
        if !self.deposits.is_empty() { n += 1; }
        if !self.permissions.roles.is_empty() { n += 1; }
        if !self.world_meta.schema_version.is_empty() { n += 1; }
        n
    }

    pub fn player_item_qty(&self, player_id: &str, item_id: &str) -> u64 {
        self.inventories
            .get(player_id)
            .and_then(|inv| inv.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    pub fn machine_output_qty(&self, machine_id: &str, item_id: &str) -> u64 {
        self.machines
            .get(machine_id)
            .and_then(|m| m.output_buf.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    /// Checked u128 conservation check across all 9 domains (returns false on any overflow or imbalance).
    pub fn verify_item_conservation(&self) -> bool {
        let mut items: BTreeSet<String> = BTreeSet::new();
        for k in self.source_credits.keys() { items.insert(k.clone()); }
        for k in self.sink_debits.keys() { items.insert(k.clone()); }
        for inv in self.inventories.values() {
            for k in inv.keys() { items.insert(k.clone()); }
        }
        for m in self.machines.values() {
            for k in m.input_buf.keys() { items.insert(k.clone()); }
            for k in m.reserved_inputs.keys() { items.insert(k.clone()); }
            for k in m.output_buf.keys() { items.insert(k.clone()); }
        }
        for c in self.conveyors.values() {
            for item in &c.buffered_items { items.insert(item.clone()); }
        }

        for item in &items {
            let mut held: u128 = 0;
            for inv in self.inventories.values() {
                let Some(next) = held.checked_add(*inv.get(item).unwrap_or(&0) as u128) else { return false };
                held = next;
            }
            for m in self.machines.values() {
                let Some(n1) = held.checked_add(*m.input_buf.get(item).unwrap_or(&0) as u128) else { return false };
                let Some(n2) = n1.checked_add(*m.reserved_inputs.get(item).unwrap_or(&0) as u128) else { return false };
                let Some(n3) = n2.checked_add(*m.output_buf.get(item).unwrap_or(&0) as u128) else { return false };
                held = n3;
            }
            for c in self.conveyors.values() {
                for bi in &c.buffered_items {
                    if bi == item {
                        let Some(next) = held.checked_add(1) else { return false };
                        held = next;
                    }
                }
            }
            let src = *self.source_credits.get(item).unwrap_or(&0) as u128;
            let snk = *self.sink_debits.get(item).unwrap_or(&0) as u128;
            let Some(lhs) = held.checked_add(snk) else { return false };
            if lhs != src {
                return false;
            }
        }
        true
    }

    /// Verifies independent deposit non-negativity & bounds (`remaining_units <= initial_units`).
    pub fn verify_deposit_bounds(&self) -> bool {
        self.deposits
            .iter()
            .all(|(k, d)| k == &d.deposit_id && d.remaining_units <= d.initial_units)
    }

    /// Verifies unique ownership & zero duplicate entity/op ownership across structures and machines.
    pub fn verify_unique_ownership(&self) -> bool {
        let structs_ok = self.structures.iter().all(|(k, s)| {
            k == &s.entity_id && self.players.contains_key(&s.owner_player_id)
        });
        let machines_ok = self.machines.iter().all(|(k, m)| {
            k == &m.machine_id && self.structures.contains_key(k)
        });
        structs_ok && machines_ok
    }

    /// Authoritatively advances a player's reconnect_epoch and increments world revision (must be WAL-journaled!).
    pub fn advance_player_reconnect_epoch(&mut self, player_id: &str) -> Result<u64, MpError> {
        let Some(p) = self.players.get_mut(player_id) else {
            return Err(MpError::new("UNKNOWN_PLAYER", player_id));
        };
        p.reconnect_epoch = p.reconnect_epoch.saturating_add(1);
        let new_epoch = p.reconnect_epoch;
        self.revision = self.revision.saturating_add(1);
        Ok(new_epoch)
    }

    /// Collision-free O(1) length-prefixed canonical SHA-256 hashing all 9 domains + processed_chain_sha256.
    pub fn world_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f011-world/1.1");
        h.write_u64(self.revision);

        h.write_str("players");
        h.write_u64(self.players.len() as u64);
        for (k, p) in &self.players {
            h.write_str(k);
            h.write_str(&p.player_id);
            h.write_i64(p.x_mm);
            h.write_i64(p.y_mm);
            h.write_i64(p.z_mm);
            h.write_i64(p.spawn_x_mm);
            h.write_i64(p.spawn_y_mm);
            h.write_i64(p.spawn_z_mm);
            h.write_u64(p.reconnect_epoch);
        }

        h.write_str("inventories");
        h.write_u64(self.inventories.len() as u64);
        for (pid, inv) in &self.inventories {
            h.write_str(pid);
            h.write_u64(inv.len() as u64);
            for (item, qty) in inv {
                h.write_str(item);
                h.write_u64(*qty);
            }
        }
        h.write_str("equipment");
        h.write_u64(self.equipment.len() as u64);
        for (k, eq) in &self.equipment {
            h.write_str(k);
            h.write_str(&eq.player_id);
            h.write_str(&eq.equipped_tool);
            h.write_u32(eq.durability);
        }

        h.write_str("structures");
        h.write_u64(self.structures.len() as u64);
        for (k, s) in &self.structures {
            h.write_str(k);
            h.write_str(&s.entity_id);
            h.write_str(&s.build_id);
            h.write_str(&s.owner_player_id);
            h.write_i64(s.x_mm);
            h.write_i64(s.y_mm);
            h.write_i64(s.z_mm);
            h.write_i32(s.yaw_deg);
        }

        h.write_str("machines");
        h.write_u64(self.machines.len() as u64);
        for (k, m) in &self.machines {
            h.write_str(k);
            h.write_str(&m.machine_id);
            h.write_str(&m.recipe_id);
            h.write_str(&m.status);
            h.write_u64(m.progress_ms);
            h.write_bool(m.active_op_id.is_some());
            if let Some(ref op) = m.active_op_id { h.write_str(op); }
            h.write_u64(m.input_buf.len() as u64);
            for (ik, iv) in &m.input_buf { h.write_str(ik); h.write_u64(*iv); }
            h.write_u64(m.reserved_inputs.len() as u64);
            for (rk, rv) in &m.reserved_inputs { h.write_str(rk); h.write_u64(*rv); }
            h.write_u64(m.output_buf.len() as u64);
            for (ok, ov) in &m.output_buf { h.write_str(ok); h.write_u64(*ov); }
            h.write_u64(m.completed_ops.len() as u64);
            for op in &m.completed_ops { h.write_str(op); }
        }

        h.write_str("conveyors");
        h.write_u64(self.conveyors.len() as u64);
        for (k, c) in &self.conveyors {
            h.write_str(k);
            h.write_str(&c.conveyor_id);
            h.write_str(&c.from_entity_id);
            h.write_str(&c.to_entity_id);
            h.write_u64(c.buffered_items.len() as u64);
            for bi in &c.buffered_items { h.write_str(bi); }
        }

        h.write_str("power_state");
        h.write_u64(self.power_state.topology_revision);
        h.write_str(&self.power_state.generator_id);
        h.write_u64(self.power_state.coal_stock);
        h.write_str(&self.power_state.remaining_fuel_mj.to_string());
        h.write_u64(self.power_state.connected_nodes.len() as u64);
        for cn in &self.power_state.connected_nodes { h.write_str(cn); }

        h.write_str("deposits");
        h.write_u64(self.deposits.len() as u64);
        for (k, d) in &self.deposits {
            h.write_str(k);
            h.write_str(&d.deposit_id);
            h.write_str(&d.resource_id);
            h.write_u64(d.initial_units);
            h.write_u64(d.remaining_units);
        }

        h.write_str("permissions");
        h.write_u64(self.permissions.roles.len() as u64);
        for (pid, r) in &self.permissions.roles { h.write_str(pid); h.write_str(r); }
        h.write_u64(self.permissions.shared_group_members.len() as u64);
        for gm in &self.permissions.shared_group_members { h.write_str(gm); }

        h.write_str("world_meta");
        h.write_u64(self.world_meta.world_seed);
        h.write_str(&self.world_meta.generator_version);
        h.write_str(&self.world_meta.content_catalog_sha256);
        h.write_str(&self.world_meta.schema_version);

        h.write_str("source_credits");
        h.write_u64(self.source_credits.len() as u64);
        for (k, v) in &self.source_credits { h.write_str(k); h.write_u64(*v); }
        h.write_str("sink_debits");
        h.write_u64(self.sink_debits.len() as u64);
        for (k, v) in &self.sink_debits { h.write_str(k); h.write_u64(*v); }

        h.write_str("processed_chain");
        h.write_u64(self.processed.len() as u64);
        h.write_str(&self.processed_chain_sha256);

        h.finalize_hex()
    }

    /// Complete snapshot digest hashing world_sha256 PLUS every single field of every processed entry
    /// (including replayed_idempotent, denial_code, and detail).
    pub fn snapshot_digest_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f011-snapshot/1.1");
        h.write_str(&self.world_sha256());
        h.write_u64(self.processed.len() as u64);
        for (req_id, (fp, rec)) in &self.processed {
            h.write_str(req_id);
            h.write_str(&rec.request_id);
            h.write_str(&rec.actor_player_id);
            h.write_str(fp);
            h.write_bool(rec.accepted);
            h.write_bool(rec.replayed_idempotent);
            h.write_bool(rec.denial_code.is_some());
            if let Some(ref dc) = rec.denial_code {
                h.write_str(dc);
            }
            h.write_str(&rec.detail);
            h.write_u64(rec.revision);
            h.write_str(&rec.world_sha256);
        }
        h.finalize_hex()
    }

    pub fn export_verified_snapshot(&self) -> VerifiedWorldSnapshot {
        let digest_sha256 = self.snapshot_digest_sha256();
        VerifiedWorldSnapshot {
            world: self.clone(),
            digest_sha256,
        }
    }

    pub fn verify_and_load_snapshot_allowing_legacy(
        snap: &VerifiedWorldSnapshot,
        allow_v1_0: bool,
    ) -> Result<Self, MpError> {
        let w = &snap.world;
        let sv = w.world_meta.schema_version.as_str();
        if sv == M6_LEGACY_SCHEMA_VERSION {
            if !allow_v1_0 {
                return Err(MpError::new(
                    "MIGRATION_REQUIRED",
                    "save schema 1.0 requires approved staged migration to 1.1",
                ));
            }
        } else if sv != M6_WORLD_SCHEMA_VERSION {
            return Err(MpError::new(
                "UNSUPPORTED_SCHEMA_VERSION",
                format!("save schema '{}' unsupported (expected '{}')", sv, M6_WORLD_SCHEMA_VERSION),
            ));
        }
        if w.world_meta.content_catalog_sha256 != EXPECTED_CATALOG_SHA256 {
            return Err(MpError::new(
                "UNSUPPORTED_CONTENT_VERSION",
                "save content catalog digest mismatch",
            ));
        }
        let computed = w.snapshot_digest_sha256();
        if computed != snap.digest_sha256 {
            return Err(MpError::new("SNAPSHOT_DIGEST_MISMATCH", "snapshot digest mismatch"));
        }
        for (k, p) in &w.players {
            if k != &p.player_id {
                return Err(MpError::new("CORRUPT_KEY_IDENTITY", "player key != player_id"));
            }
        }
        for (k, eq) in &w.equipment {
            if k != &eq.player_id {
                return Err(MpError::new("CORRUPT_KEY_IDENTITY", "equipment key != player_id"));
            }
        }
        for (k, s) in &w.structures {
            if k != &s.entity_id {
                return Err(MpError::new("CORRUPT_KEY_IDENTITY", "structure key != entity_id"));
            }
        }
        for (k, m) in &w.machines {
            if k != &m.machine_id {
                return Err(MpError::new("CORRUPT_KEY_IDENTITY", "machine key != machine_id"));
            }
        }
        for (k, c) in &w.conveyors {
            if k != &c.conveyor_id {
                return Err(MpError::new("CORRUPT_KEY_IDENTITY", "conveyor key != conveyor_id"));
            }
        }
        for (k, d) in &w.deposits {
            if k != &d.deposit_id || d.remaining_units > d.initial_units {
                return Err(MpError::new("CORRUPT_DEPOSIT", "deposit identity or bounds violated"));
            }
        }
        for (req_id, (_, rec)) in &w.processed {
            if req_id != &rec.request_id {
                return Err(MpError::new("CORRUPT_KEY_IDENTITY", "processed key != receipt.request_id"));
            }
        }
        if !w.verify_item_conservation() {
            return Err(MpError::new("CONSERVATION_VIOLATION", "snapshot violates item conservation"));
        }
        Ok(w.clone())
    }

    pub fn verify_and_load_snapshot(snap: &VerifiedWorldSnapshot) -> Result<Self, MpError> {
        Self::verify_and_load_snapshot_allowing_legacy(snap, false)
    }

    pub fn request_fingerprint(req: &M6ClientRequest) -> String {
        let payload = serde_json::to_vec(&(&req.actor_player_id, &req.action)).expect("req fp");
        sha256_hex(&payload)
    }

    /// Strict fail-closed authorization & idempotency:
    /// 1. Authenticate session token (`IF-01 AuthSession::verify_token`) + active player.
    /// 2. Enforce exact session-to-request epoch binding (`sess.reconnect_epoch == req.reconnect_epoch`)
    ///    AND player epoch monotonicity (`sess.reconnect_epoch >= player.reconnect_epoch`) BEFORE touching `self.processed`.
    ///    (Prevents stale epoch-1 sessions from spoofing `req.reconnect_epoch = 2`, probing `world_sha256` via replay,
    ///    or writing unreplayable frames into WAL, while allowing a legitimate bumped epoch-2 session to replay an earlier request_id.)
    /// 3. Check `self.processed` idempotency / conflict.
    /// 4. Check permissions & commit atomically.
    pub fn apply_action(
        &mut self,
        sessions: &BTreeMap<String, AuthSession>,
        req: &M6ClientRequest,
    ) -> ActionReceipt {
        let Some(sess) = sessions.get(&req.session_id) else {
            return self.deny(req, "INVALID_SESSION", "unknown session_id");
        };
        if sess.revoked || sess.player_id != req.actor_player_id || !sess.verify_token(M6_AUTH_SECRET, &req.session_token) {
            return self.deny(req, "INVALID_SESSION_TOKEN", "session token verification failed");
        }
        let Some(player) = self.players.get(&req.actor_player_id) else {
            return self.deny(req, "UNKNOWN_PLAYER", "unknown actor_player_id");
        };
        if sess.reconnect_epoch != req.reconnect_epoch {
            return self.deny(req, "SESSION_EPOCH_MISMATCH", "request reconnect_epoch != authenticated session epoch");
        }
        if sess.reconnect_epoch < player.reconnect_epoch {
            return self.deny(req, "STALE_RECONNECT_EPOCH", "authenticated session epoch is stale");
        }

        let fp = Self::request_fingerprint(req);
        if let Some((prior_fp, prior_receipt)) = self.processed.get(&req.request_id) {
            if prior_fp == &fp {
                let mut replay = prior_receipt.clone();
                replay.replayed_idempotent = true;
                replay.world_sha256 = self.world_sha256();
                return replay;
            }
            return ActionReceipt {
                request_id: req.request_id.clone(),
                actor_player_id: req.actor_player_id.clone(),
                accepted: false,
                replayed_idempotent: false,
                denial_code: Some("IDEMPOTENCY_CONFLICT".to_string()),
                detail: "request_id reused with different payload".to_string(),
                revision: self.revision,
                world_sha256: self.world_sha256(),
            };
        }

        let perms = self.build_permission_registry();
        let outcome: Result<String, (&'static str, String)> = match &req.action {
            ClientActionKind::GatherDeposit { deposit_id, qty } => {
                if !perms.check(&req.actor_player_id, Capability::InventoryDeposit) {
                    Err(("PERMISSION_DENIED", "lacks gather permission".into()))
                } else if *qty == 0 {
                    Err(("INVALID_QUANTITY", "qty must be > 0".into()))
                } else if let Some(dep) = self.deposits.get_mut(deposit_id) {
                    if dep.remaining_units < *qty {
                        Err(("INSUFFICIENT_DEPOSIT", format!("need {}, have {}", qty, dep.remaining_units)))
                    } else {
                        dep.remaining_units -= *qty;
                        let res = dep.resource_id.clone();
                        *self.inventories.entry(req.actor_player_id.clone()).or_default().entry(res.clone()).or_insert(0) += *qty;
                        *self.source_credits.entry(res.clone()).or_insert(0) += *qty;
                        Ok(format!("gathered:{}:{}", res, qty))
                    }
                } else {
                    Err(("UNKNOWN_DEPOSIT", deposit_id.clone()))
                }
            }
            ClientActionKind::PlaceStructure { entity_id, build_id, x_mm, y_mm, z_mm, yaw_deg } => {
                if !perms.check(&req.actor_player_id, Capability::StructureBuild) {
                    Err(("PERMISSION_DENIED", "lacks StructureBuild".into()))
                } else if self.structures.contains_key(entity_id) {
                    Err(("DUPLICATE_ENTITY", entity_id.clone()))
                } else if build_id != "build.smelter" && build_id != "build.storage" {
                    Err(("UNSUPPORTED_BUILD_IN_F011", build_id.clone()))
                } else {
                    let cost: &[(&str, u64)] = if build_id == "build.smelter" {
                        &[("resource.stone", 12), ("resource.scrap", 4), ("resource.wood", 2)]
                    } else {
                        &[("resource.wood", 6), ("resource.scrap", 2)]
                    };
                    let has_all = cost.iter().all(|&(item, need)| self.player_item_qty(&req.actor_player_id, item) >= need);
                    if !has_all {
                        Err(("INSUFFICIENT_MATERIALS", "missing build materials".into()))
                    } else {
                        let pinv = self.inventories.entry(req.actor_player_id.clone()).or_default();
                        for &(item, need) in cost {
                            let cur = pinv[item];
                            if cur == need { pinv.remove(item); } else { pinv.insert(item.to_string(), cur - need); }
                            *self.sink_debits.entry(item.to_string()).or_insert(0) += need;
                        }
                        self.structures.insert(
                            entity_id.clone(),
                            PlacedStructureRecord {
                                entity_id: entity_id.clone(),
                                build_id: build_id.clone(),
                                owner_player_id: req.actor_player_id.clone(),
                                x_mm: *x_mm,
                                y_mm: *y_mm,
                                z_mm: *z_mm,
                                yaw_deg: yaw_deg.rem_euclid(360),
                            },
                        );
                        if build_id == "build.smelter" {
                            self.machines.insert(
                                entity_id.clone(),
                                MachineRecord {
                                    machine_id: entity_id.clone(),
                                    recipe_id: "recipe.iron_ingot".to_string(),
                                    status: "idle".to_string(),
                                    progress_ms: 0,
                                    active_op_id: None,
                                    input_buf: BTreeMap::new(),
                                    reserved_inputs: BTreeMap::new(),
                                    output_buf: BTreeMap::new(),
                                    completed_ops: BTreeSet::new(),
                                },
                            );
                        }
                        Ok(format!("placed:{}:{}", build_id, entity_id))
                    }
                }
            }
            ClientActionKind::ContributeMachineInput { machine_id, item_id, qty } => {
                if !perms.check(&req.actor_player_id, Capability::InventoryDeposit) {
                    Err(("PERMISSION_DENIED", "lacks InventoryDeposit".into()))
                } else if *qty == 0 {
                    Err(("INVALID_QUANTITY", "qty must be > 0".into()))
                } else if !self.machines.contains_key(machine_id) {
                    Err(("UNKNOWN_MACHINE", machine_id.clone()))
                } else if self.player_item_qty(&req.actor_player_id, item_id) < *qty {
                    Err(("INSUFFICIENT_STOCK", format!("missing {} {}", qty, item_id)))
                } else {
                    let pinv = self.inventories.entry(req.actor_player_id.clone()).or_default();
                    let cur = pinv[item_id];
                    if cur == *qty { pinv.remove(item_id); } else { pinv.insert(item_id.clone(), cur - *qty); }
                    let m = self.machines.get_mut(machine_id).unwrap();
                    *m.input_buf.entry(item_id.clone()).or_insert(0) += *qty;
                    Ok(format!("contributed:{}:{}:{}", machine_id, item_id, qty))
                }
            }
            ClientActionKind::StartMachineBatch { machine_id, op_id } => {
                if !perms.check(&req.actor_player_id, Capability::MachineOperate) {
                    Err(("PERMISSION_DENIED", "lacks MachineOperate".into()))
                } else if let Some(m) = self.machines.get_mut(machine_id) {
                    if m.active_op_id.is_some() {
                        Err(("MACHINE_BUSY", "batch already running".into()))
                    } else if m.completed_ops.contains(op_id) {
                        Err(("DUPLICATE_OP_ID", op_id.clone()))
                    } else {
                        let ore = *m.input_buf.get("resource.iron_ore").unwrap_or(&0);
                        let coal = *m.input_buf.get("resource.coal").unwrap_or(&0);
                        if ore < 4 || coal < 1 {
                            Err(("STARVED_INPUT", "need 4 iron_ore + 1 coal".into()))
                        } else {
                            if ore == 4 { m.input_buf.remove("resource.iron_ore"); } else { m.input_buf.insert("resource.iron_ore".into(), ore - 4); }
                            if coal == 1 { m.input_buf.remove("resource.coal"); } else { m.input_buf.insert("resource.coal".into(), coal - 1); }
                            *m.reserved_inputs.entry("resource.iron_ore".into()).or_insert(0) += 4;
                            *m.reserved_inputs.entry("resource.coal".into()).or_insert(0) += 1;
                            m.active_op_id = Some(op_id.clone());
                            m.status = "running".to_string();
                            m.progress_ms = 10_000;
                            Ok(format!("started:{}:{}", machine_id, op_id))
                        }
                    }
                } else {
                    Err(("UNKNOWN_MACHINE", machine_id.clone()))
                }
            }
            ClientActionKind::CompleteMachineBatch { machine_id, op_id } => {
                if !perms.check(&req.actor_player_id, Capability::MachineOperate) {
                    Err(("PERMISSION_DENIED", "lacks MachineOperate".into()))
                } else if let Some(m) = self.machines.get_mut(machine_id) {
                    if m.completed_ops.contains(op_id) {
                        Err(("DUPLICATE_OP_ID", op_id.clone()))
                    } else if m.active_op_id.as_deref() != Some(op_id.as_str()) {
                        Err(("NO_MATCHING_ACTIVE_BATCH", op_id.clone()))
                    } else {
                        m.reserved_inputs.clear();
                        *self.sink_debits.entry("resource.iron_ore".into()).or_insert(0) += 4;
                        *self.sink_debits.entry("resource.coal".into()).or_insert(0) += 1;
                        *m.output_buf.entry("material.iron_ingot".into()).or_insert(0) += 4;
                        *self.source_credits.entry("material.iron_ingot".into()).or_insert(0) += 4;
                        m.completed_ops.insert(op_id.clone());
                        m.active_op_id = None;
                        m.status = "idle".to_string();
                        m.progress_ms = 0;
                        Ok(format!("completed:{}:{}:+4_iron_ingot", machine_id, op_id))
                    }
                } else {
                    Err(("UNKNOWN_MACHINE", machine_id.clone()))
                }
            }
            ClientActionKind::TakeMachineOutput { machine_id, item_id, qty } => {
                if !perms.check(&req.actor_player_id, Capability::InventoryWithdraw) {
                    Err(("PERMISSION_DENIED", "lacks InventoryWithdraw".into()))
                } else if *qty == 0 {
                    Err(("INVALID_QUANTITY", "qty must be > 0".into()))
                } else if let Some(m) = self.machines.get_mut(machine_id) {
                    let cur = *m.output_buf.get(item_id).unwrap_or(&0);
                    if cur < *qty {
                        Err(("INSUFFICIENT_OUTPUT", format!("need {}, have {}", qty, cur)))
                    } else {
                        if cur == *qty { m.output_buf.remove(item_id); } else { m.output_buf.insert(item_id.clone(), cur - *qty); }
                        *self.inventories.entry(req.actor_player_id.clone()).or_default().entry(item_id.clone()).or_insert(0) += *qty;
                        Ok(format!("took:{}:{}:{}", machine_id, item_id, qty))
                    }
                } else {
                    Err(("UNKNOWN_MACHINE", machine_id.clone()))
                }
            }
        };

        match outcome {
            Ok(detail) => {
                self.revision = self.revision.saturating_add(1);
                let mut ch = CanonicalHasher::new("wf-f011-processed-chain/1.0");
                ch.write_str(&self.processed_chain_sha256);
                ch.write_str(&req.request_id);
                ch.write_str(&fp);
                ch.write_u64(self.revision);
                self.processed_chain_sha256 = ch.finalize_hex();
                let mut receipt = ActionReceipt {
                    request_id: req.request_id.clone(),
                    actor_player_id: req.actor_player_id.clone(),
                    accepted: true,
                    replayed_idempotent: false,
                    denial_code: None,
                    detail,
                    revision: self.revision,
                    world_sha256: String::new(),
                };
                self.processed.insert(req.request_id.clone(), (fp, receipt.clone()));
                let wsha = self.world_sha256();
                receipt.world_sha256 = wsha.clone();
                if let Some((_, stored)) = self.processed.get_mut(&req.request_id) {
                    stored.world_sha256 = wsha;
                }
                receipt
            }
            Err((code, detail)) => self.deny(req, code, &detail),
        }
    }

    fn deny(&self, req: &M6ClientRequest, code: &str, detail: &str) -> ActionReceipt {
        ActionReceipt {
            request_id: req.request_id.clone(),
            actor_player_id: req.actor_player_id.clone(),
            accepted: false,
            replayed_idempotent: false,
            denial_code: Some(code.to_string()),
            detail: detail.to_string(),
            revision: self.revision,
            world_sha256: self.world_sha256(),
        }
    }
}

/// Snapshot-anchored, newline-delimited SHA-256 chained WAL payload (covers both actions and reconnect_epoch advances!).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "entry_kind", rename_all = "snake_case")]
pub enum M6WalPayload {
    ClientAction {
        request: M6ClientRequest,
    },
    BumpReconnectEpoch {
        player_id: String,
        expected_new_epoch: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct M6WalFrame {
    pub seq: u64,
    /// Frame 1's `prev_hash` MUST equal the anchored snapshot's `world_sha256()` (preventing cross-snapshot WAL replay!).
    pub prev_hash: String,
    pub payload: M6WalPayload,
    pub expected_post_revision: u64,
    pub frame_hash: String,
}

impl M6WalFrame {
    pub fn build(seq: u64, prev_hash: &str, payload: M6WalPayload, expected_post_revision: u64) -> Self {
        let raw = serde_json::to_vec(&(&seq, prev_hash, &payload, &expected_post_revision)).expect("wal ser");
        let frame_hash = sha256_hex(&raw);
        Self {
            seq,
            prev_hash: prev_hash.to_string(),
            payload,
            expected_post_revision,
            frame_hash,
        }
    }

    pub fn verify(&self, expected_prev: &str) -> Result<(), MpError> {
        if self.prev_hash != expected_prev {
            return Err(MpError::new("CORRUPT_WAL_CHAIN", "prev_hash mismatch against anchor/previous frame"));
        }
        let raw = serde_json::to_vec(&(&self.seq, &self.prev_hash, &self.payload, &self.expected_post_revision))
            .expect("wal ser");
        if sha256_hex(&raw) != self.frame_hash {
            return Err(MpError::new("CORRUPT_WAL_HASH", "frame_hash mismatch"));
        }
        Ok(())
    }
}

pub fn write_verified_snapshot(path: &Path, world: &M6PersistedWorld) -> Result<String, MpError> {
    let snap = world.export_verified_snapshot();
    let bytes = serde_json::to_vec_pretty(&snap)
        .map_err(|e| MpError::new("SER_ERROR", e.to_string()))?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = fs::File::create(&tmp).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        f.write_all(&bytes).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        f.sync_all().map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    Ok(world.world_sha256())
}

pub fn append_wal_frame(wal_path: &Path, frame: &M6WalFrame) -> Result<(), MpError> {
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(wal_path)
        .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    let line = serde_json::to_string(frame).map_err(|e| MpError::new("SER_ERROR", e.to_string()))?;
    writeln!(f, "{}", line).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    f.sync_all().map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    Ok(())
}

pub fn append_unterminated_torn_tail(wal_path: &Path) -> Result<(), MpError> {
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(wal_path)
        .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    f.write_all(b"{\"seq\":999,\"prev_hash\":\"partial_torn_tail_uncommitted")
        .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    f.sync_all().map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalReplaySummary {
    pub frames_replayed: usize,
    pub torn_tail_discarded: usize,
    pub valid_wal_bytes: usize,
    pub last_frame_hash: String,
    pub last_seq: u64,
}

/// Strictly replays `world.snap.json` + snapshot-anchored `world.wal`:
/// - Frame 1 `prev_hash` MUST match `snapshot.world.world_sha256()` (WAL anchored to snapshot!).
/// - Every replayed frame enforces strict monotonic `seq`, `frame_hash`, `!rec.replayed_idempotent`,
///   and exact `world.revision == frame.expected_post_revision` (`CORRUPT_WAL_REVISION`).
/// - When `truncate_torn_tail == true`, truncates `world.wal` to exact valid byte offset `cursor` + `sync_all()`
///   so subsequent WAL appends never concatenate onto an unterminated torn tail!
pub fn recover_world_from_dir_opts(
    dir: &Path,
    truncate_torn_tail: bool,
) -> Result<(M6PersistedWorld, WalReplaySummary), MpError> {
    let snap_path = dir.join("world.snap.json");
    let wal_path = dir.join("world.wal");
    let raw_snap = fs::read_to_string(&snap_path)
        .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    let snap: VerifiedWorldSnapshot = serde_json::from_str(&raw_snap)
        .map_err(|e| MpError::new("CORRUPT_SNAPSHOT", e.to_string()))?;
    let mut world = M6PersistedWorld::verify_and_load_snapshot(&snap)?;

    let mut prev_hash = world.world_sha256();
    let mut expected_seq = 1u64;
    let mut frames_replayed = 0usize;
    let mut torn_tail_discarded = 0usize;
    let mut valid_wal_bytes = 0usize;

    if wal_path.exists() {
        let bytes = fs::read(&wal_path).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        let mut cursor = 0usize;
        while cursor < bytes.len() {
            let nl = bytes[cursor..].iter().position(|&b| b == b'\n');
            let Some(rel_nl) = nl else {
                torn_tail_discarded += bytes.len() - cursor;
                break;
            };
            let line = &bytes[cursor..cursor + rel_nl];
            cursor += rel_nl + 1;
            if line.iter().all(|b| b.is_ascii_whitespace()) {
                valid_wal_bytes = cursor;
                continue;
            }
            let frame: M6WalFrame = serde_json::from_slice(line)
                .map_err(|_| MpError::new("CORRUPT_WAL_FRAME", "terminated WAL line failed JSON parse"))?;
            if frame.seq != expected_seq {
                return Err(MpError::new("CORRUPT_WAL_SEQ", format!("expected seq {}, got {}", expected_seq, frame.seq)));
            }
            frame.verify(&prev_hash)?;
            prev_hash = frame.frame_hash.clone();
            expected_seq += 1;

            match &frame.payload {
                M6WalPayload::ClientAction { request } => {
                    let mut replay_sessions = BTreeMap::new();
                    let sess = AuthSession::issue(
                        M6_AUTH_SECRET,
                        &request.actor_player_id,
                        &request.session_id,
                        request.reconnect_epoch,
                        1000,
                    );
                    replay_sessions.insert(request.session_id.clone(), sess);
                    let rec = world.apply_action(&replay_sessions, request);
                    if !rec.accepted || rec.replayed_idempotent {
                        return Err(MpError::new(
                            "WAL_REPLAY_REJECTED",
                            format!("WAL seq {} rejected or duplicate: {:?}", frame.seq, rec.denial_code),
                        ));
                    }
                    if rec.revision != frame.expected_post_revision || world.revision != frame.expected_post_revision {
                        return Err(MpError::new(
                            "CORRUPT_WAL_REVISION",
                            format!(
                                "WAL seq {} expected post_revision {}, got {}",
                                frame.seq, frame.expected_post_revision, world.revision
                            ),
                        ));
                    }
                }
                M6WalPayload::BumpReconnectEpoch {
                    player_id,
                    expected_new_epoch,
                } => {
                    let actual_epoch = world.advance_player_reconnect_epoch(player_id)?;
                    if actual_epoch != *expected_new_epoch {
                        return Err(MpError::new(
                            "CORRUPT_WAL_EPOCH",
                            format!("WAL seq {} expected epoch {}, got {}", frame.seq, expected_new_epoch, actual_epoch),
                        ));
                    }
                    if world.revision != frame.expected_post_revision {
                        return Err(MpError::new(
                            "CORRUPT_WAL_REVISION",
                            format!(
                                "WAL seq {} expected post_revision {}, got {}",
                                frame.seq, frame.expected_post_revision, world.revision
                            ),
                        ));
                    }
                }
            }
            frames_replayed += 1;
            valid_wal_bytes = cursor;
        }

        if truncate_torn_tail && torn_tail_discarded > 0 {
            let f = OpenOptions::new()
                .write(true)
                .open(&wal_path)
                .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
            f.set_len(valid_wal_bytes as u64)
                .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
            f.sync_all()
                .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        }
    }

    if !world.verify_item_conservation() {
        return Err(MpError::new("CONSERVATION_VIOLATION", "recovered world violates conservation"));
    }

    Ok((
        world,
        WalReplaySummary {
            frames_replayed,
            torn_tail_discarded,
            valid_wal_bytes,
            last_frame_hash: prev_hash,
            last_seq: expected_seq - 1,
        },
    ))
}

pub fn recover_world_from_dir(dir: &Path) -> Result<(M6PersistedWorld, WalReplaySummary), MpError> {
    recover_world_from_dir_opts(dir, false)
}

pub fn recover_and_repair_world_dir(dir: &Path) -> Result<(M6PersistedWorld, WalReplaySummary), MpError> {
    recover_world_from_dir_opts(dir, true)
}

pub fn hash_save_dir(dir: &Path) -> Result<BTreeMap<String, String>, MpError> {
    let mut out = BTreeMap::new();
    let entries = fs::read_dir(dir).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        let p = entry.path();
        if p.is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            let bytes = fs::read(&p).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
            out.insert(name, sha256_hex(&bytes));
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedMigrationOutcome {
    pub from_schema: String,
    pub to_schema: String,
    pub idempotent_noop: bool,
    pub backup_hashes: BTreeMap<String, String>,
    pub source_hashes_before: BTreeMap<String, String>,
    pub source_hashes_after: BTreeMap<String, String>,
    pub result_world_sha256: String,
}

/// Real M6-020 staged migration (`1.0` -> `1.1`):
/// 1. Preserves any existing `backup_dir` (never wipes an existing backup on rerun); otherwise copies & verifies `backup_dir`.
/// 2. Reads & verifies the source snapshot (accepting `1.0` or `1.1`, rejecting unsupported schemas/catalogs).
/// 3. Creates a real sibling staging directory, mutates `schema_version` (`1.0` -> `1.1`), writes & fsyncs `<staging>/world.snap.json`,
///    and re-verifies the sealed staged snapshot via `verify_and_load_snapshot`.
/// 4. If `inject_failure == true`, aborts AFTER staging write (before swap), cleans up `<staging>`, and leaves
///    BOTH `src_dir` AND `backup_dir` bit-exact intact (zero silent overwrite!).
/// 5. On success, atomically swaps the verified staged snapshot into `src_dir` and removes `<staging>`.
pub fn migrate_save_staged(
    src_dir: &Path,
    backup_dir: &Path,
    target_schema: &str,
    inject_failure: bool,
) -> Result<StagedMigrationOutcome, MpError> {
    if target_schema != M6_WORLD_SCHEMA_VERSION {
        return Err(MpError::new(
            "UNSUPPORTED_TARGET_SCHEMA",
            format!("target schema '{}' is not approved for M6 migration", target_schema),
        ));
    }

    let source_hashes_before = hash_save_dir(src_dir)?;
    let needs_backup = !backup_dir.exists() || hash_save_dir(backup_dir)?.is_empty();
    if needs_backup {
        fs::create_dir_all(backup_dir).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        for name in source_hashes_before.keys() {
            fs::copy(src_dir.join(name), backup_dir.join(name))
                .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        }
    }
    let backup_hashes = hash_save_dir(backup_dir)?;

    let raw_snap = fs::read_to_string(src_dir.join("world.snap.json"))
        .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    let snap: VerifiedWorldSnapshot = serde_json::from_str(&raw_snap)
        .map_err(|e| MpError::new("CORRUPT_SNAPSHOT", e.to_string()))?;
    let mut world = M6PersistedWorld::verify_and_load_snapshot_allowing_legacy(&snap, true)?;
    let from_schema = world.world_meta.schema_version.clone();

    if from_schema == target_schema && !inject_failure {
        let source_hashes_after = hash_save_dir(src_dir)?;
        return Ok(StagedMigrationOutcome {
            from_schema,
            to_schema: target_schema.to_string(),
            idempotent_noop: true,
            backup_hashes,
            source_hashes_before,
            source_hashes_after,
            result_world_sha256: world.world_sha256(),
        });
    }

    // Real sibling staging directory: mutate schema, write, fsync, and re-verify BEFORE touching src_dir!
    let staging_dir = src_dir.with_extension("staging");
    let _ = fs::remove_dir_all(&staging_dir);
    fs::create_dir_all(&staging_dir).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;

    world.world_meta.schema_version = target_schema.to_string();
    let staged_snap_path = staging_dir.join("world.snap.json");
    let _ = write_verified_snapshot(&staged_snap_path, &world)?;
    let staged_raw = fs::read_to_string(&staged_snap_path)
        .map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    let staged_parsed: VerifiedWorldSnapshot = serde_json::from_str(&staged_raw)
        .map_err(|e| MpError::new("CORRUPT_SNAPSHOT", e.to_string()))?;
    let verified_staged = M6PersistedWorld::verify_and_load_snapshot(&staged_parsed)?;

    if inject_failure {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(MpError::new(
            "MIGRATION_INJECTED_FAILURE",
            "staged migration failed after staging write; staging cleaned, original save and backup bit-exact intact",
        ));
    }

    // Atomic swap into src_dir
    let dst_tmp = src_dir.join("world.snap.json.migrating");
    fs::copy(&staged_snap_path, &dst_tmp).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    {
        let f = OpenOptions::new().read(true).open(&dst_tmp).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
        f.sync_all().map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    }
    fs::rename(&dst_tmp, src_dir.join("world.snap.json")).map_err(|e| MpError::new("IO_ERROR", e.to_string()))?;
    let _ = fs::remove_dir_all(&staging_dir);

    let source_hashes_after = hash_save_dir(src_dir)?;
    Ok(StagedMigrationOutcome {
        from_schema,
        to_schema: target_schema.to_string(),
        idempotent_noop: false,
        backup_hashes,
        source_hashes_before,
        source_hashes_after,
        result_world_sha256: verified_staged.world_sha256(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct M6026StressReport {
    pub seed: u64,
    pub total_ops: u64,
    pub accepted_ops: u64,
    pub idempotent_replays: u64,
    pub illegal_qty_rejected: u64,
    pub insufficient_stock_rejected: u64,
    pub accounted_ops_exact: bool,
    pub zero_negative_stock: bool,
    pub zero_duplicate_ownership: bool,
    pub exact_conservation: bool,
    pub stress_sha256: String,
}

/// M6-026 integration rerun: 10,000 seeded inventory/production/transfer operations
/// with independent negative-stock, unique-ownership, deposit-bound, and continuous conservation checks.
pub fn run_m6_026_conservation_stress(seed: u64) -> M6026StressReport {
    let mut world = M6PersistedWorld::seeded_m6_world(seed);
    let mut sessions = BTreeMap::new();
    for pid in ["player_alpha", "player_beta", "player_gamma"] {
        let sid = format!("sess-{}", pid);
        sessions.insert(
            sid.clone(),
            AuthSession::issue(M6_AUTH_SECRET, pid, &sid, 1, 100_000),
        );
    }
    world.deposits.get_mut("dep.iron.01").unwrap().initial_units = 50_000;
    world.deposits.get_mut("dep.iron.01").unwrap().remaining_units = 50_000;
    world.deposits.get_mut("dep.coal.01").unwrap().initial_units = 50_000;
    world.deposits.get_mut("dep.coal.01").unwrap().remaining_units = 50_000;

    let place_req = M6ClientRequest {
        request_id: "stress-place-sm".into(),
        actor_player_id: "player_alpha".into(),
        session_id: "sess-player_alpha".into(),
        session_token: sessions["sess-player_alpha"].token_mac.clone(),
        reconnect_epoch: 1,
        action: ClientActionKind::PlaceStructure {
            entity_id: "smelter.stress.01".into(),
            build_id: "build.smelter".into(),
            x_mm: 100_000,
            y_mm: 100_000,
            z_mm: 10_000,
            yaw_deg: 0,
        },
    };
    assert!(world.apply_action(&sessions, &place_req).accepted);

    let players = ["player_alpha", "player_beta", "player_gamma"];
    let mut rng = seed;
    let next_u32 = |s: &mut u64| -> u32 {
        *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (*s >> 32) as u32
    };

    let mut accepted_ops = 0u64;
    let mut idempotent_replays = 0u64;
    let mut illegal_qty_rejected = 0u64;
    let mut insufficient_stock_rejected = 0u64;
    let mut last_accepted_req: Option<M6ClientRequest> = None;
    let mut batch_seq = 0u64;
    let mut continuous_conserved = true;
    let mut continuous_deposit_bounds = true;
    let mut continuous_unique_ownership = true;

    for step in 0..10_000u64 {
        let roll = next_u32(&mut rng) % 20;
        let pid = players[(next_u32(&mut rng) as usize) % players.len()];
        let sid = format!("sess-{}", pid);
        let tok = sessions[&sid].token_mac.clone();

        let req = if roll == 0 && last_accepted_req.is_some() {
            last_accepted_req.clone().unwrap()
        } else if roll == 1 {
            M6ClientRequest {
                request_id: format!("s-{}", step),
                actor_player_id: pid.into(),
                session_id: sid,
                session_token: tok,
                reconnect_epoch: 1,
                action: ClientActionKind::GatherDeposit {
                    deposit_id: "dep.iron.01".into(),
                    qty: 0,
                },
            }
        } else if roll < 7 {
            let dep = if roll % 2 == 0 { "dep.iron.01" } else { "dep.coal.01" };
            let qty = (next_u32(&mut rng) % 4) as u64 + 1;
            M6ClientRequest {
                request_id: format!("s-{}", step),
                actor_player_id: pid.into(),
                session_id: sid,
                session_token: tok,
                reconnect_epoch: 1,
                action: ClientActionKind::GatherDeposit { deposit_id: dep.into(), qty },
            }
        } else if roll < 13 {
            let item = if roll % 2 == 0 { "resource.iron_ore" } else { "resource.coal" };
            let qty = (next_u32(&mut rng) % 4) as u64 + 1;
            M6ClientRequest {
                request_id: format!("s-{}", step),
                actor_player_id: pid.into(),
                session_id: sid,
                session_token: tok,
                reconnect_epoch: 1,
                action: ClientActionKind::ContributeMachineInput {
                    machine_id: "smelter.stress.01".into(),
                    item_id: item.into(),
                    qty,
                },
            }
        } else if roll < 16 {
            let m = &world.machines["smelter.stress.01"];
            let act = if let Some(ref active) = m.active_op_id {
                ClientActionKind::CompleteMachineBatch {
                    machine_id: "smelter.stress.01".into(),
                    op_id: active.clone(),
                }
            } else {
                batch_seq += 1;
                ClientActionKind::StartMachineBatch {
                    machine_id: "smelter.stress.01".into(),
                    op_id: format!("op-{}", batch_seq),
                }
            };
            M6ClientRequest {
                request_id: format!("s-{}", step),
                actor_player_id: pid.into(),
                session_id: sid,
                session_token: tok,
                reconnect_epoch: 1,
                action: act,
            }
        } else {
            let qty = (next_u32(&mut rng) % 4) as u64 + 1;
            M6ClientRequest {
                request_id: format!("s-{}", step),
                actor_player_id: pid.into(),
                session_id: sid,
                session_token: tok,
                reconnect_epoch: 1,
                action: ClientActionKind::TakeMachineOutput {
                    machine_id: "smelter.stress.01".into(),
                    item_id: "material.iron_ingot".into(),
                    qty,
                },
            }
        };

        let rec = world.apply_action(&sessions, &req);
        if rec.replayed_idempotent {
            idempotent_replays += 1;
        } else if rec.accepted {
            accepted_ops += 1;
            last_accepted_req = Some(req);
        } else if rec.denial_code.as_deref() == Some("INVALID_QUANTITY") {
            illegal_qty_rejected += 1;
        } else if matches!(
            rec.denial_code.as_deref(),
            Some("INSUFFICIENT_STOCK" | "INSUFFICIENT_OUTPUT" | "STARVED_INPUT" | "INSUFFICIENT_DEPOSIT")
        ) {
            insufficient_stock_rejected += 1;
        }

        if step % 500 == 499 {
            continuous_conserved &= world.verify_item_conservation();
            continuous_deposit_bounds &= world.verify_deposit_bounds();
            continuous_unique_ownership &= world.verify_unique_ownership();
        }
    }

    let exact_conservation = continuous_conserved && world.verify_item_conservation();
    let zero_negative_stock = continuous_deposit_bounds
        && world.verify_deposit_bounds()
        && world.inventories.values().all(|inv| inv.values().all(|&q| q > 0));
    let zero_duplicate_ownership = continuous_unique_ownership && world.verify_unique_ownership();
    let accounted_ops_exact =
        accepted_ops + idempotent_replays + illegal_qty_rejected + insufficient_stock_rejected == 10_000;
    let stress_sha256 = world.world_sha256();
    M6026StressReport {
        seed,
        total_ops: 10_000,
        accepted_ops,
        idempotent_replays,
        illegal_qty_rejected,
        insufficient_stock_rejected,
        accounted_ops_exact,
        zero_negative_stock,
        zero_duplicate_ownership,
        exact_conservation,
        stress_sha256,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp_dir(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("wf-f011-ut-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn nine_domains_epoch_security_wal_anchor_truncate_migration_and_m6026() {
        let dir = tmp_dir("core");
        let bak = tmp_dir("bak");
        let mut world = M6PersistedWorld::seeded_m6_world(6001);
        let s_alpha_e1 = AuthSession::issue(M6_AUTH_SECRET, "player_alpha", "s-a1", 1, 100);
        let mut sessions = BTreeMap::from([("s-a1".to_string(), s_alpha_e1.clone())]);

        let req = M6ClientRequest {
            request_id: "r1".into(),
            actor_player_id: "player_alpha".into(),
            session_id: "s-a1".into(),
            session_token: s_alpha_e1.token_mac.clone(),
            reconnect_epoch: 1,
            action: ClientActionKind::PlaceStructure {
                entity_id: "smelter.01".into(),
                build_id: "build.smelter".into(),
                x_mm: 100_000,
                y_mm: 100_000,
                z_mm: 10_000,
                yaw_deg: 0,
            },
        };
        assert!(world.apply_action(&sessions, &req).accepted);
        assert_eq!(world.populated_domain_count(), 9);

        // Tampering processed receipt detail/denial_code MUST fail SNAPSHOT_DIGEST_MISMATCH!
        let mut bad_detail = world.export_verified_snapshot();
        bad_detail.world.processed.get_mut("r1").unwrap().1.detail = "forged_detail".into();
        assert_eq!(
            M6PersistedWorld::verify_and_load_snapshot(&bad_detail).unwrap_err().code,
            "SNAPSHOT_DIGEST_MISMATCH"
        );

        // Write legacy v1.0 snapshot to test REAL staged migration 1.0 -> 1.1 (injected failure + real success + idempotency!)
        let mut legacy = world.clone();
        legacy.world_meta.schema_version = M6_LEGACY_SCHEMA_VERSION.to_string();
        write_verified_snapshot(&dir.join("world.snap.json"), &legacy).unwrap();
        assert_eq!(recover_world_from_dir(&dir).unwrap_err().code, "MIGRATION_REQUIRED");

        let orig_hashes = hash_save_dir(&dir).unwrap();
        assert_eq!(
            migrate_save_staged(&dir, &bak, M6_WORLD_SCHEMA_VERSION, true).unwrap_err().code,
            "MIGRATION_INJECTED_FAILURE"
        );
        assert_eq!(hash_save_dir(&dir).unwrap(), orig_hashes);
        assert_eq!(hash_save_dir(&bak).unwrap(), orig_hashes);
        assert!(!dir.with_extension("staging").exists());

        // Real non-failing staged migration 1.0 -> 1.1 succeeds while preserving 1.0 backup bit-exact!
        let ok_mig = migrate_save_staged(&dir, &bak, M6_WORLD_SCHEMA_VERSION, false).unwrap();
        assert!(!ok_mig.idempotent_noop);
        assert_eq!(ok_mig.from_schema, "1.0");
        assert_eq!(ok_mig.to_schema, "1.1");
        assert_eq!(hash_save_dir(&bak).unwrap(), orig_hashes);
        let noop_mig = migrate_save_staged(&dir, &bak, M6_WORLD_SCHEMA_VERSION, false).unwrap();
        assert!(noop_mig.idempotent_noop);
        assert_eq!(hash_save_dir(&bak).unwrap(), orig_hashes);

        // WAL integrity: anchored to snapshot world_sha256, checks revision, truncates torn tail so next append recovers!
        let anchor_sha = world.world_sha256();
        let req2 = M6ClientRequest {
            request_id: "r2".into(),
            actor_player_id: "player_alpha".into(),
            session_id: "s-a1".into(),
            session_token: s_alpha_e1.token_mac.clone(),
            reconnect_epoch: 1,
            action: ClientActionKind::GatherDeposit { deposit_id: "dep.iron.01".into(), qty: 4 },
        };
        let f1_good = M6WalFrame::build(1, &anchor_sha, M6WalPayload::ClientAction { request: req2.clone() }, world.revision + 1);
        let f1_bad_rev = M6WalFrame::build(1, &anchor_sha, M6WalPayload::ClientAction { request: req2.clone() }, world.revision + 99);
        let f1_wrong_anchor = M6WalFrame::build(1, GENESIS_PREV_HASH, M6WalPayload::ClientAction { request: req2.clone() }, world.revision + 1);

        // Wrong snapshot anchor fails CORRUPT_WAL_CHAIN
        fs::write(dir.join("world.wal"), format!("{}\n", serde_json::to_string(&f1_wrong_anchor).unwrap())).unwrap();
        assert_eq!(recover_world_from_dir(&dir).unwrap_err().code, "CORRUPT_WAL_CHAIN");

        // Valid hash but wrong expected_post_revision fails CORRUPT_WAL_REVISION
        fs::write(dir.join("world.wal"), format!("{}\n", serde_json::to_string(&f1_bad_rev).unwrap())).unwrap();
        assert_eq!(recover_world_from_dir(&dir).unwrap_err().code, "CORRUPT_WAL_REVISION");

        // Terminated corrupt final frame fails CORRUPT_WAL_FRAME
        fs::write(
            dir.join("world.wal"),
            format!("{}\n{{\"corrupt_terminated\":true}}\n", serde_json::to_string(&f1_good).unwrap()),
        )
        .unwrap();
        assert_eq!(recover_world_from_dir(&dir).unwrap_err().code, "CORRUPT_WAL_FRAME");

        // Unterminated torn tail truncated cleanly on disk -> subsequent WAL append + recovery succeeds!
        fs::write(
            dir.join("world.wal"),
            format!("{}\n{{\"seq\":2,\"partial_torn", serde_json::to_string(&f1_good).unwrap()),
        )
        .unwrap();
        let (mut rec_w, sum) = recover_and_repair_world_dir(&dir).unwrap();
        assert_eq!(sum.frames_replayed, 1);
        assert!(sum.torn_tail_discarded > 0);

        // Journaled BumpReconnectEpoch + post-torn-tail WAL append!
        let new_ep = rec_w.advance_player_reconnect_epoch("player_alpha").unwrap();
        assert_eq!(new_ep, 2);
        let f2_bump = M6WalFrame::build(
            2,
            &sum.last_frame_hash,
            M6WalPayload::BumpReconnectEpoch {
                player_id: "player_alpha".into(),
                expected_new_epoch: 2,
            },
            rec_w.revision,
        );
        append_wal_frame(&dir.join("world.wal"), &f2_bump).unwrap();
        let (rec_w2, sum2) = recover_world_from_dir(&dir).unwrap();
        assert_eq!(sum2.frames_replayed, 2);
        assert_eq!(sum2.torn_tail_discarded, 0);
        assert_eq!(rec_w2.players["player_alpha"].reconnect_epoch, 2);
        assert_eq!(rec_w2.world_sha256(), rec_w.world_sha256());

        // Stale epoch-1 session security tests:
        // (a) epoch-1 session spoofing req.reconnect_epoch=2 MUST fail SESSION_EPOCH_MISMATCH!
        let mut spoof_req = req2.clone();
        spoof_req.request_id = "r-spoof".into();
        spoof_req.reconnect_epoch = 2;
        assert_eq!(
            rec_w.apply_action(&sessions, &spoof_req).denial_code.as_deref(),
            Some("SESSION_EPOCH_MISMATCH")
        );
        // (b) epoch-1 session with req.reconnect_epoch=1 trying to probe replay "r2" MUST fail STALE_RECONNECT_EPOCH BEFORE processed!
        assert_eq!(
            rec_w.apply_action(&sessions, &req2).denial_code.as_deref(),
            Some("STALE_RECONNECT_EPOCH")
        );
        // (c) valid bumped epoch-2 session CAN replay "r2" idempotently!
        let s_alpha_e2 = AuthSession::issue(M6_AUTH_SECRET, "player_alpha", "s-a2", 2, 100);
        sessions.insert("s-a2".into(), s_alpha_e2.clone());
        let mut valid_replay = req2;
        valid_replay.session_id = "s-a2".into();
        valid_replay.session_token = s_alpha_e2.token_mac;
        valid_replay.reconnect_epoch = 2;
        let rep = rec_w.apply_action(&sessions, &valid_replay);
        assert!(rep.accepted && rep.replayed_idempotent);

        // M6-026 stress check
        let stress = run_m6_026_conservation_stress(0x6011_2026);
        assert!(stress.accounted_ops_exact && stress.exact_conservation && stress.zero_negative_stock && stress.zero_duplicate_ownership);

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&bak);
    }
}
