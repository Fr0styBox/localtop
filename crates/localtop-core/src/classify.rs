use crate::model::{GpuSnapshot, PortBinding, RawProcess, ReapConfig, Snapshot, SCHEMA_VERSION};

pub fn build_snapshot(
    _first: &[RawProcess],
    _second: &[RawProcess],
    _ports: &[PortBinding],
    gpu: &GpuSnapshot,
    _config: &ReapConfig,
) -> Snapshot {
    Snapshot {
        schema_version: SCHEMA_VERSION,
        timestamp_utc: String::new(),
        platform: std::env::consts::OS.to_string(),
        mock_mode: false,
        kpis: Default::default(),
        trees: Vec::new(),
        orphans: Vec::new(),
        protected: Vec::new(),
        ports: Vec::new(),
        gpu: gpu.clone(),
        warnings: Vec::new(),
    }
}
