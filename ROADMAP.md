# Onefend Agent Control: Master Roadmap

A phased strategic plan to build the Intent-Layer Governance Ecosystem.

---

## Phase 1: Agent Control Personal (Foundation)
**Goal**: The "Ironclad" Bodyguard. Deep system integration via eBPF to intercept autonomous agents.
**Tech**: Rust (Aya/eBPF) + Python (Notary) + React (UI).

### Sprint 1.1 - 1.7: Prototyping [COMPLETED]
*Rationale: Proving the concept with IPC, TTY Interception, and Semantic Analysis.*
- [x] **Sidecar Pattern**: Rust Sentry + Python Core.
- [x] **Semantic Notary**: AI Analysis of Intent.

### Sprint 1.8: The eBPF Pivot [COMPLETED]
*Rationale: Needed a robust, uncrashable kernel probe.*
- [x] **eBPF Tracepoint**: `sys_enter_execve`.
- [x] **CO-RE Portability**: Linux Kernel agnostic.

### Sprint 1.9: Targeted Governance [COMPLETED]
*Rationale: Supervise specific agent sessions, not the whole machine.*
- [x] **Argument Capture**: Heap-based slotted array for long commands.
- [x] **Filtered Supervision**: Only target PIDs of interest.

### Sprint 2.0: The Session Link [COMPLETED]
*Rationale: Fix Race Condition for short-lived processes (`ls`).*
- [x] **Kernel Offset Resolution**: BTF-based dynamic parsing (`bpftool`).
- [x] **PPID Capture**: Kernel-space parent tracking.

### Sprint 2.1: Deep Visibility [COMPLETED]
*Rationale: Track grandchildren processes (Inheritance).*
- [x] **Inheritance Cache**: User-space LRU tracking of process lineage.

### Sprint 2.2: Active Defense (The Shield) [COMPLETED]
*Rationale: Detect & Destroy. Monitoring is not enough.*
- [x] **Process Freezing**: `SIGSTOP` immediately upon detection.
- [x] **Kill Switch**: `SIGKILL` enforcement for blocked actions.

### Sprint 2.3: Real Intelligence (The Brain) [COMPLETED]
*Rationale: Connect real AI logic.*
- [x] **Groq/Llama-3 Integration**: Semantic Analysis in <500ms.
- [x] **Hybrid Heuristics**: Fallback regex for offline protection.

---

## Phase 2: Agent Control Core Evolution (Product Hardening)
**Goal**: Integrate the full "Dual-Layer" engine to minimize false positives and prepare for deployment.

### Sprint 3.0: The Tower (UI / UX) [COMPLETED - 2026-02-06]
*Rationale: Users need visibility and control.*
- [x] **Dashboard UI**: React frontend visualizing events in real-time.
- [x] **Event Deduplication**: Prevents duplicate events in the UI.
- [x] **Clean Command Capture**: eBPF buffer initialization for garbage-free commands.
- [ ] **Human-in-the-Loop**: "Ask Permission" popup workflow for ambiguous commands.
- [ ] **Desktop Notification**: Native alerts for blocks.

### Sprint 3.1: The Local Gateway (Dual-Layer) [COMPLETED]
*Rationale: Bringing "Intent Awareness" to Personal Edition. Essential for accuracy.*
- [x] **Rust Async Proxy**: Lightweight Localhost Proxy for OpenAI/Anthropic traffic.
- [x] **Trace ID Injection**: Proxy injects `AC_TRACE_ID` into the local agent process.
- [x] **Context Correlation**: Sentry reads the ID and matches Syscall Action with API Intent.

### Sprint 3.2: Adaptive Defense (LSM Migration) [COMPLETED]
*Rationale: Moving to "Pre-emptive" blocking for maximum security.*
- [x] **Pre-emptive Blocking**: Migrated to `bpf_lsm_bprm_check_security` hook.
- [x] **Adaptive Fallback**: Graceful degradation to Tracepoints if LSM is unavailable.
- [x] **Dual-Engine Architecture**: Operates Reactively (Tracepoint + SIGKILL) and Pre-emptively (LSM + BLOCKLIST) simultaneously.

### Sprint 3.3: Per-Agent Policies & Context [COMPLETED - 2026-02-25]
*Rationale: Autonomous agents have different roles. The AI needs context to know what is allowed for each specific agent.*
- [x] **Policy Definitions**: YAML-based config files defining allowed/denied actions per agent role.
- [x] **JSON Session Registry**: Migrated from flat file to structured `/tmp/ac.registry.json` with policy binding.
- [x] **Context Injection**: Policy XML block injected into the LLM System Prompt at analysis time.
- [x] **CLI Support**: `onefend-ac run --policy <name>` binds an agent session to a specific policy.
- [x] **Token-Optimized Prompts**: Refactored system prompt to XML format for efficiency and prompt-injection resistance.
- [x] **Custom Policies**: Users can create their own YAML policies with just `name` + `context`.

### Sprint 3.4: Observability & Audit Trail [COMPLETED - 2026-02-25]
*Rationale: Need structured logging, metrics, and audit trails for governance compliance.*
- [x] **JSONL Audit Log**: Every verdict written to `~/.onefend/audit/ac_audit.jsonl` with full context.
- [x] **Session Reports**: Per-session JSON reports with command counts, violations, and LLM explanations.
- [x] **CLI Report Display**: `ac-cli` prints a formatted audit summary when the agent exits.
- [x] **Notary API Endpoints**: `GET /session/{id}/report` (live) and `POST /session/{id}/close` (final).

### Sprint 3.5: Dashboard Refactor (Command Center) [PLANNED]
*Rationale: Transform the UI from a terminal visualizer into a full fleet governance platform.*
- [ ] **Smart Agent Aliases**: `onefend-ac run --name "Bot Finanzas"` with sticky memory for future command executions.
- [ ] **Fleet Overview**: Main screen showing active agents, status (🟢 Running, 🛑 Killed), and live metrics (Allow/Warn/Block).
- [ ] **Policy Manager UI**: In-browser editor to create and modify YAML policies without touching the terminal.
- [ ] **Audit History Viewer**: Dedicated tab to explore past sessions, view JSONL reports, and analyze the AI's "Why" for blocks.
- [ ] **Settings Tab**: UI to configure global settings (e.g., `GROQ_API_KEY`).

---

## Phase 3: Agent Control Cloud & Enterprise
**Goal**: Validating AI at scale using the same Core Engine.

### Sprint 4.0: Container & Cloud
*Rationale: Agents run in Docker/K8s.*
- [ ] **K8s Sidecar**: Package the Gateway+Sentry as a Pod Sidecar.
- [ ] **Centralized Logs**: Ship events to a remote SIEM/Dashboard.

### Sprint 4.1: Enterprise Protocols
- [ ] **mTLS Support**: Secure communication.
- [ ] **Redis Backend**: Distributed state for multi-node deployments.

---

## Success Criteria (MVP)
1.  **Block Rate**: 100% of defined "Critical Risks" (rm -rf /) blocked.
2.  **Accuracy (New)**: Zero false positives on "Contextually Valid" destructive actions (e.g., `rm` allowed if user asked to clean).
3.  **Latency**: < 500ms total overhead per command.
4.  **Stability**: Zero Kernel Panics.
