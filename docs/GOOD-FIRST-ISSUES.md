# Good First Issues

Twelve decoupled, well-scoped tasks suitable for new contributors. Every issue follows the repository rules: zero shellouts, no `tokio`, fail-closed safety, and cross-platform unit tests.

## 1. Gemini CLI adapter
- **Scope:** `crates/localtop-core/src/model.rs`, `classify.rs`, `crates/localtop-cli/src/output.rs`
- **Goal:** Detect Gemini CLI sessions and child MCP workers (process name + cmdline markers), add `AgentKind::GeminiCli`, and add classifier tests for live and orphaned trees.

## 2. Windsurf adapter
- **Scope:** `crates/localtop-core/src/classify.rs`
- **Goal:** Recognize Windsurf IDE agent processes and its MCP children while keeping the editor itself on the immutable exclusion list.

## 3. Kiro adapter
- **Scope:** `crates/localtop-core/src/classify.rs`
- **Goal:** Recognize Kiro agent sessions and MCP workers with fixture tests covering wrapper collapse (`cmd`/`sh` -> `npx` -> `node`).

## 4. LM Studio `/v1/models` runner probe
- **Scope:** `crates/localtop-core/src/gpu/`
- **Goal:** Add an optional synchronous `ureq` probe (150 ms timeout) against `http://127.0.0.1:1234/v1/models` and correlate loaded models to local LM Studio runner PIDs.

## 5. vLLM metrics probe
- **Scope:** `crates/localtop-core/src/gpu/`
- **Goal:** Parse Prometheus text metrics from local vLLM `/metrics` (150 ms timeout) for KV-cache utilization and running request counts without adding heavy dependencies.

## 6. `--wsl` bridge
- **Scope:** `crates/localtop-cli/src/cli.rs`, `crates/localtop-core/src/process/`
- **Goal:** Add an opt-in `--wsl` mode on Windows to correlate processes inside the default WSL2 distro alongside the aggregate `vmmemWSL` node.

## 7. Read-only MCP server mode
- **Scope:** New subcommand `localtop mcp --readonly`
- **Goal:** Expose snapshot JSON and `plan_reap` dry-run output over stdio as read-only MCP tools (never expose destructive termination tools).

## 8. Linux cgroup container namespace tagging
- **Scope:** `crates/localtop-core/src/process/linux.rs`
- **Goal:** Parse `/proc/<pid>/cgroup` to tag containerized processes (Docker/Podman/Kubernetes) with a pure parser tested on all platforms.

## 9. AMD/Intel `fdinfo` fixture suite
- **Scope:** `crates/localtop-core/src/gpu/linux_drm.rs`, tests
- **Goal:** Expand `parse_fdinfo_vram_bytes` test fixtures with real-world anonymized AMDGPU and Intel `i915`/`xe` `fdinfo` samples (`KiB`, `MiB`, `B`, multi-engine).

## 10. Homebrew formula template
- **Scope:** `packaging/homebrew/localtop.rb`
- **Goal:** Add a release-ready Homebrew formula template referencing `x86_64-apple-darwin` and `aarch64-apple-darwin` tarballs and SHA-256 checksums from `SHA256SUMS.txt`.

## 11. Winget manifest template
- **Scope:** `packaging/winget/`
- **Goal:** Add `version`, `defaultLocale`, and `installer` YAML templates for `x86_64-pc-windows-msvc` release ZIPs with portable `localtop.exe` command alias.

## 12. High-contrast / colorblind TUI theme
- **Scope:** `crates/localtop-cli/src/tui.rs`, `cli.rs`
- **Goal:** Add `--theme high-contrast` using colorblind-safe palettes and explicit text badges (`[EXPOSED]`, `[ORPHAN]`, `[PROTECTED]`) verified with `TestBackend`.
