pub mod classify;
pub mod gpu;
pub mod mock;
pub mod model;
pub mod net;
pub mod process;
pub mod reap;

pub use model::*;

/// Collect a live system snapshot using a double-snapshot stability check.
pub fn collect_snapshot(config: &ReapConfig) -> Snapshot {
    let first = process::collect_processes();
    if config.double_snapshot_delay_ms > 0 {
        std::thread::sleep(std::time::Duration::from_millis(
            config.double_snapshot_delay_ms,
        ));
    }
    let second = process::collect_processes();
    let ports = net::collect_ports();
    let gpu = gpu::collect_gpu(&second, config.wddm_spill_threshold_bytes);
    classify::build_snapshot(&first, &second, &ports, &gpu, config)
}

/// Return a deterministic mock snapshot for CI, demos, and non-GPU environments.
pub fn collect_mock_snapshot() -> Snapshot {
    mock::build_mock_snapshot()
}

/// Build a non-destructive reap plan from an existing snapshot.
pub fn plan_reap(snapshot: &Snapshot, config: &ReapConfig) -> ReapOutcome {
    reap::plan_reap(snapshot, config)
}

/// Execute a reap plan (dry-run when `config.apply == false`, anti-TOCTOU termination otherwise).
pub fn execute_reap(snapshot: &Snapshot, config: &ReapConfig) -> ReapOutcome {
    reap::execute_reap(snapshot, config)
}

/// Terminate a specific set of target process identities with anti-TOCTOU and exclusion checks.
pub fn terminate_tree_checked(
    targets: &[ProcessIdentity],
    excluded_names: &[String],
) -> ReapOutcome {
    reap::terminate_tree_checked(targets, excluded_names)
}
