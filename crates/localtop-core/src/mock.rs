use crate::model::{GpuSnapshot, KpiSummary, Snapshot, SCHEMA_VERSION};

pub fn build_mock_snapshot() -> Snapshot {
    Snapshot {
        schema_version: SCHEMA_VERSION,
        timestamp_utc: "2026-12-30T12:00:00Z".to_string(),
        platform: std::env::consts::OS.to_string(),
        mock_mode: true,
        kpis: KpiSummary::default(),
        trees: Vec::new(),
        orphans: Vec::new(),
        protected: Vec::new(),
        ports: Vec::new(),
        gpu: GpuSnapshot::default(),
        warnings: Vec::new(),
    }
}
