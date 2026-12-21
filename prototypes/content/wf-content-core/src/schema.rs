use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Item,
    #[serde(rename = "L")]
    Liter,
    #[serde(rename = "kW")]
    Kilowatt,
    #[serde(rename = "s")]
    Second,
}

impl Unit {
    pub fn as_str(&self) -> &'static str {
        match self {
            Unit::Item => "item",
            Unit::Liter => "L",
            Unit::Kilowatt => "kW",
            Unit::Second => "s",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ScopeTag {
    M6,
    M7,
    Later,
}

impl ScopeTag {
    /// Returns rank ordering so an earlier scope cannot depend on a later scope.
    pub fn rank(&self) -> u8 {
        match self {
            ScopeTag::M6 => 6,
            ScopeTag::M7 => 7,
            ScopeTag::Later => 10,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitDef {
    pub unit: Unit,
    pub label: String,
    pub domain: String,
    pub integral: bool,
    pub convertible_to: Vec<Unit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub version: String,
    pub display_name: String,
    pub localization_key: String,
    pub kind: String,
    pub unit: Unit,
    pub stack_limit: u64,
    pub volume_ml: u64,
    pub mass_g: u64,
    pub scope: ScopeTag,
    pub asset_id: String,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StationDef {
    pub id: String,
    pub version: String,
    pub localization_key: String,
    pub mode: String,
    pub max_demand_kw: u64,
    pub max_generation_kw: u64,
    pub input_slots: u64,
    pub output_slots: u64,
    pub scope: ScopeTag,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypedQty {
    pub item_id: String,
    pub qty: i64,
    pub unit: Unit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceMetadata {
    pub target_rate_per_min_hint: u64,
    pub status: String,
    pub source_doc: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeDef {
    pub id: String,
    pub version: String,
    pub station_id: String,
    pub inputs: Vec<TypedQty>,
    pub outputs: Vec<TypedQty>,
    pub byproducts: Vec<TypedQty>,
    pub duration_sec: i64,
    pub energy_kw: i64,
    pub unlock_tech_id: String,
    pub category: String,
    pub scope: ScopeTag,
    pub compatibility_range: String,
    pub balance_metadata: BalanceMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AliasRule {
    pub alias_id: String,
    pub canonical_id: String,
    pub since_version: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogManifest {
    pub schema_version: String,
    pub content_epoch: u64,
    pub catalog_id: String,
    pub active_scope_ceiling: ScopeTag,
    pub declared_tech_ids: Vec<String>,
    pub units: Vec<UnitDef>,
    pub aliases: Vec<AliasRule>,
    pub items: Vec<ItemDef>,
    pub stations: Vec<StationDef>,
    pub recipes: Vec<RecipeDef>,
    #[serde(default)]
    pub expected_manifest_sha256: Option<String>,
    #[serde(default)]
    pub extra_metadata: BTreeMap<String, String>,
}
