# Contributing to Onefend Agent Control

Thank you for your interest in contributing to Onefend Agent Control! This document provides guidelines and information for contributors.

## Getting Started

1. Fork the repository
2. Clone your fork locally
3. Follow the [QUICKSTART.md](QUICKSTART.md) to set up your development environment
4. Create a branch for your work: `git checkout -b feature/your-feature`

## Development Environment

### Requirements

- **Linux** with kernel 5.8+ (eBPF development requires a Linux host)
- **Rust** 1.70+ (stable toolchain)
- **Python** 3.8+ with `venv`
- **Node.js** 18+ (for dashboard work)
- `bpftool` (for eBPF offset resolution)

### Project Structure

```
ac-ebpf/       Kernel-space eBPF probes (Rust/Aya)
ac-sentry/     User-space event controller (Rust)
ac-core/       AI analysis engine + API server (Python)
ac-gateway/    HTTP reverse proxy (Rust)
ac-cli/        CLI orchestration tool (Rust)
ac-desktop/    Desktop dashboard (React + Tauri)
```

### Building

```bash
# Build all Rust components
cd ac-ebpf && cargo build --release
cd ../ac-sentry && cargo build
cd ../ac-gateway && cargo build
cd ../ac-cli && cargo build

# Set up Python environment
cd ../ac-core
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
```

## How to Contribute

### Reporting Bugs

Open an issue using the **Bug Report** template. Include:

- Linux kernel version (`uname -r`)
- Rust toolchain version (`rustc --version`)
- Steps to reproduce
- Expected vs actual behavior
- Relevant logs from Sentry/Notary

### Suggesting Features

Open an issue using the **Feature Request** template. Describe:

- The problem you're trying to solve
- Your proposed solution
- Alternative approaches you considered

### Submitting Code

1. **Check existing issues** to avoid duplicate work
2. **Open an issue first** for significant changes to discuss the approach
3. **Write clear commit messages** describing why, not just what
4. **Keep PRs focused** - one feature or fix per PR
5. **Test your changes** - especially eBPF code, which runs in kernel space

### Code Style

- **Rust**: Follow standard `rustfmt` formatting. Run `cargo fmt` before committing.
- **Python**: Follow PEP 8. Use type hints where practical.
- **TypeScript/React**: Use the existing component patterns in `ac-desktop`.

### Commit Messages

Use conventional commit format:

```
feat(sentry): add file access monitoring via eBPF
fix(core): handle timeout when Groq API is unreachable
docs: update quickstart for kernel 6.x
refactor(gateway): simplify TraceID injection logic
```

## Areas Where Help Is Needed

- **Testing**: Expanding test coverage across all components
- **Documentation**: Improving inline code documentation
- **eBPF probes**: Adding hooks for `connect`, `open`, `unlink` syscalls
- **Policy engine**: Expanding YAML policy schema and validation
- **Platform support**: Testing on different Linux distributions and kernel versions
- **Dashboard**: UI/UX improvements and new visualization features

## Architecture Notes

Before contributing to specific components, please read:

- [ARCHITECTURE.md](ARCHITECTURE.md) for the system design
- [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md) for technical decisions and their rationale

Key design principles:

- **Zero-Trust for AI Agents**: Every action must be verified against context
- **Kernel-level enforcement**: User-space guardrails are bypassable; eBPF is not
- **Fail-open by default**: If the Notary is offline, allow execution for stability
- **Privacy-first**: All analysis happens locally; no telemetry is sent externally

## License

By contributing, you agree that your contributions will be licensed under:

- **MIT OR Apache-2.0** for most components
- **GPL-2.0-only** for eBPF bytecode (`ac-ebpf/ac-ebpf-ebpf`)

## Questions?

Open a discussion or issue on GitHub. We're happy to help you get started.
