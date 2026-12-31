pub mod linux_drm;
pub mod macos;
pub mod nvml;
pub mod ollama;
pub mod windows_pdh;

use crate::model::{GpuSnapshot, RawProcess};

/// Collect GPU device metrics, per-process VRAM usage, and Ollama runner status.
pub fn collect_gpu(processes: &[RawProcess], wddm_spill_threshold_bytes: u64) -> GpuSnapshot {
    #[cfg(target_os = "windows")]
    let (devices, per_process) = {
        let per_process =
            windows_pdh::collect_pdh_gpu_memory(wddm_spill_threshold_bytes).unwrap_or_default();
        let sample = nvml::collect_nvml(!per_process.is_empty());
        (sample.devices, per_process)
    };

    #[cfg(target_os = "linux")]
    let (devices, per_process) = {
        let _ = wddm_spill_threshold_bytes;
        let sample = nvml::collect_nvml(false);
        if sample.devices.is_empty() {
            linux_drm::collect_drm_fallback()
        } else {
            (sample.devices, sample.per_process)
        }
    };

    #[cfg(target_os = "macos")]
    let (devices, per_process) = {
        let _ = wddm_spill_threshold_bytes;
        (
            macos::collect_macos_gpu(),
            Vec::<crate::model::GpuProcessUsage>::new(),
        )
    };

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    let (devices, per_process) = {
        let _ = wddm_spill_threshold_bytes;
        (Vec::new(), Vec::new())
    };

    let (ollama_reachable, ollama_models) = ollama::collect_ollama(processes);
    let wddm_spill_count = per_process.iter().filter(|p| p.wddm_spill).count();
    let stuck_vram_count = ollama_models.iter().filter(|m| m.stuck_vram).count();

    GpuSnapshot {
        devices,
        per_process,
        ollama_reachable,
        ollama_models,
        wddm_spill_count,
        stuck_vram_count,
    }
}
