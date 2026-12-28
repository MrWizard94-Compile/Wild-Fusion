//! Wild Fusion — Milestone M6 WP-F-009 Pure Deterministic Diagnostics Core
//! Covers:
//!   - M6-013: All 7 docs/02 §8.2 machine states (`idle`, `running`, `no_input`, `output_blocked`,
//!             `no_power`, `disabled`, `faulted`) + denied action feedback, redundant non-color
//!             icon + badge + text + recovery hint, server-confirmed IF-08 read-only projection.
//!   - RC-R-102 (M6 bounded; M7 extended variants remain under WP-F-017): route, buffer, storage,
//!             connection, and permission faults; visible capacity exact match against authoritative
//!             ledger; fail-closed negative controls (misleading healthy projection, unauthorized
//!             inspection, stale revision, digest tamper, invented ETA when halted, optimistic
//!             local commit / disconnect success, and capacity ledger mismatch).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wf_architecture_contracts::{
    CanonicalHasher, FaultDiagnosticView, IntentOutcomeView, MachineProjectionView,
    MachineVisualState, PowerNetworkProjectionView, PredictionLifecycle,
    PresentationCommandIntent, ProjectionReceiver, ReadOnlyProjectionSnapshot,
    IF08_SCHEMA_VERSION,
};
use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};

pub const M6_DIAGNOSTICS_SCHEMA_VERSION: &str = "1.0";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticError {
    pub code: String,
    pub message: String,
}

impl DiagnosticError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

/// All 7 canonical docs/02 §8.2 machine states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthoritativeMachineStatus {
    Idle,
    Running,
    NoInput,
    OutputBlocked,
    NoPower,
    Disabled,
    Faulted,
}

impl AuthoritativeMachineStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::NoInput => "no_input",
            Self::OutputBlocked => "output_blocked",
            Self::NoPower => "no_power",
            Self::Disabled => "disabled",
            Self::Faulted => "faulted",
        }
    }

    pub fn non_color_shape(&self) -> &'static str {
        match self {
            Self::Idle => "CIRCLE_HOLLOW",
            Self::Running => "TRIANGLE_PLAY",
            Self::NoInput => "DIAMOND_EMPTY",
            Self::OutputBlocked => "OCTAGON_FULL",
            Self::NoPower => "LIGHTNING_SLASH",
            Self::Disabled => "CIRCLE_PAUSE",
            Self::Faulted => "TRIANGLE_EXCLAMATION",
        }
    }

    pub fn non_color_badge(&self) -> &'static str {
        match self {
            Self::Idle => "[IDLE]",
            Self::Running => "[RUN]",
            Self::NoInput => "[EMPTY]",
            Self::OutputBlocked => "[FULL]",
            Self::NoPower => "[NOPWR]",
            Self::Disabled => "[DISABLED]",
            Self::Faulted => "[FAULT]",
        }
    }

    pub fn is_fault_or_halted(&self) -> bool {
        !matches!(self, Self::Idle | Self::Running)
    }

    pub fn to_if08_visual(&self) -> MachineVisualState {
        match self {
            Self::Idle => MachineVisualState::Idle,
            Self::Running => MachineVisualState::Running,
            Self::NoInput => MachineVisualState::FaultFuelEmpty,
            Self::OutputBlocked => MachineVisualState::BlockedBufferFull,
            Self::NoPower => MachineVisualState::FaultPowerCut,
            Self::Disabled => MachineVisualState::Idle,
            Self::Faulted => MachineVisualState::FaultPowerCut,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InfrastructureFaultKind {
    RouteDisconnected,
    BufferOverflowBackpressure,
    StorageCapacityFull,
    ConnectionDegradedReconnecting,
    PermissionDeniedAction,
}

impl InfrastructureFaultKind {
    pub fn code(&self) -> &'static str {
        match self {
            Self::RouteDisconnected => "ROUTE_DISCONNECTED",
            Self::BufferOverflowBackpressure => "BUFFER_OVERFLOW_BACKPRESSURE",
            Self::StorageCapacityFull => "STORAGE_CAPACITY_FULL",
            Self::ConnectionDegradedReconnecting => "CONNECTION_DEGRADED_RECONNECTING",
            Self::PermissionDeniedAction => "PERMISSION_DENIED_ACTION",
        }
    }

    pub fn non_color_shape(&self) -> &'static str {
        match self {
            Self::RouteDisconnected => "BROKEN_LINK",
            Self::BufferOverflowBackpressure => "DOUBLE_BAR_STOP",
            Self::StorageCapacityFull => "BOX_LOCKED_FULL",
            Self::ConnectionDegradedReconnecting => "SIGNAL_SLASH",
            Self::PermissionDeniedAction => "SHIELD_X",
        }
    }

    pub fn non_color_badge(&self) -> &'static str {
        match self {
            Self::RouteDisconnected => "[NO_ROUTE]",
            Self::BufferOverflowBackpressure => "[BUF_FULL]",
            Self::StorageCapacityFull => "[STR_FULL]",
            Self::ConnectionDegradedReconnecting => "[RECONN]",
            Self::PermissionDeniedAction => "[DENIED]",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoritativeMachineLedger {
    pub machine_id: String,
    pub archetype_id: String,
    pub region_id: String,
    pub pos_mm: [i64; 3],
    pub status: AuthoritativeMachineStatus,
    pub fault_detail: Option<String>,
    pub input_used: u64,
    pub input_max: u64,
    pub output_used: u64,
    pub output_max: u64,
    pub completed_jobs: u64,
    pub power_allocated_kw: u64,
    pub power_demand_kw: u64,
    pub remaining_eta_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoritativeStorageLedger {
    pub storage_id: String,
    pub region_id: String,
    pub used_items: u64,
    pub max_items: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoritativeRouteLedger {
    pub route_id: String,
    pub from_node: String,
    pub to_node: String,
    pub connected: bool,
    pub buffered_items: u64,
    pub capacity_items: u64,
    pub backpressured: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoritativeFactoryState {
    pub schema_version: String,
    pub revision: u64,
    pub sim_tick: u64,
    pub region_id: String,
    pub network_connected: bool,
    pub network_rtt_ms: u64,
    pub generator_kw: u64,
    pub generator_demand_kw: u64,
    pub generator_coal_units: u64,
    pub machines: BTreeMap<String, AuthoritativeMachineLedger>,
    pub storages: BTreeMap<String, AuthoritativeStorageLedger>,
    pub routes: BTreeMap<String, AuthoritativeRouteLedger>,
    pub recent_intent_outcomes: Vec<IntentOutcomeView>,
}

/// Player-facing read-only diagnostic card derived strictly from authoritative state + IF-08 snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineDiagnosticCard {
    pub machine_id: String,
    pub status: AuthoritativeMachineStatus,
    pub non_color_shape: String,
    pub non_color_badge: String,
    pub explanation_text: String,
    pub recovery_hint: String,
    pub visible_input_used: u64,
    pub visible_input_max: u64,
    pub visible_output_used: u64,
    pub visible_output_max: u64,
    pub visible_power_allocated_kw: u64,
    pub visible_power_demand_kw: u64,
    pub eta_ms: Option<u64>,
    pub server_confirmed_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageDiagnosticCard {
    pub storage_id: String,
    pub visible_used_items: u64,
    pub visible_max_items: u64,
    pub full_fault_active: bool,
    pub non_color_shape: String,
    pub non_color_badge: String,
    pub explanation_text: String,
    pub recovery_hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteDiagnosticCard {
    pub route_id: String,
    pub connected: bool,
    pub visible_buffered: u64,
    pub visible_capacity: u64,
    pub backpressured: bool,
    pub non_color_shape: String,
    pub non_color_badge: String,
    pub explanation_text: String,
    pub recovery_hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticProjectionBundle {
    pub schema_version: String,
    pub viewer_player_id: String,
    pub viewer_role: String,
    pub server_confirmed_revision: u64,
    pub connection_healthy: bool,
    pub connection_badge: String,
    pub connection_shape: String,
    pub machine_cards: Vec<MachineDiagnosticCard>,
    pub storage_cards: Vec<StorageDiagnosticCard>,
    pub route_cards: Vec<RouteDiagnosticCard>,
    pub active_faults: Vec<FaultDiagnosticView>,
    pub if08_snapshot: ReadOnlyProjectionSnapshot,
    pub bundle_sha256: String,
}

impl DiagnosticProjectionBundle {
    pub fn compute_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f009-diag-bundle/1.0");
        h.write_str(&self.schema_version);
        h.write_str(&self.viewer_player_id);
        h.write_str(&self.viewer_role);
        h.write_u64(self.server_confirmed_revision);
        h.write_bool(self.connection_healthy);
        h.write_str(&self.connection_badge);
        h.write_str(&self.connection_shape);
        h.write_str(&self.if08_snapshot.canonical_sha256);

        h.write_u64(self.machine_cards.len() as u64);
        for c in &self.machine_cards {
            h.write_str(&c.machine_id);
            h.write_str(c.status.as_str());
            h.write_str(&c.non_color_shape);
            h.write_str(&c.non_color_badge);
            h.write_str(&c.explanation_text);
            h.write_str(&c.recovery_hint);
            h.write_u64(c.visible_input_used);
            h.write_u64(c.visible_input_max);
            h.write_u64(c.visible_output_used);
            h.write_u64(c.visible_output_max);
            h.write_u64(c.visible_power_allocated_kw);
            h.write_u64(c.visible_power_demand_kw);
            h.write_bool(c.eta_ms.is_some());
            if let Some(e) = c.eta_ms {
                h.write_u64(e);
            }
            h.write_u64(c.server_confirmed_revision);
        }

        h.write_u64(self.storage_cards.len() as u64);
        for s in &self.storage_cards {
            h.write_str(&s.storage_id);
            h.write_u64(s.visible_used_items);
            h.write_u64(s.visible_max_items);
            h.write_bool(s.full_fault_active);
            h.write_str(&s.non_color_shape);
            h.write_str(&s.non_color_badge);
            h.write_str(&s.explanation_text);
            h.write_str(&s.recovery_hint);
        }

        h.write_u64(self.route_cards.len() as u64);
        for r in &self.route_cards {
            h.write_str(&r.route_id);
            h.write_bool(r.connected);
            h.write_u64(r.visible_buffered);
            h.write_u64(r.visible_capacity);
            h.write_bool(r.backpressured);
            h.write_str(&r.non_color_shape);
            h.write_str(&r.non_color_badge);
            h.write_str(&r.explanation_text);
            h.write_str(&r.recovery_hint);
        }

        h.write_u64(self.active_faults.len() as u64);
        for f in &self.active_faults {
            h.write_str(&f.fault_id);
            h.write_str(&f.severity);
            h.write_str(&f.region_id);
            h.write_str(&f.code);
            h.write_str(&f.accessible_label);
            h.write_str(&f.non_color_shape);
        }
        h.finalize_hex()
    }
}

fn role_str(r: RoleTier) -> &'static str {
    match r {
        RoleTier::Owner => "Owner",
        RoleTier::GroupMember => "GroupMember",
        RoleTier::Visitor => "Visitor",
        RoleTier::Unauthorized => "Unauthorized",
    }
}

fn explain_machine(m: &AuthoritativeMachineLedger) -> (String, String) {
    match m.status {
        AuthoritativeMachineStatus::Idle => (
            format!("{} is idle and ready for inputs ({}/{} in, {}/{} out).", m.machine_id, m.input_used, m.input_max, m.output_used, m.output_max),
            "Load recipe inputs or trigger batch start.".to_string(),
        ),
        AuthoritativeMachineStatus::Running => (
            format!("{} is running at {}/{} kW (ETA {} ms).", m.machine_id, m.power_allocated_kw, m.power_demand_kw, m.remaining_eta_ms.unwrap_or(0)),
            "No action required; production active.".to_string(),
        ),
        AuthoritativeMachineStatus::NoInput => (
            format!("{} halted: missing required recipe inputs ({}/{} buffered).", m.machine_id, m.input_used, m.input_max),
            "Deliver required ore/ingots/fuel via conveyor or manual deposit.".to_string(),
        ),
        AuthoritativeMachineStatus::OutputBlocked => (
            format!("{} halted: output buffer full ({}/{}).", m.machine_id, m.output_used, m.output_max),
            "Withdraw finished items or clear downstream conveyor/storage blockage.".to_string(),
        ),
        AuthoritativeMachineStatus::NoPower => (
            format!("{} halted: insufficient power ({}/{} kW allocated).", m.machine_id, m.power_allocated_kw, m.power_demand_kw),
            "Refuel generator, close breaker, or shed excess load on the electrical grid.".to_string(),
        ),
        AuthoritativeMachineStatus::Disabled => (
            format!("{} is manually disabled by operator.", m.machine_id),
            "Toggle machine enabled state when ready to resume.".to_string(),
        ),
        AuthoritativeMachineStatus::Faulted => (
            format!(
                "{} faulted: {}.",
                m.machine_id,
                m.fault_detail.as_deref().unwrap_or("authoritative integrity fault")
            ),
            "Inspect machine fault log, repair or reset fault condition before restarting.".to_string(),
        ),
    }
}

impl AuthoritativeFactoryState {
    pub fn seeded_m6_baseline() -> Self {
        let mut machines = BTreeMap::new();
        machines.insert(
            "assembler.01".to_string(),
            AuthoritativeMachineLedger {
                machine_id: "assembler.01".to_string(),
                archetype_id: "build.assembler".to_string(),
                region_id: "reg:0_0".to_string(),
                pos_mm: [104_000, 100_000, 10_000],
                status: AuthoritativeMachineStatus::Running,
                fault_detail: None,
                input_used: 4,
                input_max: 16,
                output_used: 0,
                output_max: 4,
                completed_jobs: 2,
                power_allocated_kw: 4,
                power_demand_kw: 4,
                remaining_eta_ms: Some(4_000),
            },
        );
        let mut storages = BTreeMap::new();
        storages.insert(
            "storage.01".to_string(),
            AuthoritativeStorageLedger {
                storage_id: "storage.01".to_string(),
                region_id: "reg:0_0".to_string(),
                used_items: 6,
                max_items: 16,
            },
        );
        let mut routes = BTreeMap::new();
        routes.insert(
            "belt.01".to_string(),
            AuthoritativeRouteLedger {
                route_id: "belt.01".to_string(),
                from_node: "smelter.01".to_string(),
                to_node: "assembler.01".to_string(),
                connected: true,
                buffered_items: 2,
                capacity_items: 6,
                backpressured: false,
            },
        );
        Self {
            schema_version: M6_DIAGNOSTICS_SCHEMA_VERSION.to_string(),
            revision: 1,
            sim_tick: 30,
            region_id: "reg:0_0".to_string(),
            network_connected: true,
            network_rtt_ms: 42,
            generator_kw: 10,
            generator_demand_kw: 4,
            generator_coal_units: 12,
            machines,
            storages,
            routes,
            recent_intent_outcomes: Vec::new(),
        }
    }

    pub fn default_permissions() -> PermissionRegistry {
        let mut p = PermissionRegistry::default();
        p.set_role("player_owner", RoleTier::Owner);
        p.set_role("player_group", RoleTier::GroupMember);
        p.set_role("player_visitor", RoleTier::Visitor);
        p.set_role("player_unauth", RoleTier::Unauthorized);
        p
    }

    /// Generates an authorized, server-confirmed IF-08 read-only diagnostic projection.
    /// Rejects unauthorized private inspection fail-closed with ZERO leaked inventory/capacity data!
    pub fn build_diagnostic_projection(
        &self,
        perms: &PermissionRegistry,
        viewer_player_id: &str,
    ) -> Result<DiagnosticProjectionBundle, DiagnosticError> {
        if !perms.check(viewer_player_id, Capability::StructureView)
            || !perms.check(viewer_player_id, Capability::InventoryView)
        {
            return Err(DiagnosticError::new(
                "UNAUTHORIZED_INSPECTION",
                format!("actor '{}' lacks StructureView+InventoryView for private diagnostics", viewer_player_id),
            ));
        }

        let role = perms.role_of(viewer_player_id);
        let mut machine_cards = Vec::new();
        let mut if08_machines = Vec::new();
        let mut active_faults = Vec::new();

        for (k, m) in &self.machines {
            if k != &m.machine_id {
                return Err(DiagnosticError::new("CORRUPT_LEDGER_KEY", "machine map key != machine_id"));
            }
            // Enforce zero invented ETA when machine is not Running!
            let eta_ms = if m.status == AuthoritativeMachineStatus::Running {
                m.remaining_eta_ms
            } else {
                None
            };
            let (explanation_text, recovery_hint) = explain_machine(m);
            let card = MachineDiagnosticCard {
                machine_id: m.machine_id.clone(),
                status: m.status,
                non_color_shape: m.status.non_color_shape().to_string(),
                non_color_badge: m.status.non_color_badge().to_string(),
                explanation_text: explanation_text.clone(),
                recovery_hint: recovery_hint.clone(),
                visible_input_used: m.input_used,
                visible_input_max: m.input_max,
                visible_output_used: m.output_used,
                visible_output_max: m.output_max,
                visible_power_allocated_kw: m.power_allocated_kw,
                visible_power_demand_kw: m.power_demand_kw,
                eta_ms,
                server_confirmed_revision: self.revision,
            };
            if m.status.is_fault_or_halted() {
                active_faults.push(FaultDiagnosticView {
                    fault_id: format!("flt:machine:{}:{}", m.machine_id, m.status.as_str()),
                    severity: if matches!(m.status, AuthoritativeMachineStatus::Faulted | AuthoritativeMachineStatus::NoPower) {
                        "CRITICAL".to_string()
                    } else {
                        "WARNING".to_string()
                    },
                    region_id: m.region_id.clone(),
                    code: format!("MACHINE_{}", m.status.as_str().to_uppercase()),
                    accessible_label: format!("{} {} Recovery: {}", m.status.non_color_badge(), explanation_text, recovery_hint),
                    non_color_shape: m.status.non_color_shape().to_string(),
                });
            }
            if08_machines.push(MachineProjectionView {
                machine_id: m.machine_id.clone(),
                archetype_id: m.archetype_id.clone(),
                region_id: m.region_id.clone(),
                pos_mm: m.pos_mm,
                state: m.status.to_if08_visual(),
                reason_code: format!("MACHINE_{}", m.status.as_str().to_uppercase()),
                input_buffered: m.input_used,
                output_buffered: m.output_used,
                completed_jobs: m.completed_jobs,
                power_allocated_mw: m.power_allocated_kw,
                power_demand_mw: m.power_demand_kw,
            });
            machine_cards.push(card);
        }

        let mut storage_cards = Vec::new();
        for (k, st) in &self.storages {
            if k != &st.storage_id {
                return Err(DiagnosticError::new("CORRUPT_LEDGER_KEY", "storage map key != storage_id"));
            }
            let full = st.used_items >= st.max_items;
            let (shape, badge, expl, hint) = if full {
                let fk = InfrastructureFaultKind::StorageCapacityFull;
                active_faults.push(FaultDiagnosticView {
                    fault_id: format!("flt:storage:{}", st.storage_id),
                    severity: "WARNING".to_string(),
                    region_id: st.region_id.clone(),
                    code: fk.code().to_string(),
                    accessible_label: format!("{} Storage {} full ({}/{}). Withdraw or add storage.", fk.non_color_badge(), st.storage_id, st.used_items, st.max_items),
                    non_color_shape: fk.non_color_shape().to_string(),
                });
                (
                    fk.non_color_shape(),
                    fk.non_color_badge(),
                    format!("Storage {} is full ({}/{}).", st.storage_id, st.used_items, st.max_items),
                    "Withdraw items or place an additional storage container.".to_string(),
                )
            } else {
                (
                    "BOX_OK",
                    "[STORAGE_OK]",
                    format!("Storage {} has free capacity ({}/{}).", st.storage_id, st.used_items, st.max_items),
                    "No action required.".to_string(),
                )
            };
            storage_cards.push(StorageDiagnosticCard {
                storage_id: st.storage_id.clone(),
                visible_used_items: st.used_items,
                visible_max_items: st.max_items,
                full_fault_active: full,
                non_color_shape: shape.to_string(),
                non_color_badge: badge.to_string(),
                explanation_text: expl,
                recovery_hint: hint,
            });
        }

        let mut route_cards = Vec::new();
        for (k, r) in &self.routes {
            if k != &r.route_id {
                return Err(DiagnosticError::new("CORRUPT_LEDGER_KEY", "route map key != route_id"));
            }
            let (shape, badge, expl, hint) = if !r.connected {
                let fk = InfrastructureFaultKind::RouteDisconnected;
                active_faults.push(FaultDiagnosticView {
                    fault_id: format!("flt:route:{}", r.route_id),
                    severity: "CRITICAL".to_string(),
                    region_id: self.region_id.clone(),
                    code: fk.code().to_string(),
                    accessible_label: format!("{} Route {} disconnected ({} -> {}). Reconnect belt segments.", fk.non_color_badge(), r.route_id, r.from_node, r.to_node),
                    non_color_shape: fk.non_color_shape().to_string(),
                });
                (
                    fk.non_color_shape(),
                    fk.non_color_badge(),
                    format!("Route {} disconnected between {} and {}.", r.route_id, r.from_node, r.to_node),
                    "Reconnect conveyor segment from output port to destination input port.".to_string(),
                )
            } else if r.backpressured || r.buffered_items >= r.capacity_items {
                let fk = InfrastructureFaultKind::BufferOverflowBackpressure;
                active_faults.push(FaultDiagnosticView {
                    fault_id: format!("flt:buffer:{}", r.route_id),
                    severity: "WARNING".to_string(),
                    region_id: self.region_id.clone(),
                    code: fk.code().to_string(),
                    accessible_label: format!("{} Route {} buffer full/backpressured ({}/{}). Clear downstream bottleneck.", fk.non_color_badge(), r.route_id, r.buffered_items, r.capacity_items),
                    non_color_shape: fk.non_color_shape().to_string(),
                });
                (
                    fk.non_color_shape(),
                    fk.non_color_badge(),
                    format!("Route {} backpressured ({}/{} buffered).", r.route_id, r.buffered_items, r.capacity_items),
                    "Clear downstream machine or storage capacity so conveyor flow resumes.".to_string(),
                )
            } else {
                (
                    "ARROW_FLOW",
                    "[ROUTE_OK]",
                    format!("Route {} flowing ({}/{} buffered).", r.route_id, r.buffered_items, r.capacity_items),
                    "No action required.".to_string(),
                )
            };
            route_cards.push(RouteDiagnosticCard {
                route_id: r.route_id.clone(),
                connected: r.connected,
                visible_buffered: r.buffered_items,
                visible_capacity: r.capacity_items,
                backpressured: r.backpressured,
                non_color_shape: shape.to_string(),
                non_color_badge: badge.to_string(),
                explanation_text: expl,
                recovery_hint: hint,
            });
        }

        let (conn_badge, conn_shape) = if self.network_connected {
            ("[CONNECTED]", "SIGNAL_OK")
        } else {
            let fk = InfrastructureFaultKind::ConnectionDegradedReconnecting;
            active_faults.push(FaultDiagnosticView {
                fault_id: "flt:connection:link".to_string(),
                severity: "CRITICAL".to_string(),
                region_id: self.region_id.clone(),
                code: fk.code().to_string(),
                accessible_label: format!("{} Connection lost; awaiting authoritative server reconnect.", fk.non_color_badge()),
                non_color_shape: fk.non_color_shape().to_string(),
            });
            (fk.non_color_badge(), fk.non_color_shape())
        };

        for out in &self.recent_intent_outcomes {
            if !out.authoritative_accepted {
                let fk = InfrastructureFaultKind::PermissionDeniedAction;
                active_faults.push(FaultDiagnosticView {
                    fault_id: format!("flt:denied:{}", out.request_id),
                    severity: "WARNING".to_string(),
                    region_id: self.region_id.clone(),
                    code: out.reason_code.clone(),
                    accessible_label: format!(
                        "{} Action '{}' denied for {}: {}. Recovery: request owner/group permission or verify preconditions.",
                        fk.non_color_badge(),
                        out.operation,
                        out.actor_id,
                        out.reason_code
                    ),
                    non_color_shape: fk.non_color_shape().to_string(),
                });
            }
        }

        let grid_healthy = self.generator_kw >= self.generator_demand_kw && self.generator_coal_units > 0;
        let if08_snapshot = ReadOnlyProjectionSnapshot {
            schema_version: IF08_SCHEMA_VERSION.to_string(),
            snapshot_revision: self.revision,
            sim_tick: self.sim_tick,
            region_id: self.region_id.clone(),
            viewer_player_id: viewer_player_id.to_string(),
            viewer_role: role_str(role).to_string(),
            machines: if08_machines,
            power_networks: vec![PowerNetworkProjectionView {
                network_id: "net.starter.01".to_string(),
                network_revision: self.revision,
                generation_mw: self.generator_kw,
                demand_mw: self.generator_demand_kw,
                fuel_units_remaining: self.generator_coal_units,
                grid_healthy,
                fault_reason: if grid_healthy { None } else { Some("POWER_SHORTAGE".to_string()) },
            }],
            escrow_transfers: vec![],
            intent_outcomes: self.recent_intent_outcomes.clone(),
            active_faults: active_faults.clone(),
            canonical_sha256: String::new(),
        }
        .seal();

        let mut bundle = DiagnosticProjectionBundle {
            schema_version: M6_DIAGNOSTICS_SCHEMA_VERSION.to_string(),
            viewer_player_id: viewer_player_id.to_string(),
            viewer_role: role_str(role).to_string(),
            server_confirmed_revision: self.revision,
            connection_healthy: self.network_connected,
            connection_badge: conn_badge.to_string(),
            connection_shape: conn_shape.to_string(),
            machine_cards,
            storage_cards,
            route_cards,
            active_faults,
            if08_snapshot,
            bundle_sha256: String::new(),
        };
        bundle.bundle_sha256 = bundle.compute_sha256();
        Ok(bundle)
    }

    /// Strict fail-closed projection truthfulness auditor (RC-R-102 negative control enforcer):
    /// Rejects:
    /// - Digest tamper (`BUNDLE_DIGEST_MISMATCH` / `PROJECTION_DIGEST_MISMATCH`)
    /// - Misleading healthy state (`MISLEADING_HEALTHY_PROJECTION`)
    /// - Visible capacity vs authoritative ledger drift (`CAPACITY_LEDGER_MISMATCH`)
    /// - Invented ETA when machine is not `Running` (`INVENTED_ETA_WHEN_HALTED`)
    /// - Missing redundant non-color shape/badge/explanation/recovery hint (`MISSING_NON_COLOR_DIAGNOSTIC`)
    pub fn validate_projection_truthfulness(
        &self,
        bundle: &DiagnosticProjectionBundle,
    ) -> Result<(), DiagnosticError> {
        if bundle.schema_version != M6_DIAGNOSTICS_SCHEMA_VERSION {
            return Err(DiagnosticError::new("UNSUPPORTED_SCHEMA_VERSION", &bundle.schema_version));
        }
        if bundle.compute_sha256() != bundle.bundle_sha256 {
            return Err(DiagnosticError::new("BUNDLE_DIGEST_MISMATCH", "diagnostic bundle digest mismatch"));
        }
        bundle
            .if08_snapshot
            .verify_integrity()
            .map_err(|e| DiagnosticError::new(&e.code, e.detail))?;
        if bundle.server_confirmed_revision != self.revision
            || bundle.if08_snapshot.snapshot_revision != self.revision
        {
            return Err(DiagnosticError::new("REVISION_MISMATCH", "projection revision != authoritative revision"));
        }
        if bundle.if08_snapshot.viewer_player_id != bundle.viewer_player_id
            || bundle.if08_snapshot.viewer_role != bundle.viewer_role
        {
            return Err(DiagnosticError::new("VIEWER_MISMATCH", "bundle viewer identity != IF-08 snapshot viewer"));
        }
        if bundle.active_faults != bundle.if08_snapshot.active_faults {
            return Err(DiagnosticError::new("ACTIVE_FAULTS_PARITY_MISMATCH", "bundle active_faults != IF-08 snapshot active_faults"));
        }
        if bundle.connection_healthy != self.network_connected {
            return Err(DiagnosticError::new("MISLEADING_HEALTHY_PROJECTION", "connection state disagrees with authority"));
        }
        if !self.network_connected
            && !bundle.active_faults.iter().any(|f| f.code == "CONNECTION_DEGRADED_RECONNECTING")
        {
            return Err(DiagnosticError::new("MISLEADING_HEALTHY_PROJECTION", "disconnected link omitted from active_faults"));
        }

        if bundle.machine_cards.len() != self.machines.len() {
            return Err(DiagnosticError::new("MISSING_MACHINE_DIAGNOSTIC", "machine count mismatch"));
        }
        let mut seen_machines = std::collections::BTreeSet::new();
        for card in &bundle.machine_cards {
            if !seen_machines.insert(card.machine_id.as_str()) {
                return Err(DiagnosticError::new("DUPLICATE_DIAGNOSTIC_CARD", &card.machine_id));
            }
            let auth = self
                .machines
                .get(&card.machine_id)
                .ok_or_else(|| DiagnosticError::new("UNKNOWN_MACHINE_IN_PROJECTION", &card.machine_id))?;
            if card.status != auth.status {
                return Err(DiagnosticError::new(
                    "MISLEADING_HEALTHY_PROJECTION",
                    format!("machine {} status {:?} != authoritative {:?}", card.machine_id, card.status, auth.status),
                ));
            }
            if card.visible_input_used != auth.input_used
                || card.visible_input_max != auth.input_max
                || card.visible_output_used != auth.output_used
                || card.visible_output_max != auth.output_max
                || card.visible_power_allocated_kw != auth.power_allocated_kw
                || card.visible_power_demand_kw != auth.power_demand_kw
            {
                return Err(DiagnosticError::new(
                    "CAPACITY_LEDGER_MISMATCH",
                    format!("machine {} visible capacity/power mismatches authoritative ledger", card.machine_id),
                ));
            }
            if card.status != AuthoritativeMachineStatus::Running && card.eta_ms.is_some() {
                return Err(DiagnosticError::new(
                    "INVENTED_ETA_WHEN_HALTED",
                    format!("halted machine {} illegally advertises eta_ms", card.machine_id),
                ));
            }
            if card.non_color_shape.trim().is_empty()
                || card.non_color_badge.trim().is_empty()
                || card.explanation_text.trim().is_empty()
                || card.recovery_hint.trim().is_empty()
            {
                return Err(DiagnosticError::new("MISSING_NON_COLOR_DIAGNOSTIC", "empty shape/badge/text/hint"));
            }
            if auth.status.is_fault_or_halted()
                && !bundle.active_faults.iter().any(|f| f.code == format!("MACHINE_{}", auth.status.as_str().to_uppercase()))
            {
                return Err(DiagnosticError::new("MISLEADING_HEALTHY_PROJECTION", "halted machine omitted from active_faults"));
            }
        }

        if bundle.storage_cards.len() != self.storages.len() {
            return Err(DiagnosticError::new("MISSING_STORAGE_DIAGNOSTIC", "storage count mismatch"));
        }
        let mut seen_storages = std::collections::BTreeSet::new();
        for sc in &bundle.storage_cards {
            if !seen_storages.insert(sc.storage_id.as_str()) {
                return Err(DiagnosticError::new("DUPLICATE_DIAGNOSTIC_CARD", &sc.storage_id));
            }
            let auth = self
                .storages
                .get(&sc.storage_id)
                .ok_or_else(|| DiagnosticError::new("UNKNOWN_STORAGE_IN_PROJECTION", &sc.storage_id))?;
            if sc.visible_used_items != auth.used_items || sc.visible_max_items != auth.max_items {
                return Err(DiagnosticError::new("CAPACITY_LEDGER_MISMATCH", "storage capacity mismatch"));
            }
            if auth.used_items >= auth.max_items
                && (!sc.full_fault_active
                    || !bundle.active_faults.iter().any(|f| f.code == "STORAGE_CAPACITY_FULL"))
            {
                return Err(DiagnosticError::new("MISLEADING_HEALTHY_PROJECTION", "full storage reported healthy"));
            }
        }

        if bundle.route_cards.len() != self.routes.len() {
            return Err(DiagnosticError::new("MISSING_ROUTE_DIAGNOSTIC", "route count mismatch"));
        }
        let mut seen_routes = std::collections::BTreeSet::new();
        for rc in &bundle.route_cards {
            if !seen_routes.insert(rc.route_id.as_str()) {
                return Err(DiagnosticError::new("DUPLICATE_DIAGNOSTIC_CARD", &rc.route_id));
            }
            let auth = self
                .routes
                .get(&rc.route_id)
                .ok_or_else(|| DiagnosticError::new("UNKNOWN_ROUTE_IN_PROJECTION", &rc.route_id))?;
            if rc.visible_buffered != auth.buffered_items
                || rc.visible_capacity != auth.capacity_items
                || rc.connected != auth.connected
                || rc.backpressured != auth.backpressured
            {
                return Err(DiagnosticError::new("CAPACITY_LEDGER_MISMATCH", "route state/buffer mismatch"));
            }
            if !auth.connected
                && !bundle.active_faults.iter().any(|f| f.code == "ROUTE_DISCONNECTED")
            {
                return Err(DiagnosticError::new("MISLEADING_HEALTHY_PROJECTION", "disconnected route omitted from active_faults"));
            }
            if auth.connected
                && (auth.backpressured || auth.buffered_items >= auth.capacity_items)
                && !bundle.active_faults.iter().any(|f| f.code == "BUFFER_OVERFLOW_BACKPRESSURE")
            {
                return Err(DiagnosticError::new("MISLEADING_HEALTHY_PROJECTION", "backpressured route omitted from active_faults"));
            }
        }
        for out in &self.recent_intent_outcomes {
            if !out.authoritative_accepted
                && !bundle.active_faults.iter().any(|f| f.code == out.reason_code)
            {
                return Err(DiagnosticError::new("MISLEADING_HEALTHY_PROJECTION", "denied action omitted from active_faults"));
            }
        }
        Ok(())
    }
}

/// Exercises IF-08 `ProjectionReceiver` monotonicity, zero client commit, and rejected intent rollback.
pub fn verify_if08_receiver_guards(
    rev1: &DiagnosticProjectionBundle,
    rev2_denied: &DiagnosticProjectionBundle,
) -> Result<(bool, bool, bool, bool), DiagnosticError> {
    let mut rx = ProjectionReceiver::new();

    // 1. Client submits predicted intent -> MUST NEVER self-commit without server authority!
    rx.submit_predicted_intent(PresentationCommandIntent {
        request_id: "req-denied-01".to_string(),
        actor_id: "player_visitor".to_string(),
        target_revision: rev1.server_confirmed_revision,
        operation: "CONFIGURE_ASSEMBLER".to_string(),
        payload_json: "{\"machine\":\"assembler.01\"}".to_string(),
    })
    .map_err(|e| DiagnosticError::new(&e.code, e.detail))?;
    let optimistic_local_commit_rejected = rx
        .attempt_local_commit_without_authority("req-denied-01")
        .err()
        .map(|e| e.code == "CLIENT_PREDICTION_CANNOT_COMMIT")
        .unwrap_or(false);

    // 2. Apply rev1 cleanly, then replay rev1 -> STALE_REVISION_DISCARDED!
    rx.apply_authoritative_snapshot(rev1.if08_snapshot.clone())
        .map_err(|e| DiagnosticError::new(&e.code, e.detail))?;
    let stale_revision_rejected = rx
        .apply_authoritative_snapshot(rev1.if08_snapshot.clone())
        .err()
        .map(|e| e.code == "STALE_REVISION_DISCARDED")
        .unwrap_or(false);

    // 3. Tamper IF-08 snapshot -> PROJECTION_DIGEST_MISMATCH!
    let mut tampered = rev2_denied.if08_snapshot.clone();
    tampered.sim_tick += 1;
    let digest_tamper_rejected = rx
        .apply_authoritative_snapshot(tampered)
        .err()
        .map(|e| e.code == "PROJECTION_DIGEST_MISMATCH")
        .unwrap_or(false);

    // 4. Apply rev2 containing authoritative rejection -> rolls back req-denied-01!
    rx.apply_authoritative_snapshot(rev2_denied.if08_snapshot.clone())
        .map_err(|e| DiagnosticError::new(&e.code, e.detail))?;
    let denied_intent_rolled_back = matches!(
        rx.intent_record("req-denied-01").map(|r| &r.lifecycle),
        Some(PredictionLifecycle::RejectedRolledBack { .. })
    );

    Ok((
        optimistic_local_commit_rejected,
        stale_revision_rejected,
        digest_tamper_rejected,
        denied_intent_rolled_back,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m6_013_all_seven_machine_states_and_rc_r_102_faults_and_negative_controls() {
        let perms = AuthoritativeFactoryState::default_permissions();
        let mut st = AuthoritativeFactoryState::seeded_m6_baseline();

        // 1. Unauthorized private inspection fails closed with ZERO data leak
        assert_eq!(
            st.build_diagnostic_projection(&perms, "player_unauth").unwrap_err().code,
            "UNAUTHORIZED_INSPECTION"
        );

        // 2. Exercise all 7 docs/02 §8.2 machine states and verify distinct non-color shape + badge + truth check
        let all_states = [
            AuthoritativeMachineStatus::Idle,
            AuthoritativeMachineStatus::Running,
            AuthoritativeMachineStatus::NoInput,
            AuthoritativeMachineStatus::OutputBlocked,
            AuthoritativeMachineStatus::NoPower,
            AuthoritativeMachineStatus::Disabled,
            AuthoritativeMachineStatus::Faulted,
        ];
        let mut seen_shapes = std::collections::BTreeSet::new();
        let mut seen_badges = std::collections::BTreeSet::new();
        for s in all_states {
            st.revision += 1;
            st.sim_tick += 30;
            let m = st.machines.get_mut("assembler.01").unwrap();
            m.status = s;
            m.remaining_eta_ms = if s == AuthoritativeMachineStatus::Running { Some(3_000) } else { None };
            let b = st.build_diagnostic_projection(&perms, "player_owner").unwrap();
            st.validate_projection_truthfulness(&b).unwrap();
            assert!(seen_shapes.insert(b.machine_cards[0].non_color_shape.clone()));
            assert!(seen_badges.insert(b.machine_cards[0].non_color_badge.clone()));
            if s != AuthoritativeMachineStatus::Running {
                assert!(b.machine_cards[0].eta_ms.is_none());
            }
        }

        // 3. Negative controls: misleading healthy projection, invented ETA, capacity mismatch!
        st.revision += 1;
        st.machines.get_mut("assembler.01").unwrap().status = AuthoritativeMachineStatus::NoPower;
        let b_nopwr = st.build_diagnostic_projection(&perms, "player_owner").unwrap();

        let mut misleading = b_nopwr.clone();
        misleading.machine_cards[0].status = AuthoritativeMachineStatus::Running;
        misleading.bundle_sha256 = misleading.compute_sha256();
        assert_eq!(st.validate_projection_truthfulness(&misleading).unwrap_err().code, "MISLEADING_HEALTHY_PROJECTION");

        let mut bad_eta = b_nopwr.clone();
        bad_eta.machine_cards[0].eta_ms = Some(1_234);
        bad_eta.bundle_sha256 = bad_eta.compute_sha256();
        assert_eq!(st.validate_projection_truthfulness(&bad_eta).unwrap_err().code, "INVENTED_ETA_WHEN_HALTED");

        let mut bad_cap = b_nopwr.clone();
        bad_cap.storage_cards[0].visible_used_items = 999;
        bad_cap.bundle_sha256 = bad_cap.compute_sha256();
        assert_eq!(st.validate_projection_truthfulness(&bad_cap).unwrap_err().code, "CAPACITY_LEDGER_MISMATCH");

        // 4. IF-08 receiver guards (no local commit, stale revision discarded, digest tamper rejected, rollback)
        let mut st2 = st.clone();
        st2.revision += 1;
        st2.sim_tick += 30;
        st2.recent_intent_outcomes.push(IntentOutcomeView {
            request_id: "req-denied-01".to_string(),
            actor_id: "player_visitor".to_string(),
            operation: "CONFIGURE_ASSEMBLER".to_string(),
            authoritative_accepted: false,
            reason_code: "PERMISSION_DENIED".to_string(),
            committed_revision: st2.revision,
        });
        let b2 = st2.build_diagnostic_projection(&perms, "player_owner").unwrap();
        let (no_opt, no_stale, no_tamper, rolled_back) = verify_if08_receiver_guards(&b_nopwr, &b2).unwrap();
        assert!(no_opt && no_stale && no_tamper && rolled_back);

        // 5. Hardening negative controls: viewer mismatch, active_faults parity mismatch, duplicate card
        let mut bad_viewer = b2.clone();
        bad_viewer.viewer_player_id = "player_spoof".to_string();
        bad_viewer.bundle_sha256 = bad_viewer.compute_sha256();
        assert_eq!(st2.validate_projection_truthfulness(&bad_viewer).unwrap_err().code, "VIEWER_MISMATCH");

        let mut bad_fault_parity = b2.clone();
        bad_fault_parity.active_faults.clear();
        bad_fault_parity.bundle_sha256 = bad_fault_parity.compute_sha256();
        assert_eq!(st2.validate_projection_truthfulness(&bad_fault_parity).unwrap_err().code, "ACTIVE_FAULTS_PARITY_MISMATCH");

        let mut st_two = st2.clone();
        let mut m2 = st_two.machines["assembler.01"].clone();
        m2.machine_id = "assembler.02".to_string();
        st_two.machines.insert("assembler.02".to_string(), m2);
        let mut bad_dup = st_two.build_diagnostic_projection(&perms, "player_owner").unwrap();
        bad_dup.machine_cards[1] = bad_dup.machine_cards[0].clone();
        bad_dup.bundle_sha256 = bad_dup.compute_sha256();
        assert_eq!(st_two.validate_projection_truthfulness(&bad_dup).unwrap_err().code, "DUPLICATE_DIAGNOSTIC_CARD");
    }
}
