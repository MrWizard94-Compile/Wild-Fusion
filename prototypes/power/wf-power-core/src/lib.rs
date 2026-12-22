pub mod allocator;
pub mod fuel;
pub mod graph;

pub use allocator::{
    allocate_component, compare_shedding_policies, run_topology_matrix, ComponentAllocation,
    NodeAllocation, PowerReason, SheddingComparisonReport, SheddingModeSummary, SheddingPolicy,
    TopologyMatrixReport,
};
pub use fuel::{
    run_fuel_matrix, FuelCaseSummary, FuelLedger, FuelMatrixReport, GeneratorState, JobProgress,
    COAL_ENERGY_MJ, COAL_RATED_POWER_W,
};
pub use graph::{PowerError, PowerGraph, PowerNode, PowerNodeKind, MAX_NODES_PER_COMPONENT};
