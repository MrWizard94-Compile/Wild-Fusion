use crate::schema::{CatalogManifest, ItemDef, RecipeDef, ScopeTag, StationDef, TypedQty, Unit};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AliasMode {
    Strict,
    Compat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogError {
    pub code: String,
    pub field: String,
    pub message: String,
}

impl CatalogError {
    pub fn new(code: &str, field: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            field: field.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub schema_version: String,
    pub catalog_id: String,
    pub canonical_sha256: String,
    pub item_count: usize,
    pub raw_item_count: usize,
    pub manufactured_item_count: usize,
    pub station_count: usize,
    pub recipe_count: usize,
    pub alias_count: usize,
    pub aliases_rewritten: usize,
    pub errors: Vec<CatalogError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileWoodTimberCount {
    pub path: String,
    pub resource_wood: usize,
    pub resource_timber: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WoodTimberScanReport {
    pub schema_version: String,
    pub scanned_roots: Vec<String>,
    pub files_scanned: usize,
    pub files_with_hits: usize,
    pub total_resource_wood: usize,
    pub total_resource_timber: usize,
    pub per_file: Vec<FileWoodTimberCount>,
}

pub fn canonical_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let out = hasher.finalize();
    let mut s = String::with_capacity(out.len() * 2);
    for b in out {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.contains('.')
        && !id.contains(' ')
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'_')
}

fn is_valid_loc_key(key: &str, id: &str) -> bool {
    // Reject missing, empty, or fragment-concatenated keys (e.g. `{name}` / `+` / `${...}`).
    if key.is_empty() || key.contains('{') || key.contains('}') || key.contains('+') || key.contains('$') {
        return false;
    }
    key == format!("{}.name", id) || (key.ends_with(".name") && is_valid_id(key))
}

pub fn load_catalog_file(path: &Path) -> Result<CatalogManifest, Vec<CatalogError>> {
    let raw = fs::read_to_string(path).map_err(|e| {
        vec![CatalogError::new(
            "IO_ERROR",
            "file",
            format!("failed reading {}: {}", path.display(), e),
        )]
    })?;
    serde_json::from_str::<CatalogManifest>(&raw).map_err(|e| {
        vec![CatalogError::new(
            "SCHEMA_PARSE_ERROR",
            "json",
            format!("failed parsing manifest JSON: {}", e),
        )]
    })
}

pub fn validate_catalog(manifest: &CatalogManifest, alias_mode: AliasMode) -> ValidationReport {
    let mut errors = Vec::new();
    let mut aliases_rewritten = 0usize;

    if manifest.schema_version != "1.0" && manifest.schema_version != "0.9" {
        errors.push(CatalogError::new(
            "UNSUPPORTED_SCHEMA_VERSION",
            "schema_version",
            format!("unsupported schema_version '{}'", manifest.schema_version),
        ));
    }
    if manifest.schema_version == "0.9" && alias_mode == AliasMode::Strict {
        errors.push(CatalogError::new(
            "LEGACY_SCHEMA_VERSION_STRICT",
            "schema_version",
            "schema_version 0.9 requires migration or --alias-mode=compat",
        ));
    }

    // Check units uniqueness
    let mut known_units: BTreeSet<Unit> = BTreeSet::new();
    for u in &manifest.units {
        if !known_units.insert(u.unit) {
            errors.push(CatalogError::new(
                "DUPLICATE_UNIT",
                "units",
                format!("duplicate unit definition '{}'", u.unit.as_str()),
            ));
        }
    }

    // Check duplicate item IDs first
    let mut raw_item_ids: BTreeSet<String> = BTreeSet::new();
    let mut items_by_id: BTreeMap<String, &ItemDef> = BTreeMap::new();
    for item in &manifest.items {
        if !is_valid_id(&item.id) {
            errors.push(CatalogError::new(
                "INVALID_ID",
                &format!("items.{}", item.id),
                "item id must be lowercase namespace.name",
            ));
        }
        if !raw_item_ids.insert(item.id.clone()) {
            errors.push(CatalogError::new(
                "DUPLICATE_ID",
                &format!("items.{}", item.id),
                format!("duplicate item id '{}'", item.id),
            ));
        }
        if item.stack_limit == 0 || item.volume_ml == 0 || item.mass_g == 0 {
            errors.push(CatalogError::new(
                "INVALID_AMOUNT",
                &format!("items.{}", item.id),
                "stack_limit, volume_ml, and mass_g must be positive integers",
            ));
        }
        if !known_units.contains(&item.unit) {
            errors.push(CatalogError::new(
                "UNKNOWN_UNIT",
                &format!("items.{}.unit", item.id),
                format!("unit '{}' not declared in units registry", item.unit.as_str()),
            ));
        }
        if !is_valid_loc_key(&item.localization_key, &item.id) {
            errors.push(CatalogError::new(
                "INVALID_LOCALIZATION_KEY",
                &format!("items.{}.localization_key", item.id),
                format!("invalid localization key '{}'", item.localization_key),
            ));
        }
        if item.display_name.trim().is_empty() {
            errors.push(CatalogError::new(
                "MISSING_DISPLAY_NAME",
                &format!("items.{}.display_name", item.id),
                "display_name cannot be empty",
            ));
        }
        if item.asset_id.trim().is_empty() || !is_valid_id(&item.asset_id) {
            errors.push(CatalogError::new(
                "INVALID_ASSET_ID",
                &format!("items.{}.asset_id", item.id),
                format!("invalid asset_id '{}'", item.asset_id),
            ));
        }
        if item.scope.rank() > manifest.active_scope_ceiling.rank() {
            errors.push(CatalogError::new(
                "LATE_SCOPE_LEAK",
                &format!("items.{}.scope", item.id),
                format!(
                    "item '{}' has scope {:?} exceeding ceiling {:?}",
                    item.id, item.scope, manifest.active_scope_ceiling
                ),
            ));
        }
        items_by_id.insert(item.id.clone(), item);
    }

    // Check aliases: collision with existing item ID, duplicate alias, unknown target, or chained/cyclic alias
    let mut alias_map: BTreeMap<String, String> = BTreeMap::new();
    for rule in &manifest.aliases {
        if !is_valid_id(&rule.alias_id) || !is_valid_id(&rule.canonical_id) {
            errors.push(CatalogError::new(
                "INVALID_ALIAS_ID",
                &format!("aliases.{}", rule.alias_id),
                "alias and canonical IDs must be valid namespaced IDs",
            ));
        }
        if rule.alias_id == rule.canonical_id {
            errors.push(CatalogError::new(
                "ALIAS_COLLISION",
                &format!("aliases.{}", rule.alias_id),
                "alias_id cannot equal canonical_id",
            ));
        }
        if alias_map.contains_key(&rule.alias_id) {
            errors.push(CatalogError::new(
                "ALIAS_COLLISION",
                &format!("aliases.{}", rule.alias_id),
                format!("duplicate alias rule for '{}'", rule.alias_id),
            ));
        }
        // In strict mode, an alias cannot coexist as a defined item ID in the same manifest
        if raw_item_ids.contains(&rule.alias_id) && alias_mode == AliasMode::Strict {
            errors.push(CatalogError::new(
                "ALIAS_COLLISION",
                &format!("aliases.{}", rule.alias_id),
                format!(
                    "alias '{}' collides with an already defined canonical item ID",
                    rule.alias_id
                ),
            ));
        }
        // Check if target is missing (unless compat mode and target will resolve from alias)
        if !raw_item_ids.contains(&rule.canonical_id) && alias_mode == AliasMode::Strict {
            errors.push(CatalogError::new(
                "UNRESOLVED_ALIAS_TARGET",
                &format!("aliases.{}", rule.alias_id),
                format!(
                    "alias '{}' targets unknown canonical id '{}'",
                    rule.alias_id, rule.canonical_id
                ),
            ));
        }
        alias_map.insert(rule.alias_id.clone(), rule.canonical_id.clone());
    }

    // Detect chained or cyclic aliases
    for (alias_id, target) in &alias_map {
        if alias_map.contains_key(target) {
            errors.push(CatalogError::new(
                "ALIAS_COLLISION",
                &format!("aliases.{}", alias_id),
                format!(
                    "chained or cyclic alias '{} -> {} -> ...' is forbidden",
                    alias_id, target
                ),
            ));
        }
    }

    // Resolve duplicate item IDs after alias normalization
    let mut normalized_item_ids: BTreeSet<String> = BTreeSet::new();
    for item in &manifest.items {
        let resolved = if let Some(canon) = alias_map.get(&item.id) {
            if alias_mode == AliasMode::Compat {
                aliases_rewritten += 1;
                canon.clone()
            } else {
                item.id.clone()
            }
        } else {
            item.id.clone()
        };
        if !normalized_item_ids.insert(resolved.clone()) && alias_mode == AliasMode::Compat {
            errors.push(CatalogError::new(
                "ALIAS_COLLISION",
                &format!("items.{}", item.id),
                format!(
                    "item '{}' collides with canonical '{}' after alias resolution",
                    item.id, resolved
                ),
            ));
        }
    }

    // Check stations
    let mut station_map: BTreeMap<String, &StationDef> = BTreeMap::new();
    for st in &manifest.stations {
        if !is_valid_id(&st.id) {
            errors.push(CatalogError::new(
                "INVALID_ID",
                &format!("stations.{}", st.id),
                "station id must be lowercase namespace.name",
            ));
        }
        if station_map.insert(st.id.clone(), st).is_some() {
            errors.push(CatalogError::new(
                "DUPLICATE_ID",
                &format!("stations.{}", st.id),
                format!("duplicate station id '{}'", st.id),
            ));
        }
        if !is_valid_loc_key(&st.localization_key, &st.id) {
            errors.push(CatalogError::new(
                "INVALID_LOCALIZATION_KEY",
                &format!("stations.{}.localization_key", st.id),
                format!("invalid station localization key '{}'", st.localization_key),
            ));
        }
        if st.scope.rank() > manifest.active_scope_ceiling.rank() {
            errors.push(CatalogError::new(
                "LATE_SCOPE_LEAK",
                &format!("stations.{}.scope", st.id),
                format!("station '{}' exceeds scope ceiling", st.id),
            ));
        }
    }

    let tech_set: BTreeSet<&str> = manifest
        .declared_tech_ids
        .iter()
        .map(|s| s.as_str())
        .collect();

    // Check recipes
    let mut recipe_ids: BTreeSet<String> = BTreeSet::new();
    let mut normalized_recipes: Vec<&RecipeDef> = Vec::new();
    for rec in &manifest.recipes {
        if !is_valid_id(&rec.id) {
            errors.push(CatalogError::new(
                "INVALID_ID",
                &format!("recipes.{}", rec.id),
                "recipe id must be lowercase namespace.name",
            ));
        }
        if !recipe_ids.insert(rec.id.clone()) {
            errors.push(CatalogError::new(
                "DUPLICATE_ID",
                &format!("recipes.{}", rec.id),
                format!("duplicate recipe id '{}'", rec.id),
            ));
        }
        if rec.version.trim().is_empty()
            || rec.category.trim().is_empty()
            || rec.compatibility_range.trim().is_empty()
            || rec.balance_metadata.source_doc.trim().is_empty()
        {
            errors.push(CatalogError::new(
                "MISSING_REQUIRED_FIELD",
                &format!("recipes.{}", rec.id),
                "recipe missing version, category, compatibility_range, or balance_metadata.source_doc",
            ));
        }
        if rec.duration_sec <= 0 {
            errors.push(CatalogError::new(
                "INVALID_AMOUNT",
                &format!("recipes.{}.duration_sec", rec.id),
                format!("duration_sec must be > 0, got {}", rec.duration_sec),
            ));
        }
        if rec.energy_kw < 0 {
            errors.push(CatalogError::new(
                "INVALID_AMOUNT",
                &format!("recipes.{}.energy_kw", rec.id),
                format!("energy_kw must be >= 0, got {}", rec.energy_kw),
            ));
        }
        match station_map.get(&rec.station_id) {
            None => errors.push(CatalogError::new(
                "UNRESOLVED_REF",
                &format!("recipes.{}.station_id", rec.id),
                format!("station '{}' not found", rec.station_id),
            )),
            Some(st) => {
                if (rec.energy_kw as u64) > st.max_demand_kw {
                    errors.push(CatalogError::new(
                        "ENERGY_EXCEEDS_STATION_RATING",
                        &format!("recipes.{}.energy_kw", rec.id),
                        format!(
                            "recipe energy {}kW exceeds station '{}' max_demand_kw {}kW",
                            rec.energy_kw, st.id, st.max_demand_kw
                        ),
                    ));
                }
                if st.scope.rank() > rec.scope.rank() {
                    errors.push(CatalogError::new(
                        "LATE_SCOPE_LEAK",
                        &format!("recipes.{}.station_id", rec.id),
                        format!(
                            "recipe '{}' ({:?}) depends on later-scope station '{}' ({:?})",
                            rec.id, rec.scope, st.id, st.scope
                        ),
                    ));
                }
            }
        }
        if !tech_set.contains(rec.unlock_tech_id.as_str()) {
            errors.push(CatalogError::new(
                "UNRESOLVED_REF",
                &format!("recipes.{}.unlock_tech_id", rec.id),
                format!("unlock_tech_id '{}' not declared", rec.unlock_tech_id),
            ));
        }
        if rec.scope.rank() > manifest.active_scope_ceiling.rank() {
            errors.push(CatalogError::new(
                "LATE_SCOPE_LEAK",
                &format!("recipes.{}.scope", rec.id),
                format!(
                    "recipe '{}' scope {:?} exceeds ceiling {:?}",
                    rec.id, rec.scope, manifest.active_scope_ceiling
                ),
            ));
        }
        // R-156: No net production without explicit inputs
        if rec.inputs.is_empty() {
            errors.push(CatalogError::new(
                "FREE_POSITIVE_CYCLE",
                &format!("recipes.{}.inputs", rec.id),
                "recipe declares zero inputs (free item creation forbidden)",
            ));
        }
        if rec.outputs.is_empty() {
            errors.push(CatalogError::new(
                "INVALID_AMOUNT",
                &format!("recipes.{}.outputs", rec.id),
                "recipe must declare at least one output",
            ));
        }

        let check_qty_list = |list: &[TypedQty], role: &str, errs: &mut Vec<CatalogError>, rewritten: &mut usize| {
            for tq in list {
                if tq.qty <= 0 || tq.qty > 1_000_000 {
                    errs.push(CatalogError::new(
                        "INVALID_AMOUNT",
                        &format!("recipes.{}.{}", rec.id, role),
                        format!("invalid quantity {} for '{}'", tq.qty, tq.item_id),
                    ));
                }
                let lookup_id = if items_by_id.contains_key(&tq.item_id) {
                    tq.item_id.as_str()
                } else if alias_mode == AliasMode::Compat {
                    if let Some(canon) = alias_map.get(&tq.item_id) {
                        *rewritten += 1;
                        canon.as_str()
                    } else {
                        tq.item_id.as_str()
                    }
                } else {
                    tq.item_id.as_str()
                };
                match items_by_id.get(lookup_id) {
                    None => {
                        // Also check if an item in items_by_id aliases to lookup_id
                        let mut matched_item: Option<&ItemDef> = None;
                        if alias_mode == AliasMode::Compat {
                            for (raw_id, item_def) in &items_by_id {
                                if alias_map.get(raw_id).map(|s| s.as_str()) == Some(lookup_id) {
                                    matched_item = Some(item_def);
                                    break;
                                }
                            }
                        }
                        if let Some(item_def) = matched_item {
                            if item_def.unit != tq.unit {
                                errs.push(CatalogError::new(
                                    "INVALID_UNIT",
                                    &format!("recipes.{}.{}.{}", rec.id, role, tq.item_id),
                                    format!(
                                        "unit mismatch: recipe uses '{}', item '{}' requires '{}'",
                                        tq.unit.as_str(),
                                        item_def.id,
                                        item_def.unit.as_str()
                                    ),
                                ));
                            }
                            if item_def.scope.rank() > rec.scope.rank() {
                                errs.push(CatalogError::new(
                                    "LATE_SCOPE_LEAK",
                                    &format!("recipes.{}.{}.{}", rec.id, role, tq.item_id),
                                    format!(
                                        "recipe '{}' ({:?}) references later-scope item '{}' ({:?})",
                                        rec.id, rec.scope, item_def.id, item_def.scope
                                    ),
                                ));
                            }
                        } else {
                            errs.push(CatalogError::new(
                                "UNRESOLVED_REF",
                                &format!("recipes.{}.{}.{}", rec.id, role, tq.item_id),
                                format!("item '{}' not found in catalog", tq.item_id),
                            ));
                        }
                    }
                    Some(item_def) => {
                        if item_def.unit != tq.unit {
                            errs.push(CatalogError::new(
                                "INVALID_UNIT",
                                &format!("recipes.{}.{}.{}", rec.id, role, tq.item_id),
                                format!(
                                    "unit mismatch: recipe uses '{}', item '{}' requires '{}'",
                                    tq.unit.as_str(),
                                    item_def.id,
                                    item_def.unit.as_str()
                                ),
                            ));
                        }
                        if item_def.scope.rank() > rec.scope.rank() {
                            errs.push(CatalogError::new(
                                "LATE_SCOPE_LEAK",
                                &format!("recipes.{}.{}.{}", rec.id, role, tq.item_id),
                                format!(
                                    "recipe '{}' ({:?}) references later-scope item '{}' ({:?})",
                                    rec.id, rec.scope, item_def.id, item_def.scope
                                ),
                            ));
                        }
                    }
                }
            }
        };

        check_qty_list(&rec.inputs, "inputs", &mut errors, &mut aliases_rewritten);
        check_qty_list(&rec.outputs, "outputs", &mut errors, &mut aliases_rewritten);
        check_qty_list(&rec.byproducts, "byproducts", &mut errors, &mut aliases_rewritten);

        // Self-cycle positive check: e.g. 1 X -> 2 X
        let mut in_map: BTreeMap<String, i64> = BTreeMap::new();
        let mut out_map: BTreeMap<String, i64> = BTreeMap::new();
        for tq in &rec.inputs {
            let k = if alias_mode == AliasMode::Compat {
                alias_map.get(&tq.item_id).cloned().unwrap_or_else(|| tq.item_id.clone())
            } else {
                tq.item_id.clone()
            };
            *in_map.entry(k).or_insert(0) += tq.qty;
        }
        for tq in rec.outputs.iter().chain(rec.byproducts.iter()) {
            let k = if alias_mode == AliasMode::Compat {
                alias_map.get(&tq.item_id).cloned().unwrap_or_else(|| tq.item_id.clone())
            } else {
                tq.item_id.clone()
            };
            *out_map.entry(k).or_insert(0) += tq.qty;
        }
        let all_keys: BTreeSet<&String> = in_map.keys().chain(out_map.keys()).collect();
        let mut strictly_gained = false;
        let mut any_consumed = false;
        for k in all_keys {
            let i = *in_map.get(k).unwrap_or(&0);
            let o = *out_map.get(k).unwrap_or(&0);
            if i > o {
                any_consumed = true;
            }
            if o > i {
                strictly_gained = true;
            }
        }
        if strictly_gained && !any_consumed {
            errors.push(CatalogError::new(
                "FREE_POSITIVE_CYCLE",
                &format!("recipes.{}", rec.id),
                "recipe yields net positive output without consuming any input item",
            ));
        }

        normalized_recipes.push(rec);
    }

    // Two-recipe 1-to-1 positive cycle check: A -> B with ratio r1 and B -> A with ratio r2 where r1*r2 >= 1
    // (using exact i128 cross-multiplication to avoid floating point; aliases resolved in Compat mode).
    let resolve_cycle_id = |id: &str| -> String {
        if alias_mode == AliasMode::Compat {
            alias_map.get(id).cloned().unwrap_or_else(|| id.to_string())
        } else {
            id.to_string()
        }
    };
    for (idx_a, ra) in normalized_recipes.iter().enumerate() {
        if ra.inputs.len() == 1 && ra.outputs.len() == 1 && ra.byproducts.is_empty() {
            let ia = &ra.inputs[0];
            let oa = &ra.outputs[0];
            let ia_id = resolve_cycle_id(&ia.item_id);
            let oa_id = resolve_cycle_id(&oa.item_id);
            for rb in normalized_recipes.iter().skip(idx_a + 1) {
                if rb.inputs.len() == 1 && rb.outputs.len() == 1 && rb.byproducts.is_empty() {
                    let ib = &rb.inputs[0];
                    let ob = &rb.outputs[0];
                    let ib_id = resolve_cycle_id(&ib.item_id);
                    let ob_id = resolve_cycle_id(&ob.item_id);
                    if oa_id == ib_id && ob_id == ia_id && ia.qty > 0 && ib.qty > 0 {
                        let lhs = (oa.qty as i128) * (ob.qty as i128);
                        let rhs = (ia.qty as i128) * (ib.qty as i128);
                        if lhs >= rhs {
                            errors.push(CatalogError::new(
                                "FREE_POSITIVE_CYCLE",
                                &format!("recipes.{}<->{}", ra.id, rb.id),
                                format!(
                                    "closed recipe cycle yields net non-negative gain ({} >= {})",
                                    lhs, rhs
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }

    // Check canonical digest (client/server manifest compatibility)
    let canonical_sha256 = if errors.is_empty() || alias_mode == AliasMode::Compat {
        let canon = normalize_catalog(manifest);
        let bytes = serde_json::to_vec(&canon).unwrap_or_default();
        canonical_sha256_hex(&bytes)
    } else {
        let bytes = serde_json::to_vec(manifest).unwrap_or_default();
        canonical_sha256_hex(&bytes)
    };

    if let Some(expected) = &manifest.expected_manifest_sha256 {
        if expected != &canonical_sha256 {
            errors.push(CatalogError::new(
                "MANIFEST_DIGEST_MISMATCH",
                "expected_manifest_sha256",
                format!(
                    "expected digest '{}' does not match computed '{}'",
                    expected, canonical_sha256
                ),
            ));
        }
    }

    let raw_item_count = manifest.items.iter().filter(|i| i.category == "raw").count();
    let manufactured_item_count = manifest
        .items
        .iter()
        .filter(|i| i.category == "manufactured")
        .count();

    ValidationReport {
        valid: errors.is_empty(),
        schema_version: manifest.schema_version.clone(),
        catalog_id: manifest.catalog_id.clone(),
        canonical_sha256,
        item_count: manifest.items.len(),
        raw_item_count,
        manufactured_item_count,
        station_count: manifest.stations.len(),
        recipe_count: manifest.recipes.len(),
        alias_count: manifest.aliases.len(),
        aliases_rewritten,
        errors,
    }
}

/// Normalizes a valid catalog (v0.9 compat or v1.0) into a deterministic canonical v1.0 form:
/// resolves declared aliases, updates localization keys only for canonical IDs, and sorts all
/// collections deterministically so equivalent legacy and canonical manifests produce identical SHA-256.
pub fn normalize_catalog(manifest: &CatalogManifest) -> CatalogManifest {
    let alias_map: BTreeMap<String, String> = manifest
        .aliases
        .iter()
        .map(|a| (a.alias_id.clone(), a.canonical_id.clone()))
        .collect();
    let resolve = |id: &str| -> String {
        alias_map.get(id).cloned().unwrap_or_else(|| id.to_string())
    };

    let mut units = manifest.units.clone();
    units.sort_by_key(|u| u.unit);
    for u in &mut units {
        u.convertible_to.sort();
    }

    let mut aliases = manifest.aliases.clone();
    aliases.sort_by(|a, b| a.alias_id.cmp(&b.alias_id));

    let mut items: Vec<ItemDef> = manifest
        .items
        .iter()
        .map(|i| {
            let mut ni = i.clone();
            let canon_id = resolve(&i.id);
            if canon_id != i.id {
                ni.id = canon_id.clone();
                ni.localization_key = format!("{}.name", canon_id);
                ni.asset_id = format!("asset.icon.{}", canon_id);
            }
            ni
        })
        .collect();
    items.sort_by(|a, b| a.id.cmp(&b.id));

    let mut stations = manifest.stations.clone();
    stations.sort_by(|a, b| a.id.cmp(&b.id));

    let mut recipes: Vec<RecipeDef> = manifest
        .recipes
        .iter()
        .map(|r| {
            let mut nr = r.clone();
            for list in [&mut nr.inputs, &mut nr.outputs, &mut nr.byproducts] {
                for tq in list.iter_mut() {
                    tq.item_id = resolve(&tq.item_id);
                }
                list.sort_by(|a, b| a.item_id.cmp(&b.item_id));
            }
            nr
        })
        .collect();
    recipes.sort_by(|a, b| a.id.cmp(&b.id));

    let mut declared_tech_ids = manifest.declared_tech_ids.clone();
    declared_tech_ids.sort();
    declared_tech_ids.dedup();

    CatalogManifest {
        schema_version: "1.0".to_string(),
        content_epoch: manifest.content_epoch,
        catalog_id: manifest.catalog_id.clone(),
        active_scope_ceiling: manifest.active_scope_ceiling,
        declared_tech_ids,
        units,
        aliases,
        items,
        stations,
        recipes,
        expected_manifest_sha256: None,
        extra_metadata: manifest.extra_metadata.clone(),
    }
}

pub fn build_canonical_manifest(manifest: &CatalogManifest) -> (CatalogManifest, String) {
    let norm = normalize_catalog(manifest);
    let bytes = serde_json::to_vec(&norm).unwrap_or_default();
    let sha = canonical_sha256_hex(&bytes);
    (norm, sha)
}

pub fn load_and_validate(path: &Path, alias_mode: AliasMode) -> Result<ValidationReport, ValidationReport> {
    match load_catalog_file(path) {
        Ok(m) => {
            let r = validate_catalog(&m, alias_mode);
            if r.valid {
                Ok(r)
            } else {
                Err(r)
            }
        }
        Err(errs) => Err(ValidationReport {
            valid: false,
            schema_version: "unknown".to_string(),
            catalog_id: "unknown".to_string(),
            canonical_sha256: String::new(),
            item_count: 0,
            raw_item_count: 0,
            manufactured_item_count: 0,
            station_count: 0,
            recipe_count: 0,
            alias_count: 0,
            aliases_rewritten: 0,
            errors: errs,
        }),
    }
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

fn walk_scan(root: &Path, base: &Path, out: &mut Vec<FileWoodTimberCount>, scanned: &mut usize) {
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            walk_scan(&p, base, out, scanned);
        } else if p.is_file() {
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            if !matches!(ext, "md" | "json" | "mjs" | "py" | "txt") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&p) {
                *scanned += 1;
                let w = count_occurrences(&text, "resource.wood");
                let t = count_occurrences(&text, "resource.timber");
                if w > 0 || t > 0 {
                    let rel = p
                        .strip_prefix(base)
                        .unwrap_or(&p)
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(FileWoodTimberCount {
                        path: rel,
                        resource_wood: w,
                        resource_timber: t,
                    });
                }
            }
        }
    }
}

pub fn scan_wood_timber_refs(repo_root: &Path) -> WoodTimberScanReport {
    let roots = ["docs", "planning"];
    let mut per_file = Vec::new();
    let mut files_scanned = 0usize;
    for r in roots {
        let p = repo_root.join(r);
        if p.exists() {
            walk_scan(&p, repo_root, &mut per_file, &mut files_scanned);
        }
    }
    per_file.sort_by(|a, b| a.path.cmp(&b.path));
    let total_resource_wood: usize = per_file.iter().map(|f| f.resource_wood).sum();
    let total_resource_timber: usize = per_file.iter().map(|f| f.resource_timber).sum();
    WoodTimberScanReport {
        schema_version: "1.0".to_string(),
        scanned_roots: roots.iter().map(|s| s.to_string()).collect(),
        files_scanned,
        files_with_hits: per_file.len(),
        total_resource_wood,
        total_resource_timber,
        per_file,
    }
}

#[allow(dead_code)]
fn _unused_scope(_s: ScopeTag) {}
