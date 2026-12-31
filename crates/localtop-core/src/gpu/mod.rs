use crate::model::{GpuSnapshot, RawProcess};

pub fn collect_gpu(_processes: &[RawProcess], _wddm_spill_threshold_bytes: u64) -> GpuSnapshot {
    GpuSnapshot::default()
}
