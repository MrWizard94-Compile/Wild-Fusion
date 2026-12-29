use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const GRID_SIZE: usize = 16; // 16x16 macro-cells (each cell = 64m -> 1024m x 1024m)
pub const MAX_SEAM_ELEV_DELTA_MM: i32 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BiomeKind {
    TemperateForest,
    RockyUplands,
    CoalBasin,
    Wetlands,
    GeothermalBasin,
}

impl BiomeKind {
    pub fn all() -> [BiomeKind; 5] {
        [
            BiomeKind::TemperateForest,
            BiomeKind::RockyUplands,
            BiomeKind::CoalBasin,
            BiomeKind::Wetlands,
            BiomeKind::GeothermalBasin,
        ]
    }
    pub fn id(self) -> &'static str {
        match self {
            BiomeKind::TemperateForest => "biome.temperate_forest",
            BiomeKind::RockyUplands => "biome.rocky_uplands",
            BiomeKind::CoalBasin => "biome.coal_basin",
            BiomeKind::Wetlands => "biome.wetlands",
            BiomeKind::GeothermalBasin => "biome.geothermal_basin",
        }
    }
    pub fn strategic_benefit(self) -> &'static str {
        match self {
            BiomeKind::TemperateForest => "balanced_starter_timber_iron_copper_coal_water_biomass_silica",
            BiomeKind::RockyUplands => "abundant_iron_copper_coal_limestone_silica_bauxite_rare_earth",
            BiomeKind::CoalBasin => "high_density_coal_crude_oil_iron_copper_limestone",
            BiomeKind::Wetlands => "abundant_water_biomass_wood_silica_crude_oil",
            BiomeKind::GeothermalBasin => "unique_sulfur_plus_bauxite_rare_earth_limestone_silica",
        }
    }
    pub fn strategic_challenge(self) -> &'static str {
        match self {
            BiomeKind::TemperateForest => "no_sulfur_bauxite_rare_earth_or_oil_wet_ground_and_storms",
            BiomeKind::RockyUplands => "exposure_and_storm_hazards_no_water_biomass_oil_or_sulfur",
            BiomeKind::CoalBasin => "dust_and_unstable_ground_hazards_no_water_biomass_or_sulfur",
            BiomeKind::Wetlands => "flood_and_wet_ground_hazards_no_iron_copper_coal_or_sulfur",
            BiomeKind::GeothermalBasin => "heat_and_toxic_pocket_hazards_no_water_biomass_oil_or_iron",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DepositPolicy {
    Finite,
    Regen,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RenewalClass {
    Finite,
    BoundedReplenishment,
    BoundedRegrowth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositNode {
    pub deposit_id: String,
    pub resource_id: String,
    pub biome: BiomeKind,
    pub cell: (usize, usize),
    pub unit: String,
    pub max_capacity: u64,
    pub remaining: u64,
    pub renewal: RenewalClass,
    pub public_corridor_protected: bool,
    pub claimed_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HabitatTemplate {
    pub template_version: u32,
    pub biome_id: String,
    pub allowed_resources: Vec<String>,
    pub allowed_hazards: Vec<String>,
    pub schema_migration_notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationDiff {
    pub from_version: u32,
    pub to_version: u32,
    pub preserved_biome_ids: Vec<String>,
    pub added_migration_notes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedConfig {
    pub seed: u64,
    pub policy: DepositPolicy,
    pub blocked_cells: BTreeSet<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedEvaluationReceipt {
    pub seed: u64,
    pub accepted: bool,
    pub silent_reroll_attempted: bool,
    pub failure_reason: Option<String>,
    pub max_seam_elev_delta_mm: i32,
    pub canonical_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdempotencyEntry {
    pub payload_fingerprint: String,
    pub result_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedWorld {
    pub schema_version: u32,
    pub generator_version: String,
    pub seed: u64,
    pub policy: DepositPolicy,
    pub terrain_cells: BTreeMap<String, (BiomeKind, i32, bool)>, // "x,y" -> (biome, elev_mm, walkable)
    pub start_pad_a: (usize, usize),
    pub start_pad_b: (usize, usize),
    pub public_corridor_cells: BTreeSet<(usize, usize)>,
    pub claimed_cells: BTreeMap<String, String>,
    pub deposits: BTreeMap<String, DepositNode>,
    pub depleted_never_auto_renewed: u64,
    pub bounded_replenished_units: u64,
    pub applied_requests: BTreeMap<String, IdempotencyEntry>,
}

pub struct CanonicalHasher {
    data: Vec<u8>,
}

impl CanonicalHasher {
    pub fn new(domain: &str) -> Self {
        let mut h = Self { data: Vec::new() };
        h.push_str(domain);
        h
    }
    pub fn push_u64(&mut self, v: u64) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }
    pub fn push_i32(&mut self, v: i32) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }
    pub fn push_bool(&mut self, v: bool) {
        self.data.push(u8::from(v));
    }
    pub fn push_str(&mut self, s: &str) {
        self.push_u64(s.len() as u64);
        self.data.extend_from_slice(s.as_bytes());
    }
    pub fn finish_hex(&self) -> String {
        let digest = Sha256::digest(&self.data);
        let mut out = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write;
            let _ = write!(&mut out, "{:02x}", b);
        }
        out
    }
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn canonical_biome_ids() -> [&'static str; 5] {
    [
        "biome.temperate_forest",
        "biome.rocky_uplands",
        "biome.coal_basin",
        "biome.wetlands",
        "biome.geothermal_basin",
    ]
}

pub fn canonical_resource_ids() -> [&'static str; 14] {
    [
        "resource.wood",
        "resource.stone",
        "resource.iron_ore",
        "resource.copper_ore",
        "resource.coal",
        "resource.scrap",
        "resource.water",
        "resource.silica",
        "resource.limestone",
        "resource.sulfur",
        "resource.crude_oil",
        "resource.biomass",
        "resource.bauxite",
        "resource.rare_earth_ore",
    ]
}

pub fn canonical_biome_hazard_ids() -> [&'static str; 8] {
    [
        "hazard.wet_ground",
        "hazard.storm",
        "hazard.exposure",
        "hazard.dust",
        "hazard.unstable_ground",
        "hazard.flood",
        "hazard.heat",
        "hazard.toxic_pocket",
    ]
}

/// Exact canonical biome templates matching planning/world-catalog.v0.1.json byte-for-byte.
pub fn m7_habitat_templates(version: u32) -> Result<Vec<HabitatTemplate>, String> {
    if version == 0 || version > 2 {
        return Err("UNAPPROVED_HABITAT_MIGRATION".to_string());
    }
    let notes = if version == 2 {
        vec!["v1->v2:added_blended_seam_band_400mm".to_string()]
    } else {
        vec![]
    };
    Ok(vec![
        HabitatTemplate {
            template_version: version,
            biome_id: "biome.temperate_forest".to_string(),
            allowed_resources: vec![
                "resource.wood".into(), "resource.stone".into(), "resource.iron_ore".into(),
                "resource.copper_ore".into(), "resource.coal".into(), "resource.scrap".into(),
                "resource.water".into(), "resource.biomass".into(), "resource.silica".into(),
            ],
            allowed_hazards: vec!["hazard.wet_ground".into(), "hazard.storm".into()],
            schema_migration_notes: notes.clone(),
        },
        HabitatTemplate {
            template_version: version,
            biome_id: "biome.rocky_uplands".to_string(),
            allowed_resources: vec![
                "resource.stone".into(), "resource.iron_ore".into(), "resource.copper_ore".into(),
                "resource.coal".into(), "resource.silica".into(), "resource.limestone".into(),
                "resource.bauxite".into(), "resource.rare_earth_ore".into(), "resource.scrap".into(),
            ],
            allowed_hazards: vec!["hazard.exposure".into(), "hazard.storm".into()],
            schema_migration_notes: notes.clone(),
        },
        HabitatTemplate {
            template_version: version,
            biome_id: "biome.coal_basin".to_string(),
            allowed_resources: vec![
                "resource.coal".into(), "resource.iron_ore".into(), "resource.stone".into(),
                "resource.limestone".into(), "resource.copper_ore".into(), "resource.crude_oil".into(),
                "resource.scrap".into(),
            ],
            allowed_hazards: vec!["hazard.dust".into(), "hazard.unstable_ground".into()],
            schema_migration_notes: notes.clone(),
        },
        HabitatTemplate {
            template_version: version,
            biome_id: "biome.wetlands".to_string(),
            allowed_resources: vec![
                "resource.water".into(), "resource.biomass".into(), "resource.wood".into(),
                "resource.silica".into(), "resource.crude_oil".into(), "resource.scrap".into(),
            ],
            allowed_hazards: vec!["hazard.flood".into(), "hazard.wet_ground".into()],
            schema_migration_notes: notes.clone(),
        },
        HabitatTemplate {
            template_version: version,
            biome_id: "biome.geothermal_basin".to_string(),
            allowed_resources: vec![
                "resource.sulfur".into(), "resource.stone".into(), "resource.silica".into(),
                "resource.rare_earth_ore".into(), "resource.bauxite".into(), "resource.limestone".into(),
                "resource.scrap".into(),
            ],
            allowed_hazards: vec!["hazard.heat".into(), "hazard.toxic_pocket".into()],
            schema_migration_notes: notes,
        },
    ])
}

pub fn validate_habitat_template(t: &HabitatTemplate) -> Result<(), String> {
    if t.template_version == 0 || t.template_version > 2 {
        return Err("UNAPPROVED_HABITAT_VERSION".to_string());
    }
    if t.biome_id.is_empty() || t.allowed_resources.is_empty() || t.allowed_hazards.is_empty() {
        return Err("MISSING_HABITAT_FIELD".to_string());
    }
    if !canonical_biome_ids().contains(&t.biome_id.as_str()) {
        return Err(format!("UNKNOWN_BIOME_ID:{}", t.biome_id));
    }
    let valid_res = canonical_resource_ids();
    let valid_haz = canonical_biome_hazard_ids();
    for r in &t.allowed_resources {
        if r.contains("rail") || r.contains("raid") {
            return Err("OUT_OF_SCOPE_FEATURE_LEAK".to_string());
        }
        if !valid_res.contains(&r.as_str()) {
            return Err(format!("UNKNOWN_RESOURCE_ID:{r}"));
        }
    }
    for h in &t.allowed_hazards {
        if h.contains("rail") || h.contains("raid") {
            return Err("OUT_OF_SCOPE_FEATURE_LEAK".to_string());
        }
        if !valid_haz.contains(&h.as_str()) {
            return Err(format!("UNKNOWN_HAZARD_ID:{h}"));
        }
    }
    Ok(())
}

/// RC-R-131 versioned habitat migration recording exact diff and rejecting unstable biome identities.
pub fn migrate_habitat_templates(from: &[HabitatTemplate], to: &[HabitatTemplate]) -> Result<MigrationDiff, String> {
    if from.is_empty() || to.is_empty() {
        return Err("EMPTY_TEMPLATE_SET".to_string());
    }
    let from_v = from[0].template_version;
    let to_v = to[0].template_version;
    if !(from_v == 1 && to_v == 2) {
        return Err("UNAPPROVED_HABITAT_MIGRATION".to_string());
    }
    let mut from_ids = BTreeSet::new();
    for t in from {
        if t.template_version != from_v {
            return Err("MIXED_TEMPLATE_VERSION".to_string());
        }
        validate_habitat_template(t)?;
        if !from_ids.insert(t.biome_id.clone()) {
            return Err(format!("DUPLICATE_BIOME_ID:{}", t.biome_id));
        }
    }
    let mut to_ids = BTreeSet::new();
    let mut added_notes = 0usize;
    for t in to {
        if t.template_version != to_v {
            return Err("MIXED_TEMPLATE_VERSION".to_string());
        }
        validate_habitat_template(t)?;
        if !to_ids.insert(t.biome_id.clone()) {
            return Err(format!("DUPLICATE_BIOME_ID:{}", t.biome_id));
        }
        added_notes = added_notes.saturating_add(t.schema_migration_notes.len());
    }
    if from_ids != to_ids {
        return Err("UNSTABLE_HABITAT_IDENTITY".to_string());
    }
    Ok(MigrationDiff {
        from_version: from_v,
        to_version: to_v,
        preserved_biome_ids: to_ids.into_iter().collect(),
        added_migration_notes: added_notes,
    })
}

/// RC-R-097 mathematical non-dominance check: fails if any single biome contains all resources of all other biomes.
pub fn verify_no_universally_superior_biome(templates: &[HabitatTemplate]) -> Result<(), String> {
    let distinct_biomes: BTreeSet<&str> = templates.iter().map(|t| t.biome_id.as_str()).collect();
    if distinct_biomes.len() < 5 {
        return Err("MISSING_REQUIRED_BIOME".to_string());
    }
    let sets: Vec<(&str, BTreeSet<&str>)> = templates
        .iter()
        .map(|t| (t.biome_id.as_str(), t.allowed_resources.iter().map(|s| s.as_str()).collect()))
        .collect();
    for (i, (bi, si)) in sets.iter().enumerate() {
        let dominates_all = sets.iter().enumerate().all(|(j, (_, sj))| i == j || sj.is_subset(si));
        if dominates_all {
            return Err(format!("DOMINATED_BIOME_TRADEOFF:{bi}"));
        }
    }
    Ok(())
}

pub fn deposit_allowed_in_biome(resource_id: &str, biome: BiomeKind) -> bool {
    match resource_id {
        "resource.water" | "resource.biomass" => matches!(biome, BiomeKind::TemperateForest | BiomeKind::Wetlands),
        "resource.silica" => matches!(biome, BiomeKind::TemperateForest | BiomeKind::RockyUplands | BiomeKind::Wetlands | BiomeKind::GeothermalBasin),
        "resource.limestone" => matches!(biome, BiomeKind::RockyUplands | BiomeKind::CoalBasin | BiomeKind::GeothermalBasin),
        "resource.sulfur" => matches!(biome, BiomeKind::GeothermalBasin),
        "resource.crude_oil" => matches!(biome, BiomeKind::CoalBasin | BiomeKind::Wetlands),
        "resource.bauxite" | "resource.rare_earth_ore" => matches!(biome, BiomeKind::RockyUplands | BiomeKind::GeothermalBasin),
        _ => false,
    }
}

fn raw_biome_and_base_elev(x: usize, y: usize) -> (BiomeKind, i32) {
    let biome = if x >= 4 && x <= 11 && y >= 4 && y <= 11 {
        BiomeKind::TemperateForest
    } else if x < 8 && y < 8 {
        BiomeKind::RockyUplands
    } else if x >= 8 && y < 8 {
        BiomeKind::CoalBasin
    } else if x < 8 && y >= 8 {
        BiomeKind::Wetlands
    } else {
        BiomeKind::GeothermalBasin
    };
    let elev_base: i32 = match biome {
        BiomeKind::Wetlands => 500,
        BiomeKind::TemperateForest => 750,
        BiomeKind::CoalBasin => 850,
        BiomeKind::GeothermalBasin => 950,
        BiomeKind::RockyUplands => 1100,
    };
    (biome, elev_base)
}

/// Pure function of (seed, x, y) with deterministic 3x3 neighborhood seam blending (<= 250 mm max adjacent delta!).
fn cell_biome_and_elev(seed: u64, x: usize, y: usize) -> (BiomeKind, i32) {
    let (biome, _) = raw_biome_and_base_elev(x, y);
    let mut sum: i32 = 0;
    let mut weight: i32 = 0;
    for dx in -1isize..=1 {
        for dy in -1isize..=1 {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && nx < (GRID_SIZE as isize) && ny >= 0 && ny < (GRID_SIZE as isize) {
                sum += raw_biome_and_base_elev(nx as usize, ny as usize).1;
                weight += 1;
            }
        }
    }
    let blended = sum / weight.max(1);
    let jitter = ((splitmix64(seed ^ ((x as u64) << 16) ^ (y as u64)) % 2) as i32) * 25;
    (biome, blended + jitter)
}

impl SeedWorld {
    /// Generates world deterministically regardless of region load order (validates rx < 2 && ry < 2).
    pub fn generate_with_region_order(seed: u64, policy: DepositPolicy, region_order: &[(usize, usize)]) -> Self {
        let mut terrain_cells = BTreeMap::new();
        for &(rx, ry) in region_order {
            if rx >= 2 || ry >= 2 {
                continue;
            }
            let x0 = rx * 8;
            let y0 = ry * 8;
            for x in x0..(x0 + 8) {
                for y in y0..(y0 + 8) {
                    let (b, elev) = cell_biome_and_elev(seed, x, y);
                    terrain_cells.insert(format!("{x},{y}"), (b, elev, true));
                }
            }
        }
        let start_pad_a = (6, 6);
        let start_pad_b = (9, 9);

        // Two independent public corridors: horizontal y=7, vertical x=7, plus perimeter ring
        let mut public_corridor_cells = BTreeSet::new();
        for i in 0..GRID_SIZE {
            public_corridor_cells.insert((i, 7));
            public_corridor_cells.insert((7, i));
            public_corridor_cells.insert((i, 0));
            public_corridor_cells.insert((i, GRID_SIZE - 1));
            public_corridor_cells.insert((0, i));
            public_corridor_cells.insert((GRID_SIZE - 1, i));
        }

        // 16 strictly disjoint cells across BOTH shift=0 and shift=1, each matching its actual terrain biome & world-catalog.v0.1.json!
        let mut deposits = BTreeMap::new();
        let shift = (splitmix64(seed) % 2) as usize;
        let specs: Vec<(&str, &str, (usize, usize), (usize, usize), &str, u64, RenewalClass)> = vec![
            ("deposit.water", "resource.water", (2, 12 + shift), (5, 10 + shift), "L", 2400, RenewalClass::BoundedReplenishment),
            ("deposit.silica", "resource.silica", (2, 3 + shift), (5, 13 + shift), "item", 360, RenewalClass::Finite),
            ("deposit.limestone", "resource.limestone", (4 + shift, 2), (12, 2 + shift), "item", 360, RenewalClass::Finite),
            ("deposit.sulfur", "resource.sulfur", (12, 12 + shift), (14, 9 + shift), "item", 180, RenewalClass::Finite),
            ("deposit.crude_oil", "resource.crude_oil", (10, 2 + shift), (2 + shift, 14), "L", 900, RenewalClass::Finite),
            ("deposit.biomass", "resource.biomass", (3, 9 + shift), (8 + shift, 5), "item", 160, RenewalClass::BoundedRegrowth),
            ("deposit.bauxite", "resource.bauxite", (1 + shift, 5), (9 + shift, 13), "item", 240, RenewalClass::Finite),
            ("deposit.rare_earth_ore", "resource.rare_earth_ore", (13 + shift, 14), (1 + shift, 1), "item", 160, RenewalClass::Finite),
        ];

        for (dep_prefix, res_id, c1, c2, unit, cap, ren) in specs {
            for (tag, cell) in [("primary", c1), ("alternate", c2)] {
                let id = format!("{dep_prefix}.{seed}.{tag}");
                let (actual_biome, _) = cell_biome_and_elev(seed, cell.0, cell.1);
                deposits.insert(
                    id.clone(),
                    DepositNode {
                        deposit_id: id,
                        resource_id: res_id.to_string(),
                        biome: actual_biome,
                        cell,
                        unit: unit.to_string(),
                        max_capacity: cap,
                        remaining: cap,
                        renewal: ren,
                        public_corridor_protected: tag == "alternate",
                        claimed_by: None,
                    },
                );
            }
        }

        Self {
            schema_version: 1,
            generator_version: "wf-worldgen-m7/1.0".to_string(),
            seed,
            policy,
            terrain_cells,
            start_pad_a,
            start_pad_b,
            public_corridor_cells,
            claimed_cells: BTreeMap::new(),
            deposits,
            depleted_never_auto_renewed: 0,
            bounded_replenished_units: 0,
            applied_requests: BTreeMap::new(),
        }
    }

    pub fn max_seam_elevation_delta_mm(&self) -> i32 {
        let mut max_d = 0i32;
        for x in 0..GRID_SIZE {
            for y in 0..GRID_SIZE {
                let Some(&(b1, e1, _)) = self.terrain_cells.get(&format!("{x},{y}")) else { continue };
                for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                    if nx < GRID_SIZE && ny < GRID_SIZE {
                        if let Some(&(b2, e2, _)) = self.terrain_cells.get(&format!("{nx},{ny}")) {
                            if b1 != b2 {
                                let d = e1.abs_diff(e2).min(i32::MAX as u32) as i32;
                                if d > max_d {
                                    max_d = d;
                                }
                            }
                        }
                    }
                }
            }
        }
        max_d
    }

    pub fn claim_cell(&mut self, actor: &str, cell: (usize, usize)) -> Result<(), String> {
        if actor.is_empty() {
            return Err("EMPTY_ACTOR".to_string());
        }
        if cell.0 >= GRID_SIZE || cell.1 >= GRID_SIZE {
            return Err("OUT_OF_BOUNDS".to_string());
        }
        if self.public_corridor_cells.contains(&cell) || cell == self.start_pad_a || cell == self.start_pad_b {
            return Err("PUBLIC_CORRIDOR_UNCLAIMABLE".to_string());
        }
        // Check ALL deposits on `cell` first so no collision can ever bypass protection
        for d in self.deposits.values() {
            if d.cell == cell {
                if d.public_corridor_protected {
                    return Err("PUBLIC_ALTERNATE_MONOPOLY_BLOCKED".to_string());
                }
                if let Some(ref owner) = d.claimed_by {
                    if owner != actor {
                        return Err("ALREADY_CLAIMED_BY_OTHER".to_string());
                    }
                }
            }
        }
        let ckey = format!("{},{}", cell.0, cell.1);
        if let Some(existing) = self.claimed_cells.get(&ckey) {
            if existing != actor {
                return Err("ALREADY_CLAIMED_BY_OTHER".to_string());
            }
        }
        for d in self.deposits.values_mut() {
            if d.cell == cell {
                d.claimed_by = Some(actor.to_string());
            }
        }
        self.claimed_cells.insert(ckey, actor.to_string());
        Ok(())
    }

    pub fn shortest_path_cells(
        &self,
        start: (usize, usize),
        goal: (usize, usize),
        blocked_cells: &BTreeSet<(usize, usize)>,
    ) -> Option<usize> {
        if start.0 >= GRID_SIZE || start.1 >= GRID_SIZE || goal.0 >= GRID_SIZE || goal.1 >= GRID_SIZE {
            return None;
        }
        if blocked_cells.contains(&start) || blocked_cells.contains(&goal) {
            return None;
        }
        if !self.terrain_cells.get(&format!("{},{}", start.0, start.1)).map(|t| t.2).unwrap_or(false)
            || !self.terrain_cells.get(&format!("{},{}", goal.0, goal.1)).map(|t| t.2).unwrap_or(false)
        {
            return None;
        }
        let mut q = VecDeque::new();
        let mut dist = BTreeMap::new();
        q.push_back(start);
        dist.insert(start, 0usize);
        while let Some(curr) = q.pop_front() {
            let Some(&d) = dist.get(&curr) else { continue };
            if curr == goal {
                return Some(d);
            }
            let (cx, cy) = curr;
            let nbrs = [
                (cx.checked_sub(1), Some(cy)),
                (cx.checked_add(1).filter(|&v| v < GRID_SIZE), Some(cy)),
                (Some(cx), cy.checked_sub(1)),
                (Some(cx), cy.checked_add(1).filter(|&v| v < GRID_SIZE)),
            ];
            for (nx, ny) in nbrs {
                if let (Some(x), Some(y)) = (nx, ny) {
                    let nxt = (x, y);
                    if !blocked_cells.contains(&nxt)
                        && self.terrain_cells.get(&format!("{x},{y}")).map(|t| t.2).unwrap_or(false)
                        && !dist.contains_key(&nxt)
                    {
                        dist.insert(nxt, d.saturating_add(1));
                        q.push_back(nxt);
                    }
                }
            }
        }
        None
    }

    pub fn harvest_deposit(&mut self, deposit_id: &str, requested: u64) -> Result<u64, String> {
        if requested == 0 {
            return Err("ZERO_HARVEST_REQUEST".to_string());
        }
        let d = self.deposits.get_mut(deposit_id).ok_or_else(|| "UNKNOWN_DEPOSIT".to_string())?;
        if d.remaining == 0 {
            return Err("DEPOSIT_DEPLETED".to_string());
        }
        let taken = requested.min(d.remaining);
        d.remaining = d.remaining.saturating_sub(taken);
        Ok(taken)
    }

    pub fn harvest_deposit_idempotent(
        &mut self,
        request_id: &str,
        actor: &str,
        deposit_id: &str,
        requested: u64,
    ) -> Result<u64, String> {
        if request_id.is_empty() {
            return Err("EMPTY_REQUEST_ID".to_string());
        }
        if actor.is_empty() {
            return Err("EMPTY_ACTOR".to_string());
        }
        if requested == 0 {
            return Err("ZERO_HARVEST_REQUEST".to_string());
        }
        let mut h = CanonicalHasher::new("harvest_deposit");
        h.push_str(actor);
        h.push_str(deposit_id);
        h.push_u64(requested);
        let fp = h.finish_hex();
        if let Some(prev) = self.applied_requests.get(request_id) {
            if prev.payload_fingerprint == fp {
                return prev.result_code.parse::<u64>().map_err(|_| "CORRUPT_IDEM".to_string());
            }
            return Err("IDEMPOTENCY_CONFLICT".to_string());
        }
        let d_ref = self.deposits.get(deposit_id).ok_or_else(|| "UNKNOWN_DEPOSIT".to_string())?;
        if let Some(ref owner) = d_ref.claimed_by {
            if owner != actor {
                return Err("UNAUTHORIZED_CLAIMED_DEPOSIT".to_string());
            }
        }
        let taken = self.harvest_deposit(deposit_id, requested)?;
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fp,
                result_code: taken.to_string(),
            },
        );
        Ok(taken)
    }

    pub fn advance_day_replenishment(&mut self) {
        for d in self.deposits.values_mut() {
            match self.policy {
                DepositPolicy::Finite => {
                    if d.remaining == 0 {
                        self.depleted_never_auto_renewed = self.depleted_never_auto_renewed.saturating_add(1);
                    }
                }
                DepositPolicy::Regen => {
                    let headroom = d.max_capacity.saturating_sub(d.remaining);
                    let add = (d.max_capacity / 10).min(headroom);
                    d.remaining = d.remaining.saturating_add(add);
                    self.bounded_replenished_units = self.bounded_replenished_units.saturating_add(add);
                }
                DepositPolicy::Mixed => {
                    match d.renewal {
                        RenewalClass::Finite => {
                            if d.remaining == 0 {
                                self.depleted_never_auto_renewed = self.depleted_never_auto_renewed.saturating_add(1);
                            }
                        }
                        RenewalClass::BoundedReplenishment | RenewalClass::BoundedRegrowth => {
                            let headroom = d.max_capacity.saturating_sub(d.remaining);
                            let add = (d.max_capacity / 10).min(headroom);
                            d.remaining = d.remaining.saturating_add(add);
                            self.bounded_replenished_units = self.bounded_replenished_units.saturating_add(add);
                        }
                    }
                }
            }
        }
    }

    /// Evaluates a seed config faithfully with ZERO silent reroll, explicitly recording any failure reason.
    pub fn evaluate_seed_config(cfg: &SeedConfig) -> SeedEvaluationReceipt {
        let w = Self::generate_with_region_order(cfg.seed, cfg.policy, &[(0, 0), (1, 0), (0, 1), (1, 1)]);
        let h = w.canonical_sha256();
        let max_seam = w.max_seam_elevation_delta_mm();
        let present_biomes: BTreeSet<BiomeKind> = w.terrain_cells.values().map(|t| t.0).collect();
        if present_biomes.len() < 5 {
            return SeedEvaluationReceipt {
                seed: cfg.seed,
                accepted: false,
                silent_reroll_attempted: false,
                failure_reason: Some("MISSING_BIOME".to_string()),
                max_seam_elev_delta_mm: max_seam,
                canonical_sha256: h,
            };
        }
        if max_seam > MAX_SEAM_ELEV_DELTA_MM {
            return SeedEvaluationReceipt {
                seed: cfg.seed,
                accepted: false,
                silent_reroll_attempted: false,
                failure_reason: Some("SEAM_ELEVATION_DISCONTINUITY".to_string()),
                max_seam_elev_delta_mm: max_seam,
                canonical_sha256: h,
            };
        }
        let mut used_cells = BTreeSet::new();
        for d in w.deposits.values() {
            if !used_cells.insert(d.cell) {
                return SeedEvaluationReceipt {
                    seed: cfg.seed,
                    accepted: false,
                    silent_reroll_attempted: false,
                    failure_reason: Some("DEPOSIT_CELL_COLLISION".to_string()),
                    max_seam_elev_delta_mm: max_seam,
                    canonical_sha256: h,
                };
            }
            if !deposit_allowed_in_biome(&d.resource_id, d.biome) {
                return SeedEvaluationReceipt {
                    seed: cfg.seed,
                    accepted: false,
                    silent_reroll_attempted: false,
                    failure_reason: Some(format!("INCOMPATIBLE_DEPOSIT_BIOME:{}", d.deposit_id)),
                    max_seam_elev_delta_mm: max_seam,
                    canonical_sha256: h,
                };
            }
            if w.shortest_path_cells(w.start_pad_a, d.cell, &cfg.blocked_cells).is_none()
                || w.shortest_path_cells(w.start_pad_b, d.cell, &cfg.blocked_cells).is_none()
            {
                return SeedEvaluationReceipt {
                    seed: cfg.seed,
                    accepted: false,
                    silent_reroll_attempted: false,
                    failure_reason: Some(format!("INACCESSIBLE_ESSENTIAL_DEPOSIT:{}", d.deposit_id)),
                    max_seam_elev_delta_mm: max_seam,
                    canonical_sha256: h,
                };
            }
        }
        SeedEvaluationReceipt {
            seed: cfg.seed,
            accepted: true,
            silent_reroll_attempted: false,
            failure_reason: None,
            max_seam_elev_delta_mm: max_seam,
            canonical_sha256: h,
        }
    }

    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-multibiome-world-core:v2");
        h.push_u64(self.schema_version as u64);
        h.push_str(&self.generator_version);
        h.push_u64(self.seed);
        h.push_u64(match self.policy {
            DepositPolicy::Finite => 1,
            DepositPolicy::Regen => 2,
            DepositPolicy::Mixed => 3,
        });
        h.push_u64(self.start_pad_a.0 as u64);
        h.push_u64(self.start_pad_a.1 as u64);
        h.push_u64(self.start_pad_b.0 as u64);
        h.push_u64(self.start_pad_b.1 as u64);
        h.push_u64(self.depleted_never_auto_renewed);
        h.push_u64(self.bounded_replenished_units);
        h.push_u64(self.terrain_cells.len() as u64);
        for (cell_k, &(b, elev, walk)) in &self.terrain_cells {
            h.push_str(cell_k);
            h.push_str(b.id());
            h.push_i32(elev);
            h.push_bool(walk);
        }
        h.push_u64(self.public_corridor_cells.len() as u64);
        for &(cx, cy) in &self.public_corridor_cells {
            h.push_u64(cx as u64);
            h.push_u64(cy as u64);
        }
        h.push_u64(self.claimed_cells.len() as u64);
        for (ck, owner) in &self.claimed_cells {
            h.push_str(ck);
            h.push_str(owner);
        }
        h.push_u64(self.deposits.len() as u64);
        for (id, d) in &self.deposits {
            h.push_str(id);
            h.push_str(&d.deposit_id);
            h.push_str(&d.resource_id);
            h.push_str(d.biome.id());
            h.push_u64(d.cell.0 as u64);
            h.push_u64(d.cell.1 as u64);
            h.push_str(&d.unit);
            h.push_u64(d.max_capacity);
            h.push_u64(d.remaining);
            h.push_u64(match d.renewal {
                RenewalClass::Finite => 1,
                RenewalClass::BoundedReplenishment => 2,
                RenewalClass::BoundedRegrowth => 3,
            });
            h.push_bool(d.public_corridor_protected);
            h.push_bool(d.claimed_by.is_some());
            if let Some(c) = &d.claimed_by {
                h.push_str(c);
            }
        }
        h.push_u64(self.applied_requests.len() as u64);
        for (rid, ie) in &self.applied_requests {
            h.push_str(rid);
            h.push_str(&ie.payload_fingerprint);
            h.push_str(&ie.result_code);
        }
        h.finish_hex()
    }

    pub fn save_snapshot(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| format!("SAVE_ERR:{e}"))
    }

    pub fn load_snapshot(raw: &str) -> Result<Self, String> {
        let w: Self = serde_json::from_str(raw).map_err(|e| format!("LOAD_ERR:{e}"))?;
        if w.schema_version != 1 {
            return Err("UNSUPPORTED_SCHEMA".to_string());
        }
        if w.generator_version != "wf-worldgen-m7/1.0" {
            return Err("UNSUPPORTED_GENERATOR_VERSION".to_string());
        }
        if w.terrain_cells.len() != GRID_SIZE * GRID_SIZE {
            return Err("INCOMPLETE_TERRAIN_GRID".to_string());
        }
        if w.deposits.is_empty() || w.public_corridor_cells.is_empty() {
            return Err("EMPTY_WORLD_ENTITIES".to_string());
        }
        if w.start_pad_a == w.start_pad_b
            || w.start_pad_a.0 >= GRID_SIZE
            || w.start_pad_a.1 >= GRID_SIZE
            || w.start_pad_b.0 >= GRID_SIZE
            || w.start_pad_b.1 >= GRID_SIZE
        {
            return Err("CORRUPT_START_PAD".to_string());
        }
        for key in w.terrain_cells.keys() {
            let parts: Vec<&str> = key.split(',').collect();
            if parts.len() != 2 {
                return Err(format!("CORRUPT_TERRAIN_KEY:{key}"));
            }
            let x = parts[0].parse::<usize>().map_err(|_| format!("CORRUPT_TERRAIN_KEY:{key}"))?;
            let y = parts[1].parse::<usize>().map_err(|_| format!("CORRUPT_TERRAIN_KEY:{key}"))?;
            if x >= GRID_SIZE || y >= GRID_SIZE || *key != format!("{x},{y}") {
                return Err(format!("NON_CANONICAL_TERRAIN_KEY:{key}"));
            }
        }
        if !w.terrain_cells.get(&format!("{},{}", w.start_pad_a.0, w.start_pad_a.1)).map(|t| t.2).unwrap_or(false)
            || !w.terrain_cells.get(&format!("{},{}", w.start_pad_b.0, w.start_pad_b.1)).map(|t| t.2).unwrap_or(false)
        {
            return Err("NON_WALKABLE_START_PAD".to_string());
        }
        for &(cx, cy) in &w.public_corridor_cells {
            if cx >= GRID_SIZE || cy >= GRID_SIZE {
                return Err("CORRUPT_PUBLIC_CORRIDOR_CELL".to_string());
            }
        }
        for (ck, owner) in &w.claimed_cells {
            if owner.is_empty() {
                return Err("EMPTY_CLAIM_OWNER".to_string());
            }
            let parts: Vec<&str> = ck.split(',').collect();
            if parts.len() != 2 {
                return Err("CORRUPT_CLAIM_KEY".to_string());
            }
            let x = parts[0].parse::<usize>().map_err(|_| "CORRUPT_CLAIM_KEY".to_string())?;
            let y = parts[1].parse::<usize>().map_err(|_| "CORRUPT_CLAIM_KEY".to_string())?;
            if x >= GRID_SIZE
                || y >= GRID_SIZE
                || *ck != format!("{x},{y}")
                || w.public_corridor_cells.contains(&(x, y))
                || (x, y) == w.start_pad_a
                || (x, y) == w.start_pad_b
            {
                return Err("CORRUPT_CLAIM_CELL".to_string());
            }
        }
        let mut seen_deposit_cells = BTreeSet::new();
        for (id, d) in &w.deposits {
            if d.deposit_id != *id
                || d.resource_id.is_empty()
                || d.unit.is_empty()
                || d.max_capacity == 0
                || d.cell.0 >= GRID_SIZE
                || d.cell.1 >= GRID_SIZE
                || d.remaining > d.max_capacity
                || !seen_deposit_cells.insert(d.cell)
                || (d.public_corridor_protected && d.claimed_by.is_some())
                || d.claimed_by.as_deref() == Some("")
                || (w.public_corridor_cells.contains(&d.cell) && d.claimed_by.is_some())
            {
                return Err(format!("CORRUPT_DEPOSIT:{id}"));
            }
            let ckey = format!("{},{}", d.cell.0, d.cell.1);
            if d.public_corridor_protected && w.claimed_cells.contains_key(&ckey) {
                return Err(format!("CORRUPT_PROTECTED_CLAIM:{id}"));
            }
            if w.claimed_cells.get(&ckey) != d.claimed_by.as_ref() {
                return Err(format!("SPLIT_BRAIN_CLAIM_OWNERSHIP:{id}"));
            }
            let Some(&(cell_biome, _, walkable)) = w.terrain_cells.get(&ckey) else {
                return Err(format!("MISSING_DEPOSIT_TERRAIN:{id}"));
            };
            if !walkable || d.biome != cell_biome || !deposit_allowed_in_biome(&d.resource_id, d.biome) {
                return Err(format!("DEPOSIT_BIOME_MISMATCH:{id}"));
            }
        }
        for (k, ie) in &w.applied_requests {
            if k.is_empty() || ie.payload_fingerprint.is_empty() || ie.result_code.parse::<u64>().is_err() {
                return Err("CORRUPT_REQUEST_IN_SNAPSHOT".to_string());
            }
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_100_seeds_disjoint_biome_matched_load_order_and_seam_blending() {
        let fwd = [(0, 0), (1, 0), (0, 1), (1, 1)];
        let rev = [(1, 1), (0, 1), (1, 0), (0, 0)];
        for seed in 1000u64..1100u64 {
            let w1 = SeedWorld::generate_with_region_order(seed, DepositPolicy::Mixed, &fwd);
            let w2 = SeedWorld::generate_with_region_order(seed, DepositPolicy::Mixed, &rev);
            assert_eq!(w1.canonical_sha256(), w2.canonical_sha256());
            assert!(w1.max_seam_elevation_delta_mm() <= MAX_SEAM_ELEV_DELTA_MM);
            // All 16 deposits strictly disjoint & match terrain biome & canonical compatibility!
            let mut cells = BTreeSet::new();
            for d in w1.deposits.values() {
                assert!(cells.insert(d.cell), "deposit collision on seed {seed} at {:?}", d.cell);
                let (tb, _, walk) = w1.terrain_cells[&format!("{},{}", d.cell.0, d.cell.1)];
                assert!(walk);
                assert_eq!(d.biome, tb);
                assert!(deposit_allowed_in_biome(&d.resource_id, d.biome));
                assert!(w1.shortest_path_cells(w1.start_pad_a, d.cell, &BTreeSet::new()).is_some());
                assert!(w1.shortest_path_cells(w1.start_pad_b, d.cell, &BTreeSet::new()).is_some());
            }
            // All 8 alternate protected deposits reject claiming cleanly on BOTH shift=0 and shift=1!
            let mut w_claim = w1.clone();
            for d in w1.deposits.values().filter(|d| d.public_corridor_protected) {
                assert_eq!(w_claim.claim_cell("monopolist", d.cell).err().as_deref(), Some("PUBLIC_ALTERNATE_MONOPOLY_BLOCKED"));
            }
        }
    }

    #[test]
    fn test_mixed_regrowth_idempotency_migration_and_snapshot_tamper() {
        let mut w = SeedWorld::generate_with_region_order(1001, DepositPolicy::Mixed, &[(0, 0), (1, 0), (0, 1), (1, 1)]);
        // Claim primary sulfur & block overwrite by another player
        let sulfur_pri_id = "deposit.sulfur.1001.primary";
        let sulfur_pri_cell = w.deposits[sulfur_pri_id].cell;
        assert_eq!(w.claim_cell("", sulfur_pri_cell).err().as_deref(), Some("EMPTY_ACTOR"));
        assert!(w.claim_cell("alice", sulfur_pri_cell).is_ok());
        assert_eq!(w.claim_cell("bob", sulfur_pri_cell).err().as_deref(), Some("ALREADY_CLAIMED_BY_OTHER"));
        assert_eq!(w.harvest_deposit_idempotent("h1", "bob", sulfur_pri_id, 10).err().as_deref(), Some("UNAUTHORIZED_CLAIMED_DEPOSIT"));
        assert_eq!(w.harvest_deposit_idempotent("h1", "alice", sulfur_pri_id, 0).err().as_deref(), Some("ZERO_HARVEST_REQUEST"));
        assert_eq!(w.harvest_deposit_idempotent("h1", "alice", sulfur_pri_id, 180).ok(), Some(180));
        assert_eq!(w.harvest_deposit_idempotent("h1", "alice", sulfur_pri_id, 180).ok(), Some(180)); // idempotent replay!
        assert_eq!(w.deposits[sulfur_pri_id].remaining, 0);

        // Water & biomass bounded renewal while sulfur stays depleted
        let water_id = "deposit.water.1001.primary";
        let bio_id = "deposit.biomass.1001.primary";
        assert_eq!(w.harvest_deposit(water_id, 1000).ok(), Some(1000));
        assert_eq!(w.harvest_deposit(bio_id, 80).ok(), Some(80));
        w.advance_day_replenishment();
        assert_eq!(w.deposits[sulfur_pri_id].remaining, 0);
        assert!(w.deposits[water_id].remaining > 1400);
        assert!(w.deposits[bio_id].remaining > 80);

        // Save/reload on depleted world preserves exact state & hash
        let snap = w.save_snapshot().ok().unwrap_or_default();
        let w2 = SeedWorld::load_snapshot(&snap).ok().unwrap();
        assert_eq!(w.canonical_sha256(), w2.canonical_sha256());
        assert_eq!(w2.deposits[sulfur_pri_id].remaining, 0);

        // Snapshot tamper rejection tests: non-canonical key "01,02", empty grid, biome mismatch, claimed protected
        let bad_key = snap.replace("\"1,2\"", "\"01,02\"");
        assert!(SeedWorld::load_snapshot(&bad_key).is_err());
        let mut s_bi = w.clone();
        if let Some(d) = s_bi.deposits.get_mut(sulfur_pri_id) { d.biome = BiomeKind::Wetlands; }
        assert!(SeedWorld::load_snapshot(&s_bi.save_snapshot().ok().unwrap_or_default()).is_err());
        let mut s_prot = w.clone();
        if let Some(d) = s_prot.deposits.values_mut().find(|d| d.public_corridor_protected) { d.claimed_by = Some("cheater".into()); }
        assert!(SeedWorld::load_snapshot(&s_prot.save_snapshot().ok().unwrap_or_default()).is_err());

        // Split-brain & protected-alternate claimed_cells tamper rejection!
        let alt_cell = w.deposits["deposit.sulfur.1001.alternate"].cell;
        let mut s_prot_cell = w.clone();
        s_prot_cell.claimed_cells.insert(format!("{},{}", alt_cell.0, alt_cell.1), "cheater".into());
        assert!(SeedWorld::load_snapshot(&s_prot_cell.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_PROTECTED_CLAIM"));

        let mut s_split = w.clone();
        s_split.claimed_cells.remove(&format!("{},{}", sulfur_pri_cell.0, sulfur_pri_cell.1));
        assert!(SeedWorld::load_snapshot(&s_split.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("SPLIT_BRAIN_CLAIM_OWNERSHIP"));

        // Overflow-free max_seam_elevation_delta_mm on i32::MIN / i32::MAX (no debug panic, no release wrap!)
        let mut w_ext = w.clone();
        if let Some(t) = w_ext.terrain_cells.get_mut("3,7") { t.1 = i32::MIN; }
        if let Some(t) = w_ext.terrain_cells.get_mut("4,7") { t.1 = i32::MAX; }
        assert_eq!(w_ext.max_seam_elevation_delta_mm(), i32::MAX);

        // Safe shortest_path_cells on usize::MAX, out-of-bounds, and non-walkable start/goal!
        assert_eq!(w.shortest_path_cells((usize::MAX, 0), (1, 1), &BTreeSet::new()), None);
        assert_eq!(w.shortest_path_cells((99, 99), (99, 99), &BTreeSet::new()), None);
        let mut w_nw = w.clone();
        if let Some(t) = w_nw.terrain_cells.get_mut("6,6") { t.2 = false; }
        assert_eq!(w_nw.shortest_path_cells((6, 6), (6, 6), &BTreeSet::new()), None);
        assert_eq!(w_nw.shortest_path_cells((6, 6), (6, 7), &BTreeSet::new()), None);
        assert_eq!(w.claim_cell("alice", w.start_pad_a).err().as_deref(), Some("PUBLIC_CORRIDOR_UNCLAIMABLE"));

        // Habitat template migration & negative controls (RC-R-131 + RC-R-097)
        let t1 = m7_habitat_templates(1).ok().unwrap_or_default();
        let t2 = m7_habitat_templates(2).ok().unwrap_or_default();
        assert!(migrate_habitat_templates(&t1, &t2).is_ok());
        assert!(verify_no_universally_superior_biome(&t1).is_ok());
        let mut t2_unstable = t2.clone();
        t2_unstable.pop();
        assert_eq!(migrate_habitat_templates(&t1, &t2_unstable).err().as_deref(), Some("UNSTABLE_HABITAT_IDENTITY"));
        // Invalid hazard "hazard.fire" rejected!
        let mut t_bad_haz = t1[2].clone();
        t_bad_haz.allowed_hazards.push("hazard.fire".into());
        assert!(validate_habitat_template(&t_bad_haz).is_err());
        // Dominated biome rejected!
        let mut t_dom = t1.clone();
        t_dom[0].allowed_resources = canonical_resource_ids().iter().map(|s| s.to_string()).collect();
        assert!(verify_no_universally_superior_biome(&t_dom).is_err());
    }
}
