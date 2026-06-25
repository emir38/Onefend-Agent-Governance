# Changelog

All notable changes to Onefend Agent Control are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- Open-source release preparation (LICENSE, CONTRIBUTING, SECURITY, CODE_OF_CONDUCT)
- GitHub Actions CI pipeline (Rust check/clippy/fmt, Python lint, license headers)
- Issue and PR templates

## [0.3.5] - 2026-02-25

### Added
- Command Center backend: Policy CRUD API, Audit history API, Agent aliases API, Settings API
- Per-agent policy system with YAML definitions (`onefend run --policy <name>`)
- Policy-aware AI analysis with XML prompt injection
- Session audit reports with automatic persistence to disk
- Heuristic fallback with policy deny-rule matching

## [0.3.4] - 2026-02-25

### Added
- Session lifecycle management (`/session/{id}/report`, `/session/{id}/close`)
- CLI orchestration with `supervise`, `attach`, and `run` commands
- Automatic alias resolution for known agent commands

## [0.3.3] - 2026-02-25

### Added
- Per-agent context and policies via YAML configuration
- PolicyLoader with directory auto-discovery and caching
- XML-formatted prompt injection for policy context
- 4 built-in policies: developer, sysadmin, datascience, restricted

## [0.3.2] - 2026-02-24

### Added
- BPF LSM hooks (`bprm_check_security`) for pre-emptive binary blocking
- BLOCKLIST BPF map for synchronous kernel-level denial
- Dual-engine defense: reactive (tracepoint) + pre-emptive (LSM)

### Fixed
- eBPF `linux_binprm.filename` offset resolution for kernel 6.17
- LSM key null terminator handling

## [0.3.1] - 2026-02-24

### Added
- Dual-Layer Gateway (ac-gateway) reverse proxy
- TraceID injection linking API intent to system actions
- Intent-action correlation in the Notary engine

## [0.3.0] - 2026-02-24

### Added
- Real-time WebSocket dashboard (React + Tauri)
- Event stream with filtering (Detected/Allowed/Blocked)
- Process monitor with watch/unwatch capability

### Fixed
- Dashboard event duplication (added ID-based deduplication)
- Command parsing contamination from uninitialized eBPF `PerCpuArray` buffers
- Numeric PID arguments leaking into command strings

## [0.2.1] - 2026-02-05

### Added
- Inheritance cache for deep process tree visibility
- Recursive PPID resolution through shell script chains

## [0.2.0] - 2026-02-05

### Added
- BTF-based kernel offset resolution for portable eBPF
- Kernel-space PPID resolution via `task_struct` walking
- Active defense: SIGSTOP/SIGKILL enforcement loop

### Fixed
- Race condition with short-lived processes disappearing before `/proc` reads

## [0.1.9] - 2026-02-05

### Added
- Argument capture via per-CPU array maps (up to 512 bytes)
- Semantic analysis engine (Notary) with Groq/Llama-3

## [0.1.8] - 2026-02-05

### Changed
- Pivoted from Netlink (`cn_proc`) to eBPF tracepoints for synchronous interception

## [0.1.0] - 2026-02-05

### Added
- Initial project structure
- eBPF tracepoint hook on `sys_enter_execve`
- Basic process monitoring and event capture
