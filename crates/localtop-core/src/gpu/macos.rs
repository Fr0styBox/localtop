use crate::model::GpuDeviceInfo;

/// Honesty notice displayed on macOS unified memory GPUs where per-process VRAM
/// cannot be read without elevated privileges.
pub const MACOS_VRAM_HONESTY_NOTE: &str =
    "macOS unified memory does not expose per-process VRAM without root; showing '—' instead of 0 MB.";

/// Build an honest `GpuDeviceInfo` for Apple Silicon / macOS unified memory.
///
/// Always keeps `total_vram_bytes` and `used_vram_bytes` as `None` (never `Some(0)`).
pub fn apple_silicon_device_info(name: &str) -> GpuDeviceInfo {
    GpuDeviceInfo {
        name: name.to_string(),
        backend: "metal-unified".to_string(),
        total_vram_bytes: None,
        used_vram_bytes: None,
        utilization_pct: None,
        temperature_c: None,
        honesty_note: Some(MACOS_VRAM_HONESTY_NOTE.to_string()),
    }
}

#[cfg(target_os = "macos")]
pub fn collect_macos_gpu() -> Vec<GpuDeviceInfo> {
    let label = if cfg!(target_arch = "aarch64") {
        "Apple Silicon GPU (Unified Memory)"
    } else {
        "macOS GPU"
    };
    vec![apple_silicon_device_info(label)]
}
