# Onefend Agent Control: Project Status

**Last Updated:** 2026-02-25
**Current Phase:** Phase 2 (Agent Control Core Evolution)
**Current Sprint:** Sprint 3.5 (Dashboard Refactor: Command Center) [PLANNED]

## Active Objectives
1.  **Smart Agent Aliases**: Sticky names for known agent commands (e.g., "Bot Finanzas").
2.  **Fleet Overview**: A main dashboard showing all live agents, their policies, status, and active metrics.
3.  **Policy & Audit UIs**: In-browser editors for YAML policies and a dedicated viewer for historical JSONL audit reports.

## Recent Achievements (Sprints 1.9 - 3.2)
*   **[COMPLETED] Sprint 1.9 (The Eye)**: Robust eBPF Argument Capture.
*   **[COMPLETED] Sprint 2.0 (The Link)**: Fixed Race Condition via BTF.
*   **[COMPLETED] Sprint 2.1 (Deep Vis)**: Inheritance Cache for child processes.
*   **[COMPLETED] Sprint 2.2 (Active Defense)**: Active Blocking with `SIGSTOP`/`SIGKILL`.
*   **[COMPLETED] Sprint 2.3 (Real Brain)**: Connected Sentry to Groq/Llama-3 via `ac-core`.
*   **[COMPLETED] Sprint 3.0 (The Tower)**: Real-time Dashboard UI with WebSocket event streaming.
*   **[COMPLETED] Sprint 3.1 (Local Gateway)**: Dual-Layer Governance to correlate API Intents with Syscall Actions.
*   **[COMPLETED] Sprint 3.2 (Adaptive Defense)**: Pre-emptive LSM hook blocking with Tracepoint fallback.
*   **[COMPLETED] Sprint 3.3 (Per-Agent Policies)**: YAML policies, JSON session registry, XML prompt injection, `--policy` CLI flag.
*   **[COMPLETED] Sprint 3.4 (Observability)**: JSONL audit logs, per-session reports, CLI report display, Notary API endpoints.

---

## Sprint History

### Sprint 3.3: Per-Agent Policies & Context [COMPLETED - 2026-02-25]
**Goal:** Empower the Notary AI with role-specific context. Each agent operates under a policy that defines what it should and shouldn't do — the AI uses this to calibrate its verdicts.
- [x] **YAML Policy Files**: Created `policies/` directory with `developer`, `sysadmin`, `restricted`, and `datascience` policies.
- [x] **PolicyLoader Module**: Python class that loads, validates, caches, and formats policies as XML for prompt injection.
- [x] **JSON Session Registry**: Migrated from flat file (`/tmp/ac.watch`) to structured `/tmp/ac.registry.json` with per-session policy binding and automatic cleanup.
- [x] **CLI `--policy` Flag**: `onefend-ac run --policy developer -- python agent.py` binds a policy to the session.
- [x] **Sentry Registry Reader**: Sentry reads JSON registry to resolve PID → (session_id, policy), with legacy fallback.
- [x] **Policy Propagation**: Policy name flows CLI → Registry → Sentry → Notary API (`/analyze`) → LLM System Prompt.
- [x] **XML System Prompt**: Refactored to XML tags for token efficiency (~14% reduction) and prompt-injection resistance.
- [x] **New `/policies` Endpoint**: Lists all available policies via the Notary API.
- [x] **Flexible Schema**: Only `name` and `context` are required. `role`, `description`, and `rules` are optional.
- [x] **Custom Policy Support**: Users create their own `.yaml` files — template provided (`_template.yaml`).
- [x] **Verified E2E**: Llama-3 correctly gives WARN for `cat /etc/hostname` under `developer` policy (system file access is a red flag for devs).

### Sprint 3.2: Adaptive Defense (LSM Migration) [COMPLETED]
**Goal:** Provide Zero-Day immediate blocking by denying execution directly in the Kernel via LSM hooks.
- [x] **LSM Hook Integration**: Added `bprm_check_security` eBPF module to block flagged binaries.
- [x] **Tracepoint Fallback**: The Sentry degrades to reactive (SIGKILL) mode when BPF LSM is unsupported.
- [x] **Dual-Engine Model**: Tracepoints capture, analyze and write decisions to the Kernel BLOCKLIST, instantly pre-empting future matching executions via LSM.

### Sprint 3.1: The Local Gateway (Dual-Layer) [COMPLETED]
**Goal:** Implement Dual-Layer Governance to correlate API Intent (Prompts) with System Action (Syscalls).
- [x] **Rust Async Proxy:** Created `ac-gateway` to proxy and intercept OpenAI/Anthropic traffic.
- [x] **Intent Capture:** Extracted user prompts and sent them to `ac-core`'s `/intent` endpoint.
- [x] **CLI Wrapper:** Implemented `onefend-ac run` to inject `AC_TRACE_ID` and proxy URLs.
- [x] **Context Correlation:** Sentry upgraded to pass Trace ID to Notary, allowing cross-layer validation.

### Sprint 3.0: The Tower (UI/UX) [COMPLETED]
**Goal:** Provide real-time visibility into Onefend governance events.
- [x] **WebSocket Server:** Implemented in Sentry (`websocket_server.rs`) on port 9001.
- [x] **Event Broadcasting:** Sentry emits DETECTED, ALLOWED, BLOCKED events in real-time.
- [x] **React Dashboard:** Beautiful EventStream component with filtering and stats.
- [x] **Tabbed Interface:** Modern UI with Event Stream and Process Monitor tabs.
- [x] **Auto-Reconnect:** WebSocket automatically reconnects on connection loss.
- [x] **Event Deduplication:** Dashboard prevents duplicate events via ID-based filtering.
- [x] **Clean Command Parsing:** eBPF buffer initialization eliminates garbage from previous events.
- [x] **Argument Validation:** Sentry rejects numeric-only arguments (PIDs) to prevent contamination.

### Sprint 2.3: Real Intelligence (The Brain) [COMPLETED]
**Goal:** Replace Mock Notary with real LLM analysis using Groq/Llama 3.
- [x] **Semantic Analysis:** `ac-core` now uses `litellm` + `groq/llama-3.3-70b` to evaluate context.
- [x] **Latency Optimization:** Achieved sub-second verdicts using LPU inference.
- [x] **Hybrid Defense:** Implemented Fallback Heuristics (Regex) if LLM is offline.

### Sprint 2.2: The Notary Link (Active Defense) [COMPLETED]
**Goal:** Connect the Brain (Notary) to the Muscle (Sentry) and enforce decisions.
- [x] **Active Defense:** Implemented `SIGSTOP` (Freeze) -> Verdict -> `SIGCONT`/`SIGKILL` workflow.
- [x] **Fail-Open Strategy:** If Notary is unreachable, default to ALLOW to avoid breaking the system.
- [x] **Verification:** Verified `rm -rf /` block with `mock_moltbot.py`.

### Sprint 2.1: Deep Visibility (Inheritance) [COMPLETED]
**Goal:** Track grandchildren processes that spawned from a Session.
- [x] **Inheritance Cache:** Sentry remembers PIDs that belong to a session.
- [x] **Recursive Resolution:** When `ls` spawns from `sh` (which spawned from Agent), Sentry correctly links `ls` to the Agent's Session.

### Sprint 2.0: The Session Link (Race Condition Fix) [COMPLETED]
**Goal:** Eliminate Race Conditions for short-lived processes.
- [x] **Kernel Space Resolution:** Modified `ac-ebpf` to walk `task_struct` and find `real_parent` directly.
- [x] **Dynamic Offsets:** Implemented `bpftool` parsing in Sentry to resolve kernel offsets agnostically.

## Known Issues / Technical Debt
*   **Security**: IPC socket (`/tmp/onefend.sock`) permissions need hardening.
*   **Human-in-the-Loop**: Dashboard needs "Ask Permission" popup workflow for ambiguous commands.
*   **Desktop Notifications**: Native OS alerts for blocked actions not yet implemented.
*   **Registry Atomicity**: JSON registry writes are not locked — concurrent multi-agent writes could race (low risk for typical usage).

## Roadmap Snapshot
| Sprint | Name | Status |
| :--- | :--- | :--- |
| 1.9 | The Eye (eBPF) | ✅ Done |
| 2.0 | The Link (BTF) | ✅ Done |
| 2.1 | Deep Visibility | ✅ Done |
| 2.2 | Active Defense | ✅ Done |
| 2.3 | Real Brain (AI) | ✅ Done |
| 3.0 | The Tower (UI) | ✅ Done |
| 3.1 | Local Gateway | ✅ Done |
| 3.2 | Adaptive Defense| ✅ Done |
| 3.3 | Per-Agent Policies | ✅ Done |
| 3.4 | Observability | ✅ Done |
| 3.5 | Dashboard Refactor | 📋 Next |
