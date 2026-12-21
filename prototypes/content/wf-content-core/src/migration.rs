use crate::catalog::{
    build_canonical_manifest, canonical_sha256_hex, load_catalog_file, validate_catalog, AliasMode,
    CatalogError,
};
use crate::schema::CatalogManifest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

const COMPILED_MAGIC: &[u8; 8] = b"WFCAT01\0";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTestCase {
    pub id: String,
    pub source_version: String,
    pub target_version: String,
    pub accepted: bool,
    pub source_preserved_unchanged: bool,
    pub canonical_sha256_before: String,
    pub canonical_sha256_after: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTestReport {
    pub schema_version: String,
    pub all_passed: bool,
    pub cases: Vec<MigrationTestCase>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatModeResult {
    pub family_id: String,
    pub valid_catalog_accepted: bool,
    pub canonical_sha256: String,
    pub digest_repeatable: bool,
    pub negative_fixtures_total: usize,
    pub negative_fixtures_rejected: usize,
    pub rejection_rate_pct: u64,
    pub roundtrip_lossless: bool,
    pub serialized_bytes: usize,
    pub median_validate_us: u64,
    pub human_diffable_in_git: bool,
    pub structured_field_diagnostics: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatBenchReport {
    pub schema_version: String,
    pub workload_catalog: String,
    pub iterations_per_mode: usize,
    pub modes: Vec<FormatModeResult>,
    pub all_canonical_digests_match: bool,
}

/// Migrates a v0.9 legacy catalog (with aliases like `resource.timber` -> `resource.wood`)
/// into a canonical v1.0 catalog while strictly leaving `source` untouched.
/// Rejects unknown versions, destructive item/recipe drops, scope ceiling expansion past M6,
/// or validation collisions.
pub fn migrate_v0_9_to_v1_0(
    source: &CatalogManifest,
    expected_min_items: usize,
    expected_min_recipes: usize,
) -> Result<(CatalogManifest, Vec<String>), MigrationError> {
    if source.schema_version != "0.9" {
        return Err(MigrationError {
            code: "INVALID_SOURCE_VERSION".to_string(),
            message: format!("expected source schema_version 0.9, got '{}'", source.schema_version),
        });
    }
    if source.active_scope_ceiling != crate::schema::ScopeTag::M6 {
        return Err(MigrationError {
            code: "INCOMPATIBLE_SCOPE_CEILING".to_string(),
            message: format!(
                "source active_scope_ceiling {:?} incompatible with target M6 ceiling",
                source.active_scope_ceiling
            ),
        });
    }
    let pre_check = validate_catalog(source, AliasMode::Compat);
    if !pre_check.valid {
        return Err(MigrationError {
            code: "SOURCE_VALIDATION_FAILED".to_string(),
            message: format!(
                "source manifest failed compat validation ({} errors): {}",
                pre_check.errors.len(),
                pre_check.errors[0].code
            ),
        });
    }
    if source.items.len() < expected_min_items {
        return Err(MigrationError {
            code: "DESTRUCTIVE_ITEM_DROP".to_string(),
            message: format!(
                "migration would drop items: {} < required {}",
                source.items.len(),
                expected_min_items
            ),
        });
    }
    if source.recipes.len() < expected_min_recipes {
        return Err(MigrationError {
            code: "DESTRUCTIVE_RECIPE_DROP".to_string(),
            message: format!(
                "migration would drop recipes: {} < required {}",
                source.recipes.len(),
                expected_min_recipes
            ),
        });
    }

    let (migrated, _sha) = build_canonical_manifest(source);
    let post_check = validate_catalog(&migrated, AliasMode::Strict);
    if !post_check.valid {
        return Err(MigrationError {
            code: "MIGRATED_VALIDATION_FAILED".to_string(),
            message: format!("migrated manifest failed strict v1.0 check: {:?}", post_check.errors),
        });
    }

    let mut notes = Vec::new();
    let alias_map: BTreeMap<&str, &str> = source
        .aliases
        .iter()
        .map(|a| (a.alias_id.as_str(), a.canonical_id.as_str()))
        .collect();
    for item in &source.items {
        if let Some(canon) = alias_map.get(item.id.as_str()) {
            notes.push(format!("aliased item {} -> {}", item.id, canon));
        }
    }
    Ok((migrated, notes))
}

/// Deterministic compiled binary pack codec (`WFCAT01\0` + u32 version=1 + 32B sha256 + u32 len + canonical JSON payload).
pub fn encode_compiled_pack(manifest: &CatalogManifest) -> Result<Vec<u8>, CatalogError> {
    let report = validate_catalog(manifest, AliasMode::Strict);
    if !report.valid {
        return Err(report.errors[0].clone());
    }
    let (canon, sha_hex) = build_canonical_manifest(manifest);
    let payload = serde_json::to_vec(&canon)
        .map_err(|e| CatalogError::new("ENCODE_ERROR", "manifest", e.to_string()))?;
    let mut sha_bytes = [0u8; 32];
    for i in 0..32 {
        sha_bytes[i] = u8::from_str_radix(&sha_hex[i * 2..i * 2 + 2], 16)
            .map_err(|e| CatalogError::new("ENCODE_ERROR", "sha256", e.to_string()))?;
    }
    let mut buf = Vec::with_capacity(8 + 4 + 32 + 4 + payload.len());
    buf.extend_from_slice(COMPILED_MAGIC);
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&sha_bytes);
    buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    buf.extend_from_slice(&payload);
    Ok(buf)
}

pub fn decode_compiled_pack(bytes: &[u8]) -> Result<(CatalogManifest, String), CatalogError> {
    if bytes.len() < 48 {
        return Err(CatalogError::new(
            "COMPILED_TRUNCATED",
            "header",
            "compiled pack shorter than 48-byte header",
        ));
    }
    if &bytes[0..8] != COMPILED_MAGIC {
        return Err(CatalogError::new(
            "COMPILED_BAD_MAGIC",
            "header",
            "invalid WFCAT01 magic bytes",
        ));
    }
    let version = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    if version != 1 {
        return Err(CatalogError::new(
            "COMPILED_BAD_VERSION",
            "version",
            format!("unsupported compiled pack version {}", version),
        ));
    }
    let expected_sha: String = bytes[12..44].iter().map(|b| format!("{:02x}", b)).collect();
    let len = u32::from_le_bytes([bytes[44], bytes[45], bytes[46], bytes[47]]) as usize;
    if bytes.len() != 48 + len {
        return Err(CatalogError::new(
            "COMPILED_LENGTH_MISMATCH",
            "payload",
            format!("expected {} bytes, got {}", 48 + len, bytes.len()),
        ));
    }
    let payload = &bytes[48..];
    let actual_sha = canonical_sha256_hex(payload);
    if actual_sha != expected_sha {
        return Err(CatalogError::new(
            "COMPILED_SHA_MISMATCH",
            "sha256",
            format!("digest mismatch: expected {}, got {}", expected_sha, actual_sha),
        ));
    }
    let manifest: CatalogManifest = serde_json::from_slice(payload)
        .map_err(|e| CatalogError::new("COMPILED_DECODE_ERROR", "payload", e.to_string()))?;
    Ok((manifest, actual_sha))
}

pub fn run_migration_tests(
    canonical_path: &Path,
    legacy_path: &Path,
    destructive_path: &Path,
) -> Result<MigrationTestReport, String> {
    let canonical = load_catalog_file(canonical_path)
        .map_err(|e| format!("failed loading canonical: {:?}", e))?;
    let legacy =
        load_catalog_file(legacy_path).map_err(|e| format!("failed loading legacy: {:?}", e))?;
    let destructive = load_catalog_file(destructive_path)
        .map_err(|e| format!("failed loading destructive: {:?}", e))?;

    let (_, canon_sha) = build_canonical_manifest(&canonical);
    let legacy_before_bytes = serde_json::to_vec(&legacy).unwrap_or_default();
    let legacy_before_sha = canonical_sha256_hex(&legacy_before_bytes);

    let mut cases = Vec::new();

    // Case 1: Positive v0.9 (resource.timber) -> v1.0 (resource.wood)
    let mig_ok = migrate_v0_9_to_v1_0(&legacy, canonical.items.len(), canonical.recipes.len());
    let legacy_after_sha = canonical_sha256_hex(&serde_json::to_vec(&legacy).unwrap_or_default());
    match mig_ok {
        Ok((migrated, notes)) => {
            let (_, mig_sha) = build_canonical_manifest(&migrated);
            cases.push(MigrationTestCase {
                id: "v0_9_timber_to_v1_0_wood".to_string(),
                source_version: "0.9".to_string(),
                target_version: "1.0".to_string(),
                accepted: mig_sha == canon_sha,
                source_preserved_unchanged: legacy_before_sha == legacy_after_sha,
                canonical_sha256_before: legacy_before_sha.clone(),
                canonical_sha256_after: Some(mig_sha),
                detail: notes.join("; "),
            });
        }
        Err(e) => {
            cases.push(MigrationTestCase {
                id: "v0_9_timber_to_v1_0_wood".to_string(),
                source_version: "0.9".to_string(),
                target_version: "1.0".to_string(),
                accepted: false,
                source_preserved_unchanged: legacy_before_sha == legacy_after_sha,
                canonical_sha256_before: legacy_before_sha,
                canonical_sha256_after: None,
                detail: format!("{}: {}", e.code, e.message),
            });
        }
    }

    // Case 2: Negative destructive migration (drops items/recipes) -> must reject without mutating source
    let dest_before_sha = canonical_sha256_hex(&serde_json::to_vec(&destructive).unwrap_or_default());
    let mig_bad = migrate_v0_9_to_v1_0(&destructive, canonical.items.len(), canonical.recipes.len());
    let dest_after_sha = canonical_sha256_hex(&serde_json::to_vec(&destructive).unwrap_or_default());
    let (rejected, detail) = match mig_bad {
        Err(e) => (true, format!("rejected {}: {}", e.code, e.message)),
        Ok(_) => (false, "ERROR: destructive migration unexpectedly accepted".to_string()),
    };
    cases.push(MigrationTestCase {
        id: "destructive_drop_rejected_source_preserved".to_string(),
        source_version: destructive.schema_version.clone(),
        target_version: "1.0".to_string(),
        accepted: !rejected,
        source_preserved_unchanged: dest_before_sha == dest_after_sha,
        canonical_sha256_before: dest_before_sha,
        canonical_sha256_after: None,
        detail,
    });

    // Case 3: Negative unsupported version downgrade (1.0 -> 1.0 via v0.9 migrator)
    let v1_before_sha = canonical_sha256_hex(&serde_json::to_vec(&canonical).unwrap_or_default());
    let mig_wrong_ver = migrate_v0_9_to_v1_0(&canonical, canonical.items.len(), canonical.recipes.len());
    let v1_after_sha = canonical_sha256_hex(&serde_json::to_vec(&canonical).unwrap_or_default());
    let (ver_rejected, ver_detail) = match mig_wrong_ver {
        Err(e) => (true, format!("rejected {}: {}", e.code, e.message)),
        Ok(_) => (false, "ERROR: wrong version unexpectedly accepted".to_string()),
    };
    cases.push(MigrationTestCase {
        id: "wrong_source_version_rejected".to_string(),
        source_version: "1.0".to_string(),
        target_version: "1.0".to_string(),
        accepted: !ver_rejected,
        source_preserved_unchanged: v1_before_sha == v1_after_sha,
        canonical_sha256_before: v1_before_sha,
        canonical_sha256_after: None,
        detail: ver_detail,
    });

    let all_passed = cases[0].accepted
        && cases[0].source_preserved_unchanged
        && !cases[1].accepted
        && cases[1].source_preserved_unchanged
        && !cases[2].accepted
        && cases[2].source_preserved_unchanged;

    Ok(MigrationTestReport {
        schema_version: "1.0".to_string(),
        all_passed,
        cases,
    })
}

fn validate_generic_json(raw: &str) -> Result<(serde_json::Value, String), ()> {
    let v: serde_json::Value = serde_json::from_str(raw).map_err(|_| ())?;
    let obj = v.as_object().ok_or(())?;
    if obj.get("schema_version").and_then(|x| x.as_str()) != Some("1.0") {
        return Err(());
    }
    if !obj.get("items").map(|x| x.is_array()).unwrap_or(false)
        || !obj.get("recipes").map(|x| x.is_array()).unwrap_or(false)
    {
        return Err(());
    }
    let mut m: CatalogManifest = serde_json::from_value(v.clone()).map_err(|_| ())?;
    m.expected_manifest_sha256 = None;
    let rep = validate_catalog(&m, AliasMode::Strict);
    if !rep.valid {
        return Err(());
    }
    Ok((v, rep.canonical_sha256))
}

fn median_us(mut samples: Vec<u64>) -> u64 {
    samples.sort();
    if samples.is_empty() {
        0
    } else {
        samples[samples.len() / 2]
    }
}

pub fn benchmark_schema_formats(
    catalog_path: &Path,
    neg_dir: &Path,
    iterations: usize,
) -> Result<FormatBenchReport, String> {
    let raw_catalog = fs::read_to_string(catalog_path).map_err(|e| e.to_string())?;
    let manifest: CatalogManifest =
        serde_json::from_str(&raw_catalog).map_err(|e| e.to_string())?;

    let mut neg_files = Vec::new();
    let entries = fs::read_dir(neg_dir).map_err(|e| e.to_string())?;
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) == Some("json") {
            let txt = fs::read_to_string(&p).map_err(|err| err.to_string())?;
            neg_files.push((p.file_name().unwrap().to_string_lossy().to_string(), txt));
        }
    }
    neg_files.sort_by(|a, b| a.0.cmp(&b.0));
    let neg_total = neg_files.len();

    // Mode 1: JSON (untyped serde_json::Value + imperative checks + single parse)
    let mut json_times = Vec::with_capacity(iterations);
    let mut json_digests = Vec::new();
    for _ in 0..iterations {
        let t0 = Instant::now();
        let res = validate_generic_json(&raw_catalog);
        json_times.push(t0.elapsed().as_micros() as u64);
        if let Ok((_v, sha)) = res {
            json_digests.push(sha);
        }
    }
    let json_rt_ok = match validate_generic_json(&raw_catalog) {
        Ok((v, _)) => serde_json::to_vec(&v)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .map(|rt| rt == v)
            .unwrap_or(false),
        Err(()) => false,
    };
    let json_neg_rej = neg_files
        .iter()
        .filter(|(name, txt)| {
            if name.contains("destructive") {
                let m: CatalogManifest = match serde_json::from_str(txt) {
                    Ok(v) => v,
                    Err(_) => return true,
                };
                migrate_v0_9_to_v1_0(&m, manifest.items.len(), manifest.recipes.len()).is_err()
            } else {
                validate_generic_json(txt).is_err()
            }
        })
        .count();
    let json_sha = json_digests.first().cloned().unwrap_or_default();
    let json_repeatable = json_digests.len() == iterations && json_digests.iter().all(|s| s == &json_sha);
    let json_mode = FormatModeResult {
        family_id: "JSON".to_string(),
        valid_catalog_accepted: json_digests.len() == iterations,
        canonical_sha256: json_sha.clone(),
        digest_repeatable: json_repeatable,
        negative_fixtures_total: neg_total,
        negative_fixtures_rejected: json_neg_rej,
        rejection_rate_pct: (json_neg_rej as u64 * 100) / (neg_total.max(1) as u64),
        roundtrip_lossless: json_rt_ok,
        serialized_bytes: raw_catalog.len(),
        median_validate_us: median_us(json_times),
        human_diffable_in_git: true,
        structured_field_diagnostics: false,
    };

    // Mode 2: TYPED (strict Rust struct deserialization + unit/scope/alias/cycle validation)
    let mut typed_times = Vec::with_capacity(iterations);
    let mut typed_digests = Vec::new();
    let (canon_manifest, expected_sha) = build_canonical_manifest(&manifest);
    let typed_bytes = serde_json::to_vec(&canon_manifest).map_err(|e| e.to_string())?;
    for _ in 0..iterations {
        let t0 = Instant::now();
        let parsed: CatalogManifest = serde_json::from_slice(&typed_bytes).unwrap();
        let rep = validate_catalog(&parsed, AliasMode::Strict);
        typed_times.push(t0.elapsed().as_micros() as u64);
        if rep.valid {
            typed_digests.push(rep.canonical_sha256);
        }
    }
    let typed_neg_rej = neg_files
        .iter()
        .filter(|(name, txt)| match serde_json::from_str::<CatalogManifest>(txt) {
            Err(_) => true,
            Ok(m) => {
                if name.contains("destructive") {
                    migrate_v0_9_to_v1_0(&m, manifest.items.len(), manifest.recipes.len()).is_err()
                } else {
                    !validate_catalog(&m, AliasMode::Strict).valid
                }
            }
        })
        .count();
    let typed_roundtrip: CatalogManifest =
        serde_json::from_slice(&typed_bytes).map_err(|e| e.to_string())?;
    let typed_sha = typed_digests.first().cloned().unwrap_or_default();
    let typed_repeatable =
        typed_digests.len() == iterations && typed_digests.iter().all(|s| s == &typed_sha);
    let typed_mode = FormatModeResult {
        family_id: "TYPED".to_string(),
        valid_catalog_accepted: typed_digests.len() == iterations,
        canonical_sha256: typed_sha.clone(),
        digest_repeatable: typed_repeatable,
        negative_fixtures_total: neg_total,
        negative_fixtures_rejected: typed_neg_rej,
        rejection_rate_pct: (typed_neg_rej as u64 * 100) / (neg_total.max(1) as u64),
        roundtrip_lossless: typed_roundtrip == canon_manifest,
        serialized_bytes: typed_bytes.len(),
        median_validate_us: median_us(typed_times),
        human_diffable_in_git: true,
        structured_field_diagnostics: true,
    };

    // Mode 3: COMPILED (typed source + WFCAT01 binary pack with embedded digest header)
    let compiled_bytes = encode_compiled_pack(&canon_manifest).map_err(|e| e.message)?;
    let mut comp_times = Vec::with_capacity(iterations);
    let mut comp_digests = Vec::new();
    for _ in 0..iterations {
        let t0 = Instant::now();
        let (decoded, sha) = decode_compiled_pack(&compiled_bytes).unwrap();
        let rep = validate_catalog(&decoded, AliasMode::Strict);
        comp_times.push(t0.elapsed().as_micros() as u64);
        if rep.valid {
            comp_digests.push(sha);
        }
    }
    let comp_neg_rej = neg_files
        .iter()
        .filter(|(name, txt)| match serde_json::from_str::<CatalogManifest>(txt) {
            Err(_) => true,
            Ok(m) => {
                if name.contains("destructive") {
                    migrate_v0_9_to_v1_0(&m, manifest.items.len(), manifest.recipes.len()).is_err()
                } else {
                    encode_compiled_pack(&m).is_err()
                }
            }
        })
        .count();
    let (decoded_rt, rt_sha) = decode_compiled_pack(&compiled_bytes).map_err(|e| e.message)?;
    let comp_sha = comp_digests.first().cloned().unwrap_or_default();
    let comp_repeatable =
        comp_digests.len() == iterations && comp_digests.iter().all(|s| s == &comp_sha);
    let comp_mode = FormatModeResult {
        family_id: "COMPILED".to_string(),
        valid_catalog_accepted: comp_digests.len() == iterations,
        canonical_sha256: comp_sha.clone(),
        digest_repeatable: comp_repeatable,
        negative_fixtures_total: neg_total,
        negative_fixtures_rejected: comp_neg_rej,
        rejection_rate_pct: (comp_neg_rej as u64 * 100) / (neg_total.max(1) as u64),
        roundtrip_lossless: decoded_rt == canon_manifest && rt_sha == expected_sha,
        serialized_bytes: compiled_bytes.len(),
        median_validate_us: median_us(comp_times),
        human_diffable_in_git: false,
        structured_field_diagnostics: true,
    };

    let all_match = json_sha == expected_sha && typed_sha == expected_sha && comp_sha == expected_sha;

    Ok(FormatBenchReport {
        schema_version: "1.0".to_string(),
        workload_catalog: catalog_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
        iterations_per_mode: iterations,
        modes: vec![json_mode, typed_mode, comp_mode],
        all_canonical_digests_match: all_match,
    })
}
