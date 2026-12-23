pub mod placement;
pub mod soak;
pub mod workloads;

pub use placement::{run_placement_comparison, D17PlacementComparisonReport, PlacementMode};
pub use soak::{run_paced_soak, Pot06SoakReport, SoakRunResult};
pub use workloads::{run_workload_matrix, Pot06WorkloadMatrixReport, WorkloadProfile};

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn matrix_and_placement_and_mini_soak_work() {
        let dir = std::env::temp_dir().join(format!("wf-perf-ut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let mat = run_workload_matrix(&dir.join("mat"), 10).unwrap();
        assert_eq!(mat.cells.len(), 15);
        assert_eq!(mat.total_critical_txs_dropped, 0);
        assert!(!mat.host_env.hardware_gpu_verified);

        let plc = run_placement_comparison(60);
        assert_eq!(plc.results.len(), 3);
        assert!(plc.all_undo_exact);

        let soak = run_paced_soak(&dir.join("soak"), 100, 1, 1, 1).unwrap();
        assert_eq!(soak.runs.len(), 1);
        assert_eq!(soak.runs[0].ticks_executed, 30);
        assert_eq!(soak.total_critical_txs_dropped, 0);
        assert!(soak.runs[0].elapsed_s >= 0.99);

        let _ = fs::remove_dir_all(&dir);
    }
}
