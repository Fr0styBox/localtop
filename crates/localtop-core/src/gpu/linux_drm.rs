/// Parse VRAM usage in bytes from a Linux `/proc/<pid>/fdinfo/*` file.
///
/// Supports `drm-memory-vram` and `drm-resident-vram` (with optional numeric suffix,
/// e.g. `drm-resident-vram0`) in `B`, `KiB`/`KB`, `MiB`/`MB`, or `GiB`/`GB`.
/// When `drm-memory-vram` keys are present they are preferred to avoid double counting
/// with `drm-resident-vram`.
pub fn parse_fdinfo_vram_bytes(content: &str) -> Option<u64> {
    let mut memory_total: Option<u64> = None;
    let mut resident_total: Option<u64> = None;

    for line in content.lines() {
        let Some((raw_key, raw_val)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key.trim();
        if is_drm_vram_key(key, "drm-memory-vram") {
            if let Some(bytes) = parse_size_token(raw_val) {
                memory_total = Some(memory_total.unwrap_or(0).saturating_add(bytes));
            }
        } else if is_drm_vram_key(key, "drm-resident-vram") {
            if let Some(bytes) = parse_size_token(raw_val) {
                resident_total = Some(resident_total.unwrap_or(0).saturating_add(bytes));
            }
        }
    }

    memory_total.or(resident_total)
}

fn is_drm_vram_key(key: &str, prefix: &str) -> bool {
    let Some(suffix) = key.strip_prefix(prefix) else {
        return false;
    };
    suffix.is_empty() || suffix.bytes().all(|b| b.is_ascii_digit())
}

fn parse_size_token(raw_val: &str) -> Option<u64> {
    let mut parts = raw_val.split_whitespace();
    let num_str = parts.next()?;
    let value = num_str.parse::<u64>().ok()?;
    let unit = parts.next().unwrap_or("B");

    let multiplier: u64 = if unit.eq_ignore_ascii_case("B") {
        1
    } else if unit.eq_ignore_ascii_case("KiB") {
        1024
    } else if unit.eq_ignore_ascii_case("MiB") {
        1024 * 1024
    } else if unit.eq_ignore_ascii_case("GiB") {
        1024 * 1024 * 1024
    } else if unit.eq_ignore_ascii_case("KB") {
        1000
    } else if unit.eq_ignore_ascii_case("MB") {
        1000 * 1000
    } else if unit.eq_ignore_ascii_case("GB") {
        1000 * 1000 * 1000
    } else {
        return None;
    };

    Some(value.saturating_mul(multiplier))
}

#[cfg(target_os = "linux")]
pub fn collect_drm_fallback() -> (
    Vec<crate::model::GpuDeviceInfo>,
    Vec<crate::model::GpuProcessUsage>,
) {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::Path;

    use crate::model::{GpuDeviceInfo, GpuProcessUsage};

    fn read_u64_file(path: &Path) -> Option<u64> {
        fs::read_to_string(path).ok()?.trim().parse::<u64>().ok()
    }

    fn read_hwmon_temp_c(hwmon_dir: &Path) -> Option<u32> {
        let entries = fs::read_dir(hwmon_dir).ok()?;
        for entry in entries.flatten() {
            if let Some(millideg) = read_u64_file(&entry.path().join("temp1_input")) {
                return Some((millideg / 1000) as u32);
            }
        }
        None
    }

    let mut devices = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        let mut cards: Vec<_> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                if !name.starts_with("card") || name.contains('-') {
                    return None;
                }
                let rest = &name[4..];
                if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                Some((name, e.path()))
            })
            .collect();
        cards.sort_by(|a, b| a.0.cmp(&b.0));

        for (card_name, card_path) in cards {
            let dev_dir = card_path.join("device");
            if !dev_dir.exists() {
                continue;
            }
            let total_vram = read_u64_file(&dev_dir.join("mem_info_vram_total"));
            let used_vram = read_u64_file(&dev_dir.join("mem_info_vram_used"));
            let util_pct = read_u64_file(&dev_dir.join("gpu_busy_percent")).map(|v| v as u32);
            let temp_c = read_hwmon_temp_c(&dev_dir.join("hwmon"));

            // Skip cards without any VRAM or utilization telemetry.
            if total_vram.is_none() && used_vram.is_none() && util_pct.is_none() && temp_c.is_none()
            {
                continue;
            }

            let vendor = fs::read_to_string(dev_dir.join("vendor"))
                .ok()
                .map(|s| s.trim().to_ascii_lowercase());
            let product = fs::read_to_string(dev_dir.join("product_name"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            let name = product.unwrap_or_else(|| match vendor.as_deref() {
                Some("0x1002") => format!("AMD GPU ({card_name})"),
                Some("0x8086") => format!("Intel GPU ({card_name})"),
                Some("0x10de") => format!("NVIDIA GPU ({card_name})"),
                _ => format!("DRM GPU ({card_name})"),
            });

            devices.push(GpuDeviceInfo {
                name,
                backend: "linux-drm".to_string(),
                total_vram_bytes: total_vram,
                used_vram_bytes: used_vram,
                utilization_pct: util_pct,
                temperature_c: temp_c,
                honesty_note: None,
            });
        }
    }

    let mut per_pid: BTreeMap<u32, u64> = BTreeMap::new();
    if let Ok(proc_entries) = fs::read_dir("/proc") {
        for entry in proc_entries.flatten() {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let Ok(pid) = name.parse::<u32>() else {
                continue;
            };
            let fdinfo_dir = entry.path().join("fdinfo");
            let Ok(fds) = fs::read_dir(fdinfo_dir) else {
                continue;
            };

            let mut by_client: BTreeMap<String, u64> = BTreeMap::new();
            let mut anon_total = 0u64;
            for fd in fds.flatten() {
                let Ok(content) = fs::read_to_string(fd.path()) else {
                    continue;
                };
                let Some(bytes) = parse_fdinfo_vram_bytes(&content) else {
                    continue;
                };
                if let Some(client_id) = content.lines().find_map(|l| {
                    l.strip_prefix("drm-client-id:")
                        .map(|v| v.trim().to_string())
                }) {
                    let cur = by_client.entry(client_id).or_insert(0);
                    *cur = (*cur).max(bytes);
                } else {
                    anon_total = anon_total.saturating_add(bytes);
                }
            }

            let pid_total = by_client
                .values()
                .copied()
                .fold(anon_total, |acc, v| acc.saturating_add(v));
            if pid_total > 0 {
                per_pid.insert(pid, pid_total);
            }
        }
    }

    let per_process = per_pid
        .into_iter()
        .map(|(pid, bytes)| GpuProcessUsage {
            pid,
            dedicated_bytes: Some(bytes),
            shared_bytes: None,
            wddm_spill: false,
        })
        .collect();

    (devices, per_process)
}
