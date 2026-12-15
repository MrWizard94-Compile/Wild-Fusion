use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoleTier {
    Owner,
    GroupMember,
    Visitor,
    Unauthorized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    #[serde(rename = "structure.view")]
    StructureView,
    #[serde(rename = "structure.build")]
    StructureBuild,
    #[serde(rename = "structure.modify")]
    StructureModify,
    #[serde(rename = "inventory.view")]
    InventoryView,
    #[serde(rename = "inventory.withdraw")]
    InventoryWithdraw,
    #[serde(rename = "inventory.deposit")]
    InventoryDeposit,
    #[serde(rename = "machine.configure")]
    MachineConfigure,
    #[serde(rename = "machine.operate")]
    MachineOperate,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PermissionRegistry {
    pub roles: HashMap<String, RoleTier>,
    pub revoked_actors: HashSet<String>,
    pub explicit_denials: HashMap<(String, Capability), bool>,
}

impl PermissionRegistry {
    pub fn set_role(&mut self, player_id: impl Into<String>, role: RoleTier) {
        let pid = player_id.into();
        self.revoked_actors.remove(&pid);
        self.roles.insert(pid, role);
    }

    /// Immediately revokes actor capabilities for subsequent requests (no stale client cache).
    pub fn revoke_actor(&mut self, player_id: &str) {
        self.revoked_actors.insert(player_id.to_string());
    }

    pub fn deny_capability(&mut self, player_id: impl Into<String>, cap: Capability) {
        self.explicit_denials.insert((player_id.into(), cap), true);
    }

    pub fn role_of(&self, player_id: &str) -> RoleTier {
        if self.revoked_actors.contains(player_id) {
            return RoleTier::Unauthorized;
        }
        self.roles.get(player_id).copied().unwrap_or(RoleTier::Unauthorized)
    }

    pub fn check(&self, player_id: &str, cap: Capability) -> bool {
        if self.revoked_actors.contains(player_id) {
            return false;
        }
        if self.explicit_denials.get(&(player_id.to_string(), cap)) == Some(&true) {
            return false;
        }
        match self.role_of(player_id) {
            RoleTier::Owner => true,
            RoleTier::GroupMember => matches!(
                cap,
                Capability::StructureView
                    | Capability::StructureBuild
                    | Capability::InventoryView
                    | Capability::InventoryWithdraw
                    | Capability::InventoryDeposit
                    | Capability::MachineOperate
            ),
            RoleTier::Visitor => matches!(cap, Capability::StructureView | Capability::InventoryView),
            RoleTier::Unauthorized => false,
        }
    }
}
