use crate::classify::{is_immutable_exclusion, normalize_exe_name};
use crate::model::{
    ProcessIdentity, ProtectedSummary, ProtectionReason, ReapCandidate, ReapConfig, ReapOutcome,
    Snapshot,
};
use crate::process;
use std::collections::{HashMap, HashSet};

/// Build a non-destructive reap plan from an existing snapshot.
/// Re-checks the immutable exclusion list and `config.min_age_secs`.
pub fn plan_reap(snapshot: &Snapshot, config: &ReapConfig) -> ReapOutcome {
    let mut outcome = ReapOutcome {
        dry_run: true,
        protected: snapshot.protected.clone(),
        ..Default::default()
    };

    for orphan in &snapshot.orphans {
        if let Some(reason) =
            is_immutable_exclusion(&orphan.display_name, Some(&orphan.cmdline_preview))
        {
            outcome.protected.push(ProtectedSummary {
                pid: orphan.pid,
                name: orphan.display_name.clone(),
                reason: ProtectionReason::ImmutableExclusion(reason),
                rss_bytes: orphan.rss_bytes,
                ports: orphan.ports.clone(),
            });
            continue;
        }

        if let Some(prot_reason) = &orphan.protection {
            outcome.protected.push(ProtectedSummary {
                pid: orphan.pid,
                name: orphan.display_name.clone(),
                reason: prot_reason.clone(),
                rss_bytes: orphan.rss_bytes,
                ports: orphan.ports.clone(),
            });
            continue;
        }

        if orphan.age_secs < config.min_age_secs {
            outcome.protected.push(ProtectedSummary {
                pid: orphan.pid,
                name: orphan.display_name.clone(),
                reason: ProtectionReason::BelowMinAge,
                rss_bytes: orphan.rss_bytes,
                ports: orphan.ports.clone(),
            });
            continue;
        }

        outcome.candidates.push(ReapCandidate {
            identity: ProcessIdentity {
                pid: orphan.pid,
                creation_time_raw: orphan.creation_time_raw,
            },
            display_name: orphan.display_name.clone(),
            agent: orphan.agent,
            rss_bytes: orphan.rss_bytes,
            swap_bytes: orphan.swap_bytes,
            age_secs: orphan.age_secs,
            evidence: orphan.evidence.clone(),
            wrapper_pids: orphan.wrapper_pids.clone(),
            ports: orphan.ports.clone(),
            cmdline_preview: orphan.cmdline_preview.clone(),
        });
    }

    outcome
}

/// Execute a reap plan. Returns a dry-run plan when `config.apply == false`.
/// When `config.apply == true`, re-verifies each target's `(pid, creation_time_raw)` identity
/// and immutable exclusion check immediately before termination (anti-TOCTOU).
pub fn execute_reap(snapshot: &Snapshot, config: &ReapConfig) -> ReapOutcome {
    let mut outcome = plan_reap(snapshot, config);
    if !config.apply {
        return outcome;
    }

    outcome.dry_run = false;

    for candidate in &outcome.candidates {
        if let Some(reason) =
            is_immutable_exclusion(&candidate.display_name, Some(&candidate.cmdline_preview))
        {
            outcome.protected.push(ProtectedSummary {
                pid: candidate.identity.pid,
                name: candidate.display_name.clone(),
                reason: ProtectionReason::ImmutableExclusion(reason),
                rss_bytes: candidate.rss_bytes,
                ports: candidate.ports.clone(),
            });
            continue;
        }

        match process::current_process_identity(candidate.identity.pid) {
            Some(current) if current.creation_time_raw == candidate.identity.creation_time_raw => {}
            _ => {
                outcome.skipped_toctou.push(candidate.identity);
                continue;
            }
        }

        match process::terminate_pid(candidate.identity.pid) {
            Ok(()) => {
                outcome.terminated.push(candidate.identity);
                outcome.reclaimed_bytes = outcome
                    .reclaimed_bytes
                    .saturating_add(candidate.rss_bytes)
                    .saturating_add(candidate.swap_bytes);

                // Clean up collapsed wrappers after the verified target is terminated (fail-closed).
                for &wpid in &candidate.wrapper_pids {
                    // Skip silently if the wrapper already exited when its child terminated.
                    let Some(wrapper_before) = process::current_process_identity(wpid) else {
                        continue;
                    };
                    let live_wrapper = process::collect_processes()
                        .into_iter()
                        .find(|p| p.pid == wpid);
                    let Some(proc_info) = live_wrapper else {
                        continue;
                    };
                    if proc_info.creation_time_raw != wrapper_before.creation_time_raw {
                        outcome.skipped_toctou.push(wrapper_before);
                        continue;
                    }
                    if is_immutable_exclusion(&proc_info.name, proc_info.cmdline.as_deref())
                        .is_some()
                    {
                        continue;
                    }
                    let norm_wrapper = normalize_exe_name(&proc_info.name);
                    let is_known_wrapper = matches!(
                        norm_wrapper.as_str(),
                        "cmd"
                            | "conhost"
                            | "npx"
                            | "npm"
                            | "uv"
                            | "uvx"
                            | "sh"
                            | "bash"
                            | "pwsh"
                            | "powershell"
                    );
                    if !is_known_wrapper {
                        outcome.skipped_toctou.push(wrapper_before);
                        continue;
                    }
                    if let Err(err) = process::terminate_pid(wpid) {
                        outcome.errors.push(format!("wrapper PID {wpid}: {err}"));
                    }
                }
            }
            Err(err) => {
                outcome.errors.push(format!(
                    "PID {} ({}): {err}",
                    candidate.identity.pid, candidate.display_name
                ));
            }
        }
    }

    outcome
}

/// Terminate an explicit set of target process identities with anti-TOCTOU verification,
/// immutable exclusion enforcement, and caller-supplied extra excluded names (used by TUI `[x]`).
pub fn terminate_tree_checked(
    targets: &[ProcessIdentity],
    excluded_names: &[String],
) -> ReapOutcome {
    let mut outcome = ReapOutcome {
        dry_run: false,
        ..Default::default()
    };

    let extra_excluded: HashSet<String> = excluded_names
        .iter()
        .map(|s| normalize_exe_name(s))
        .collect();

    let live_map: HashMap<u32, _> = process::collect_processes()
        .into_iter()
        .map(|p| (p.pid, p))
        .collect();

    for &target in targets {
        // Always re-query OS identity immediately before any action (anti-TOCTOU).
        let Some(current) = process::current_process_identity(target.pid) else {
            outcome.skipped_toctou.push(target);
            continue;
        };
        if current.creation_time_raw != target.creation_time_raw {
            outcome.skipped_toctou.push(target);
            continue;
        }

        let live_info = live_map.get(&target.pid);
        let name = live_info
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("pid-{}", target.pid));
        let cmdline = live_info.and_then(|p| p.cmdline.as_deref());
        let bytes = live_info
            .map(|p| p.rss_bytes.saturating_add(p.swap_bytes))
            .unwrap_or(0);

        if let Some(reason) = is_immutable_exclusion(&name, cmdline) {
            outcome.protected.push(ProtectedSummary {
                pid: target.pid,
                name,
                reason: ProtectionReason::ImmutableExclusion(reason),
                rss_bytes: live_info.map(|p| p.rss_bytes).unwrap_or(0),
                ports: Vec::new(),
            });
            continue;
        }

        let norm_name = normalize_exe_name(&name);
        if extra_excluded.contains(&norm_name) {
            outcome.protected.push(ProtectedSummary {
                pid: target.pid,
                name,
                reason: ProtectionReason::ImmutableExclusion("user_exclusion".to_string()),
                rss_bytes: live_info.map(|p| p.rss_bytes).unwrap_or(0),
                ports: Vec::new(),
            });
            continue;
        }

        // Second anti-TOCTOU gate directly before TerminateProcess/kill.
        let Some(recheck) = process::current_process_identity(target.pid) else {
            outcome.skipped_toctou.push(target);
            continue;
        };
        if recheck.creation_time_raw != target.creation_time_raw {
            outcome.skipped_toctou.push(target);
            continue;
        }

        match process::terminate_pid(target.pid) {
            Ok(()) => {
                outcome.terminated.push(target);
                outcome.reclaimed_bytes = outcome.reclaimed_bytes.saturating_add(bytes);
            }
            Err(err) => {
                outcome
                    .errors
                    .push(format!("PID {} ({name}): {err}", target.pid));
            }
        }
    }

    outcome
}
