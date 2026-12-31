# Contributing to `localtop`

Thank you for contributing to `localtop`!

## Workspace Layout

```text
crates/
  localtop-core/
    src/
      model.rs      # Shared snapshot, KPI, GPU, and reap schema (v1)
      process/      # Platform collectors (Windows, Linux /proc, macOS sysinfo)
      net.rs        # Listening port collector (zero shellouts)
      gpu/          # Windows PDH, NVML, Linux DRM fdinfo, macOS honest '—', Ollama probe
      classify.rs   # Agent discovery, wrapper collapse, inverted ownership, 3-state classifier
      reap.rs       # Dry-run planner & anti-TOCTOU terminator
      mock.rs       # Deterministic OPSEC-clean mock snapshot
  localtop-cli/
    src/
      cli.rs        # clap argument parser
      output.rs     # Formatting helpers & Markdown/text reports
      tui.rs        # ratatui/crossterm interactive dashboard & TestBackend tests
      main.rs       # Binary entrypoint
```

## Non-Negotiable Architecture & Safety Rules

1. **Fail-closed by default:** When in doubt (`vm_read_denied`, missing signature, young process, ambiguous parent), protect the process.
2. **Zero shellouts:** Never spawn `lsof`, `netstat`, `wmic`, `ps`, `nvidia-smi`, `rocm-smi`, or `powermetrics`.
3. **No `tokio`:** Keep the binary small (`< 5 MB` stripped release build) and synchronous.
4. **Honest unavailable metrics:** Render `—` for unavailable data (such as macOS unified-memory VRAM), never `0 MB`.
5. **No secrets in snapshots:** Never read or emit environment variable values; known marker key names only.
6. **OPSEC & UTF-8:** Use generic paths (`C:\Users\dev`, `/home/dev`) in tests and fixtures, and UTF-8 without BOM.

## Local Verification

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -- --mock --once
cargo run -- --mock --json
```

## Platform Test Expectations

- **Pure parsers** (Linux `/proc`, Windows PDH instance strings, DRM `fdinfo`, macOS honesty shape) must live outside platform-only `#[cfg(...)]` blocks so they compile and run on every OS.
- **TUI changes** must pass `TestBackend` tests at both `80x24` and `120x35` across all modal states.
- **Classifier changes** must include regression tests verifying zero false positives on editors, browsers, databases, Docker, Ollama, and `vm_read_denied` processes.
- **CLI changes** must preserve `dry-run` as the default for `reap` and keep `--dry-run` winning over `--apply` when both are supplied.

## Pull Requests

- Keep PRs focused and small.
- Describe the problem, platform tested, and include `localtop --mock --once` output if changing formatting or UI.
- Pick a starter task from [docs/GOOD-FIRST-ISSUES.md](docs/GOOD-FIRST-ISSUES.md) if you are new to the repository.
