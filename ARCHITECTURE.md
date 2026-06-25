# Onefend Agent Control: Intent-Layer Governance for the Agentic Era

## 1. The Core Philosophy: "Dual-Layer Governance"
Modern Autonomous Agents operate on two planes of existence. Securing only one leaves you blind. Onefend Agent Control unifies them.

### Layer 1: The Mind (API / Intent)
*   **What it sees:** "Thoughts", prompts, plans, and instructions.
*   **Component:** **Onefend Gateway** (Reverse Proxy).
*   **Role:** Capture intent (*"I want to process payroll"*) and sanitize outputs (*PII Redaction*).

### Layer 2: The Hands (System / Action)
*   **What it sees:** Syscalls, process creation, file access, network sockets.
*   **Component:** **Onefend Sentry** (eBPF Kernel Probe).
*   **Role:** Enforce strict boundaries (*"Prevent `rm -rf`"*).

### The "Golden Link" (Correlation)
Onefend Agent Control couples these layers using **Context Injection**.
*   When the Gateway processes a thought, it tags the agent with a `TraceID`.
*   When the Sentry sees an action, it reads the `TraceID`.
*   **Result:** We know *why* a file was deleted. We detect *Hallucinations* (Intent != Action).

---

## 2. Product Ecosystem (The Onefend Suite)

39: ### A. Onefend Personal (B2C - "The Bodyguard")
40: *   **Target**: Devs running agents locally (Devin, AutoGPT).
41: *   **Format**: Desktop App (Tauri) + Background Daemon.
42: *   **Architecture**: **"Dual-Layer Core"**:
43:     *   **Local Gateway**: Intercepts `localhost:8080` to capture API Intent.
44:     *   **Local Sentry**: Intercepts Kernel actions via eBPF.
45:     *   **Correlation**: Happens entirely on-device (Privacy-First).
46: 
47: ### B. Onefend Enterprise (B2B - "The Grid")
48: *   **Target**: Banks, SaaS, Regulated Industries.
*   **Format**: Kubernetes Sidecar Container + SDK.
*   **Architecture**: "Service Mesh". Each User Agent has a dedicated Onefend Sidecar.
*   **Fail-Safe**: **Fail-Close** (If analysis fails, the agent is frozen).

---

## 3. Detailed Architecture

### 3.1 The Eye: eBPF Kernel Probe (Onefend Sentry)
The "Hands" monitor. Written in Rust for maximum performance.
*   **Tech**: Rust, Aya, eBPF Tracepoints (`sys_enter_execve`).
*   **Action**: Intercepts `execve`, `connect`, `open`.
*   **Capabilities**:
    *   **Process Freezing**: Uses `SIGSTOP` to pause execution while awaiting a verdict.
    *   **Trace ID Reading**: Reads process memory/env vars to find the `TraceID` injected by the Gateway.
    *   **Kill Switch**: Issues `SIGKILL` for violations.
*   **Resilience**: Uses "Adaptive Fallback". Tries LSM Hooks (Hard Block) first; falls back to Tracepoints (Reactive Block) on older kernels.

### 3.2 The Gateway: Intelligent Proxy (Onefend Core)
The "Mind" monitor. Written in Rust (High Performance) or Python (Prototype).
*   **Tech**: Reverse Proxy (HTTP/gRPC).
*   **Action**: Intercepts traffic to LLM Providers (OpenAI, Anthropic).
*   **Flow**:
    1.  **Intercept**: Captures Request (Prompt) and Response (Instruction).
    2.  **Tag**: Generates a `SessionContext`.
    3.  **Inject**: Passes the `SessionID` to the local agent environment (via Header/EnvVar).
    4.  **Buffer**: Holds the context in short-term memory (Redis/RAM) for the Sentry to query.

### 3.3 The Brain: Semantic Notary
The Judge.
*   **Tech**: LLM (Llama-3 via Groq/Local) + Heuristic Engine.
*   **Role**: Receives `{ Intent, Action, Policy }` and outputs `ALLOW / BLOCK`.
*   **Policy Engine**: Companies define "Onefend Policy Files" (YAML):
    ```yaml
    rules:
      - name: "No DB Drop"
        action: "DROP TABLE"
        verdict: BLOCK
    ```

---

## 4. Scalability & Traffic Handling

To survive "High Traffic" enterprise workloads (10k req/s):

### 4.1 The Sidecar Pattern (Decentralized)
Instead of a monolithic firewall, Onefend Agent Control runs as a **Sidecar Container** in the Agent's pod.
*   **Latency**: Localhost loopback (<1ms).
*   **Scale**: Scales linearly with the number of agents. No bottleneck.
*   **Isolation**: If one Onefend instance crashes, only that agent is affected.

### 4.2 Async I/O (Rust)
The Gateway is built on non-blocking I/O (Tokio/Hyper). It maintains thousands of idle connections (waiting for LLM token streaming) with minimal RAM footprint.

---

## 5. Directory Structure (Current)

```text
./
├── ac-ebpf/             # Kernel Space Code (The Probe)
│   ├── ac-ebpf-ebpf/    # eBPF bytecode (GPL-2.0)
│   ├── ac-ebpf-common/  # Shared types
│   └── ac-ebpf/         # User-space loader
├── ac-sentry/           # User Space Controller (Rust)
│   ├── src/main.rs         # Event loop & signal logic
│   ├── src/notary_client.rs # HTTP client for Notary
│   └── src/snooper.rs      # Process monitoring
├── ac-core/             # Semantic Analysis Engine (Python)
│   ├── src/server.py       # FastAPI server
│   └── src/agent_control/  # Notary, Policy, Audit modules
├── ac-gateway/          # Intent Capture Proxy (Rust)
│   └── src/main.rs         # Reverse proxy with TraceID injection
├── ac-cli/              # CLI Orchestrator (Rust)
│   └── src/main.rs         # supervise, attach, run commands
├── ac-desktop/          # Dashboard (React + Tauri)
│   ├── src/                # React components
│   └── src-tauri/          # Tauri backend
├── policies/            # Agent policy definitions (YAML)
└── docs/                # Sprint documentation & technical notes
```
