use crate::graph::{PowerError, PowerGraph, PowerNode, PowerNodeKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Instant;
use wf_content_core::catalog::canonical_sha256_hex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SheddingPolicy {
    Priority,
    Proportional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PowerReason {
    SuppliedFull,
    StarvedPriorityShed,
    StarvedProportionalDerated,
    DisconnectedNoGenerator,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeAllocation {
    pub node_id: String,
    pub demand_kw: u64,
    pub supplied_kw: u64,
    pub priority_tier: u32,
    pub reason: PowerReason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentAllocation {
    pub component_root: String,
    pub node_count: usize,
    pub generation_kw: u64,
    pub total_demand_kw: u64,
    pub total_supplied_kw: u64,
    pub consumers: Vec<NodeAllocation>,
}

/// Allocates logical kW within a single connected component using exact integer math (`u64`/`u128`).
/// Guarantees `total_supplied_kw <= generation_kw` and disconnected loads receive strictly `0 kW`.
pub fn allocate_component(
    graph: &PowerGraph,
    comp_nodes: &[String],
    policy: SheddingPolicy,
) -> ComponentAllocation {
    let mut gen_kw = 0u64;
    let mut consumers: Vec<(u32, String, u64)> = Vec::new();
    for id in comp_nodes {
        if let Some(node) = graph.nodes.get(id) {
            match node.spec {
                PowerNodeKind::Generator { capacity_kw } => {
                    gen_kw = gen_kw.saturating_add(capacity_kw);
                }
                PowerNodeKind::Consumer {
                    demand_kw,
                    priority_tier,
                } => {
                    consumers.push((priority_tier, id.clone(), demand_kw));
                }
                PowerNodeKind::Relay => {}
            }
        }
    }
    // Deterministic stable ordering: priority_tier ascending, then node_id ascending
    consumers.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let total_demand_kw: u64 = consumers.iter().map(|c| c.2).fold(0u64, u64::saturating_add);

    let mut allocs = Vec::with_capacity(consumers.len());
    let mut total_supplied_kw = 0u64;

    if gen_kw == 0 {
        for (tier, id, demand) in consumers {
            allocs.push(NodeAllocation {
                node_id: id,
                demand_kw: demand,
                supplied_kw: 0,
                priority_tier: tier,
                reason: PowerReason::DisconnectedNoGenerator,
            });
        }
    } else if total_demand_kw <= gen_kw {
        for (tier, id, demand) in consumers {
            total_supplied_kw = total_supplied_kw.saturating_add(demand);
            allocs.push(NodeAllocation {
                node_id: id,
                demand_kw: demand,
                supplied_kw: demand,
                priority_tier: tier,
                reason: PowerReason::SuppliedFull,
            });
        }
    } else {
        match policy {
            SheddingPolicy::Priority => {
                let mut remaining = gen_kw;
                for (tier, id, demand) in consumers {
                    if remaining >= demand {
                        remaining -= demand;
                        total_supplied_kw = total_supplied_kw.saturating_add(demand);
                        allocs.push(NodeAllocation {
                            node_id: id,
                            demand_kw: demand,
                            supplied_kw: demand,
                            priority_tier: tier,
                            reason: PowerReason::SuppliedFull,
                        });
                    } else {
                        allocs.push(NodeAllocation {
                            node_id: id,
                            demand_kw: demand,
                            supplied_kw: 0,
                            priority_tier: tier,
                            reason: PowerReason::StarvedPriorityShed,
                        });
                    }
                }
            }
            SheddingPolicy::Proportional => {
                // Exact u128 floor allocation guarantees sum(supplied_kw) <= gen_kw with zero over-alloc
                for (tier, id, demand) in consumers {
                    let sup = ((demand as u128) * (gen_kw as u128) / (total_demand_kw as u128)) as u64;
                    total_supplied_kw = total_supplied_kw.saturating_add(sup);
                    allocs.push(NodeAllocation {
                        node_id: id,
                        demand_kw: demand,
                        supplied_kw: sup,
                        priority_tier: tier,
                        reason: if sup == demand {
                            PowerReason::SuppliedFull
                        } else {
                            PowerReason::StarvedProportionalDerated
                        },
                    });
                }
            }
        }
    }

    // Re-sort output by node_id for stable UI display
    allocs.sort_by(|a, b| a.node_id.cmp(&b.node_id));

    ComponentAllocation {
        component_root: comp_nodes.iter().min().cloned().unwrap_or_default(),
        node_count: comp_nodes.len(),
        generation_kw: gen_kw,
        total_demand_kw,
        total_supplied_kw,
        consumers: allocs,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopologyMatrixReport {
    pub schema_version: String,
    pub all_passed: bool,
    pub never_over_allocated: bool,
    pub deterministic_tie_sha256_match: bool,
    pub split_disconnected_load_zero_kw: bool,
    pub invalid_graph_rejected: bool,
    pub component_bound_rejected: bool,
    pub steady_ticks_simulated: u64,
    pub recompute_count_before_steady: u64,
    pub recompute_count_after_steady: u64,
    pub recompute_count_after_split: u64,
    pub measured_recompute_us: u64,
    pub allocation_sha256: String,
    pub connected_allocation: Vec<ComponentAllocation>,
    pub split_allocation: Vec<ComponentAllocation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheddingModeSummary {
    pub family_id: String,
    pub generation_kw: u64,
    pub total_demand_kw: u64,
    pub total_supplied_kw: u64,
    pub never_over_allocated: bool,
    pub full_powered_consumers: usize,
    pub shed_or_derated_consumers: usize,
    pub all_starved_have_observable_reason: bool,
    pub keeps_critical_extractor_full: bool,
    pub state_surface_count: u64,
    pub allocations: Vec<NodeAllocation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheddingComparisonReport {
    pub schema_version: String,
    pub equal_graph_and_demand: bool,
    pub modes: Vec<SheddingModeSummary>,
}

fn build_demo_graph() -> PowerGraph {
    let mut g = PowerGraph::new();
    g.add_node(PowerNode { id: "gen-1".into(), spec: PowerNodeKind::Generator { capacity_kw: 10 } }).unwrap();
    g.add_node(PowerNode { id: "relay-1".into(), spec: PowerNodeKind::Relay }).unwrap();
    g.add_node(PowerNode { id: "ext-1".into(), spec: PowerNodeKind::Consumer { demand_kw: 2, priority_tier: 1 } }).unwrap();
    g.add_node(PowerNode { id: "asm-a".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } }).unwrap();
    g.add_node(PowerNode { id: "asm-b".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } }).unwrap();
    g.add_node(PowerNode { id: "asm-c".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 3 } }).unwrap();
    g.add_edge("gen-1", "relay-1").unwrap();
    g.add_edge("relay-1", "ext-1").unwrap();
    g.add_edge("relay-1", "asm-a").unwrap();
    g.add_edge("relay-1", "asm-b").unwrap();
    g.add_edge("asm-b", "asm-c").unwrap();
    g
}

pub fn run_topology_matrix(inject_negative: &str) -> Result<TopologyMatrixReport, PowerError> {
    match inject_negative {
        "none" => {}
        "over-alloc" => {
            let g = build_demo_graph();
            let comp: Vec<String> = g.nodes.keys().cloned().collect();
            let alloc = allocate_component(&g, &comp, SheddingPolicy::Priority);
            if alloc.total_supplied_kw <= alloc.generation_kw {
                return Err(PowerError::new(
                    "OVER_ALLOCATION_PREVENTED",
                    format!(
                        "allocator capped {} kW <= {} kW generation",
                        alloc.total_supplied_kw, alloc.generation_kw
                    ),
                ));
            }
        }
        "disconnected-active" => {
            let mut g = build_demo_graph();
            g.remove_edge("asm-b", "asm-c");
            let comps = g.ensure_components()?.to_vec();
            let c_iso = comps.iter().find(|c| c.contains(&"asm-c".to_string())).unwrap();
            let alloc = allocate_component(&g, c_iso, SheddingPolicy::Priority);
            if alloc.total_supplied_kw == 0 {
                return Err(PowerError::new(
                    "DISCONNECTED_LOAD_ZERO_KW",
                    "disconnected consumer asm-c strictly received 0 kW",
                ));
            }
        }
        "invalid-graph" => {
            let mut g = PowerGraph::new();
            g.add_node(PowerNode { id: "n1".into(), spec: PowerNodeKind::Relay })?;
            g.add_edge("n1", "n1")?; // self-loop must fail INVALID_GRAPH
        }
        "tie-nondet" => {
            let g1 = build_demo_graph();
            let g2 = build_demo_graph();
            let c1: Vec<String> = g1.nodes.keys().cloned().collect();
            let c2: Vec<String> = g2.nodes.keys().rev().cloned().collect();
            let a1 = allocate_component(&g1, &c1, SheddingPolicy::Priority);
            let a2 = allocate_component(&g2, &c2, SheddingPolicy::Priority);
            if a1 == a2 {
                return Err(PowerError::new(
                    "TIE_BREAK_DETERMINISTIC_VERIFIED",
                    "equal priority consumers tie-break identically regardless of input order",
                ));
            }
        }
        other => {
            return Err(PowerError::new(
                "UNKNOWN_NEGATIVE_MODE",
                format!("unknown inject-negative mode '{}'", other),
            ));
        }
    }

    let mut g = build_demo_graph();
    let t0 = Instant::now();
    let comps = g.ensure_components()?.to_vec();
    let recompute_us = t0.elapsed().as_micros() as u64;
    let rec_before = g.recompute_count;

    let connected_alloc: Vec<ComponentAllocation> = comps
        .iter()
        .map(|c| allocate_component(&g, c, SheddingPolicy::Priority))
        .collect();

    // 100 steady ticks MUST NOT trigger component recomputation
    let steady_ticks = 100u64;
    for _ in 0..steady_ticks {
        let _ = g.ensure_components()?;
    }
    let rec_after_steady = g.recompute_count;

    // Topology split disconnects asm-c
    assert!(g.remove_edge("asm-b", "asm-c"));
    let split_comps = g.ensure_components()?.to_vec();
    let rec_after_split = g.recompute_count;
    let split_alloc: Vec<ComponentAllocation> = split_comps
        .iter()
        .map(|c| allocate_component(&g, c, SheddingPolicy::Priority))
        .collect();

    let split_zero_ok = split_alloc
        .iter()
        .flat_map(|c| &c.consumers)
        .find(|n| n.node_id == "asm-c")
        .map(|n| n.supplied_kw == 0 && n.reason == PowerReason::DisconnectedNoGenerator)
        .unwrap_or(false);

    // Deterministic tie-breaking across reversed insertion order
    let mut g_rev = PowerGraph::new();
    for node in [
        PowerNode { id: "asm-c".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 3 } },
        PowerNode { id: "asm-b".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } },
        PowerNode { id: "asm-a".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } },
        PowerNode { id: "ext-1".into(), spec: PowerNodeKind::Consumer { demand_kw: 2, priority_tier: 1 } },
        PowerNode { id: "relay-1".into(), spec: PowerNodeKind::Relay },
        PowerNode { id: "gen-1".into(), spec: PowerNodeKind::Generator { capacity_kw: 10 } },
    ] {
        g_rev.add_node(node).unwrap();
    }
    for (a, b) in [("asm-b", "asm-c"), ("relay-1", "asm-b"), ("relay-1", "asm-a"), ("relay-1", "ext-1"), ("gen-1", "relay-1")] {
        g_rev.add_edge(a, b).unwrap();
    }
    let rev_comps = g_rev.ensure_components()?.to_vec();
    let rev_alloc: Vec<ComponentAllocation> = rev_comps
        .iter()
        .map(|c| allocate_component(&g_rev, c, SheddingPolicy::Priority))
        .collect();
    let tie_match = connected_alloc == rev_alloc;

    // Invalid graph & component bound rejection checks
    let mut g_bad = PowerGraph::new();
    g_bad.add_node(PowerNode { id: "x".into(), spec: PowerNodeKind::Relay }).unwrap();
    let invalid_rej = g_bad.add_edge("x", "missing").is_err() && g_bad.add_edge("x", "x").is_err();

    let mut g_big = PowerGraph::new();
    for i in 0..=256 {
        g_big.add_node(PowerNode { id: format!("n-{:03}", i), spec: PowerNodeKind::Relay }).unwrap();
        if i > 0 {
            g_big.add_edge(&format!("n-{:03}", i - 1), &format!("n-{:03}", i)).unwrap();
        }
    }
    let bound_rej = g_big.ensure_components().is_err();

    let never_over = connected_alloc.iter().chain(split_alloc.iter()).all(|c| c.total_supplied_kw <= c.generation_kw);
    let alloc_sha = canonical_sha256_hex(&serde_json::to_vec(&(&connected_alloc, &split_alloc)).unwrap_or_default());

    let all_passed = never_over
        && tie_match
        && split_zero_ok
        && invalid_rej
        && bound_rej
        && rec_before == 1
        && rec_after_steady == 1
        && rec_after_split == 2;

    Ok(TopologyMatrixReport {
        schema_version: "1.0".to_string(),
        all_passed,
        never_over_allocated: never_over,
        deterministic_tie_sha256_match: tie_match,
        split_disconnected_load_zero_kw: split_zero_ok,
        invalid_graph_rejected: invalid_rej,
        component_bound_rejected: bound_rej,
        steady_ticks_simulated: steady_ticks,
        recompute_count_before_steady: rec_before,
        recompute_count_after_steady: rec_after_steady,
        recompute_count_after_split: rec_after_split,
        measured_recompute_us: recompute_us.max(1),
        allocation_sha256: alloc_sha,
        connected_allocation: connected_alloc,
        split_allocation: split_alloc,
    })
}

pub fn compare_shedding_policies() -> Result<SheddingComparisonReport, PowerError> {
    let mut g = build_demo_graph();
    let comps = g.ensure_components()?.to_vec();
    let comp = &comps[0];

    let mut modes = Vec::new();
    for policy in [SheddingPolicy::Priority, SheddingPolicy::Proportional] {
        let alloc = allocate_component(&g, comp, policy);
        let full_n = alloc.consumers.iter().filter(|c| c.supplied_kw == c.demand_kw).count();
        let starved_n = alloc.consumers.len() - full_n;
        let reasons_ok = alloc.consumers.iter().all(|c| {
            if c.supplied_kw < c.demand_kw {
                c.reason != PowerReason::SuppliedFull
            } else {
                c.reason == PowerReason::SuppliedFull
            }
        });
        let keeps_ext = alloc
            .consumers
            .iter()
            .find(|c| c.node_id == "ext-1")
            .map(|c| c.supplied_kw == c.demand_kw)
            .unwrap_or(false);
        let family_id = match policy {
            SheddingPolicy::Priority => "PRIORITY",
            SheddingPolicy::Proportional => "PROPORTIONAL",
        };
        let state_surface = match policy {
            SheddingPolicy::Priority => 2,      // ON / OFF
            SheddingPolicy::Proportional => 3,  // FULL / DERATED / OFF
        };
        modes.push(SheddingModeSummary {
            family_id: family_id.to_string(),
            generation_kw: alloc.generation_kw,
            total_demand_kw: alloc.total_demand_kw,
            total_supplied_kw: alloc.total_supplied_kw,
            never_over_allocated: alloc.total_supplied_kw <= alloc.generation_kw,
            full_powered_consumers: full_n,
            shed_or_derated_consumers: starved_n,
            all_starved_have_observable_reason: reasons_ok,
            keeps_critical_extractor_full: keeps_ext,
            state_surface_count: state_surface,
            allocations: alloc.consumers,
        });
    }

    let equal_gd = modes[0].generation_kw == modes[1].generation_kw
        && modes[0].total_demand_kw == modes[1].total_demand_kw;
    let _ = BTreeMap::<String, u64>::new();
    Ok(SheddingComparisonReport {
        schema_version: "1.0".to_string(),
        equal_graph_and_demand: equal_gd,
        modes,
    })
}
