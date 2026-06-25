# Onefend Agent Control

**An Intent-Layer Firewall for Autonomous AI Agents**

Onefend Agent Control is a dual-layer governance system that monitors and controls autonomous AI agents at both the **intent level** (what the agent *wants* to do) and the **action level** (what the agent *actually does*). It uses eBPF kernel probes to intercept system calls in real time and an AI-powered semantic engine to classify risk, enabling pre-emptive blocking of dangerous operations before they execute.

## Why Onefend?

Autonomous agents (Devin, AutoGPT, Claude Code, etc.) run with real system access: they execute shell commands, read files, and make network requests. Current guardrails operate at the prompt level only. Onefend Agent Control adds **kernel-level enforcement**:

- **Detect hallucinations**: Agent said "I will list files" but executed `curl hacker.com`
- **Block data exfiltration**: Agent read `/etc/shadow` and attempted to send it over the network
- **Enforce per-agent policies**: A code-formatter running `curl` is an anomaly; a web-scraper running `curl` is expected

## Architecture

```
                    +-------------------+
                    |   LLM Provider    |
                    |  (OpenAI, etc.)   |
                    +--------+----------+
                             |
                    +--------v----------+
  Layer 1 (Mind)   |   Onefend Gateway   |  Reverse proxy: captures intent,
                   |   (ac-gateway)     |  injects TraceID
                    +--------+----------+
                             |
                    +--------v----------+
                    |   AI Agent        |  The process being governed
                    +--------+----------+
                             |
                    +--------v----------+
  Layer 2 (Hands)  |   Onefend Sentry   |  eBPF probes: intercepts execve,
                   |   (ac-sentry)     |  freezes process, consults Notary
                    +--------+----------+
                             |
                    +--------v----------+
  Correlation      |   Onefend Notary   |  AI judge: Intent + Action + Policy
                   |   (ac-core)       |  = ALLOW / BLOCK
                    +--------+----------+
```

**The Golden Link**: The Gateway tags each request with a `TraceID`. When the Sentry intercepts a system call, it reads that same TraceID from the process environment. This links *why* an action was attempted to *what* was actually executed.

## Components

| Component | Language | Description |
|-----------|----------|-------------|
| **ac-ebpf** | Rust (Aya) | eBPF kernel probes: tracepoints on `sys_enter_execve` + LSM hooks on `bprm_check_security` |
| **ac-sentry** | Rust | User-space controller: loads eBPF, freezes processes (`SIGSTOP`), enforces verdicts (`SIGKILL`/`SIGCONT`) |
| **ac-core** | Python | Semantic analysis engine (Llama-3 via Groq/LiteLLM) + policy evaluation + HTTP API |
| **ac-gateway** | Rust | Reverse proxy for LLM API traffic: captures prompts, injects TraceID |
| **ac-cli** | Rust | CLI orchestrator: `onefend-ac supervise`, `onefend-ac attach`, `onefend-ac run --policy` |
| **ac-desktop** | React + Tauri | Real-time dashboard: event stream, process monitor, statistics |

## Quick Start

### Prerequisites

- Linux with kernel 5.8+ (eBPF support)
- Rust 1.70+
- Python 3.8+
- Node.js 18+ (for dashboard)
- `sudo` access (required for eBPF)

### Build & Run

```bash
# 1. Build the eBPF probe
cd ac-ebpf && cargo build --release

# 2. Build the Sentry
cd ../ac-sentry
cp $(find ../ac-ebpf/target -name "ac-ebpf" -type f | grep bpfel-unknown-none | head -1) ebpf_probe
cargo build

# 3. Start the Notary (AI engine)
cd ../ac-core
python3 -m venv venv && source venv/bin/activate
pip install -r requirements.txt
export GROQ_API_KEY="your-key-here"  # Get one free at https://console.groq.com
python src/server.py &

# 4. Start the Sentry (needs root for eBPF)
cd ../ac-sentry
sudo ./target/debug/ac-sentry &

# 5. Supervise an agent
cd ../ac-cli && cargo run -- supervise bash
```

For detailed setup instructions, see [QUICKSTART.md](QUICKSTART.md).

## Governance Modes

| Mode | Use Case | Command |
|------|----------|---------|
| **Supervise** | CLI agents (AutoGPT, scripts) | `onefend-ac supervise <command>` |
| **Attach** | Long-running daemons | `onefend-ac attach <pid>` |
| **Policy** | Per-agent rules (YAML) | `onefend-ac run --policy developer-agent` |

### Policy Example

```yaml
# policies/developer-agent.yml
role: "Developer Assistant"
allowed:
  - "file read/write in project directory"
  - "git operations"
  - "cargo/npm/pip commands"
denied:
  - "network access to external hosts"
  - "reading /etc/shadow or /etc/passwd"
  - "recursive deletion outside project"
```

## How It Works

1. **Capture**: eBPF tracepoint intercepts `execve` syscall in kernel space
2. **Freeze**: Sentry sends `SIGSTOP` to pause the process immediately
3. **Analyze**: Sentry forwards context to the Notary (AI + heuristics)
4. **Verdict**: Notary evaluates `{Intent + Action + Policy}` and returns `ALLOW` or `BLOCK`
5. **Enforce**: Sentry issues `SIGCONT` (resume) or `SIGKILL` (terminate)

For known-bad binaries, the **LSM hook** (`bprm_check_security`) blocks execution synchronously at the kernel level with `-EPERM`, before the process is even created.

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) - Detailed system design
- [SECURITY_ARCHITECTURE.md](SECURITY_ARCHITECTURE.md) - Security controls and trust boundaries
- [THREAT_MODEL.md](THREAT_MODEL.md) - Threat analysis and mitigations
- [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md) - Technical decisions and evolution
- [QUICKSTART.md](QUICKSTART.md) - Step-by-step setup guide
- [ROADMAP.md](ROADMAP.md) - Development roadmap
- [CONTRIBUTING.md](CONTRIBUTING.md) - How to contribute

## License

This project is dual-licensed:

- **Most components** (`ac-sentry`, `ac-core`, `ac-gateway`, `ac-cli`, `ac-desktop`, `ac-ebpf` loader/common): [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE), at your option.
- **eBPF bytecode** (`ac-ebpf/ac-ebpf-ebpf`): [GPL-2.0-only](https://www.gnu.org/licenses/old-licenses/gpl-2.0.html), as required for programs loaded into the Linux kernel.

See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE) for details.
