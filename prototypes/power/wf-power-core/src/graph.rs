use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const MAX_NODES_PER_COMPONENT: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerError {
    pub code: String,
    pub message: String,
}

impl PowerError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PowerNodeKind {
    Generator { capacity_kw: u64 },
    Consumer { demand_kw: u64, priority_tier: u32 },
    Relay,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerNode {
    pub id: String,
    pub spec: PowerNodeKind,
}

/// Undirected logical electrical graph (NO AC/voltage/waveform simulation per R-062/R-079).
/// Connected components are rebuilt strictly on topology/load mutations (`topology_rev`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerGraph {
    pub nodes: BTreeMap<String, PowerNode>,
    pub edges: BTreeSet<(String, String)>,
    pub topology_rev: u64,
    pub recompute_count: u64,
    pub cached_components: Vec<Vec<String>>,
    dirty: bool,
}

impl Default for PowerGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl PowerGraph {
    pub fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
            edges: BTreeSet::new(),
            topology_rev: 0,
            recompute_count: 0,
            cached_components: Vec::new(),
            dirty: true,
        }
    }

    fn canon_edge(a: &str, b: &str) -> (String, String) {
        if a <= b {
            (a.to_string(), b.to_string())
        } else {
            (b.to_string(), a.to_string())
        }
    }

    pub fn add_node(&mut self, node: PowerNode) -> Result<(), PowerError> {
        if node.id.trim().is_empty() {
            return Err(PowerError::new("INVALID_GRAPH", "node id cannot be empty"));
        }
        if self.nodes.contains_key(&node.id) {
            return Err(PowerError::new(
                "INVALID_GRAPH",
                format!("duplicate node id '{}'", node.id),
            ));
        }
        match node.spec {
            PowerNodeKind::Generator { capacity_kw } if capacity_kw == 0 => {
                return Err(PowerError::new(
                    "INVALID_GRAPH",
                    format!("generator '{}' capacity_kw must be > 0", node.id),
                ));
            }
            PowerNodeKind::Consumer { demand_kw, .. } if demand_kw == 0 => {
                return Err(PowerError::new(
                    "INVALID_GRAPH",
                    format!("consumer '{}' demand_kw must be > 0", node.id),
                ));
            }
            _ => {}
        }
        self.nodes.insert(node.id.clone(), node);
        self.topology_rev = self.topology_rev.saturating_add(1);
        self.dirty = true;
        Ok(())
    }

    pub fn add_edge(&mut self, a: &str, b: &str) -> Result<(), PowerError> {
        if a == b {
            return Err(PowerError::new(
                "INVALID_GRAPH",
                format!("self-loop edge on '{}' is forbidden", a),
            ));
        }
        if !self.nodes.contains_key(a) || !self.nodes.contains_key(b) {
            return Err(PowerError::new(
                "INVALID_GRAPH",
                format!("edge references unknown node ('{}', '{}')", a, b),
            ));
        }
        if self.edges.insert(Self::canon_edge(a, b)) {
            self.topology_rev = self.topology_rev.saturating_add(1);
            self.dirty = true;
        }
        Ok(())
    }

    pub fn remove_edge(&mut self, a: &str, b: &str) -> bool {
        let removed = self.edges.remove(&Self::canon_edge(a, b));
        if removed {
            self.topology_rev = self.topology_rev.saturating_add(1);
            self.dirty = true;
        }
        removed
    }

    /// Recomputes deterministic connected components ONLY when `dirty` is true.
    /// Steady ticks perform zero graph traversal (`recompute_count` stays constant).
    pub fn ensure_components(&mut self) -> Result<&[Vec<String>], PowerError> {
        if !self.dirty {
            return Ok(&self.cached_components);
        }
        let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for id in self.nodes.keys() {
            adj.insert(id.as_str(), Vec::new());
        }
        for (a, b) in &self.edges {
            adj.get_mut(a.as_str()).unwrap().push(b.as_str());
            adj.get_mut(b.as_str()).unwrap().push(a.as_str());
        }
        let mut visited: BTreeSet<&str> = BTreeSet::new();
        let mut components: Vec<Vec<String>> = Vec::new();
        for start in self.nodes.keys() {
            if visited.contains(start.as_str()) {
                continue;
            }
            let mut q = VecDeque::new();
            q.push_back(start.as_str());
            visited.insert(start.as_str());
            let mut comp = Vec::new();
            while let Some(cur) = q.pop_front() {
                comp.push(cur.to_string());
                for &nxt in adj.get(cur).unwrap() {
                    if visited.insert(nxt) {
                        q.push_back(nxt);
                    }
                }
            }
            if comp.len() > MAX_NODES_PER_COMPONENT {
                return Err(PowerError::new(
                    "COMPONENT_BOUND_EXCEEDED",
                    format!(
                        "connected component size {} exceeds bound {}",
                        comp.len(),
                        MAX_NODES_PER_COMPONENT
                    ),
                ));
            }
            comp.sort();
            components.push(comp);
        }
        components.sort_by(|a, b| a[0].cmp(&b[0]));
        self.cached_components = components;
        self.recompute_count = self.recompute_count.saturating_add(1);
        self.dirty = false;
        Ok(&self.cached_components)
    }
}
