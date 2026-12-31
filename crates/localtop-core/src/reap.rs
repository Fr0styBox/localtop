use crate::model::{ProcessIdentity, ReapConfig, ReapOutcome, Snapshot};

pub fn plan_reap(_snapshot: &Snapshot, _config: &ReapConfig) -> ReapOutcome {
    ReapOutcome {
        dry_run: true,
        ..Default::default()
    }
}

pub fn execute_reap(snapshot: &Snapshot, config: &ReapConfig) -> ReapOutcome {
    plan_reap(snapshot, config)
}

pub fn terminate_tree_checked(
    _targets: &[ProcessIdentity],
    _excluded_names: &[String],
) -> ReapOutcome {
    ReapOutcome::default()
}
