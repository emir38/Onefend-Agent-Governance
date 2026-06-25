# 🟢 Onefend Agent Control: Project Context
**Core Intelligence for LLM Assistants Working on Onefend Agent Control**

## 1. Project Identity
*   **Name**: Onefend Agent Control
*   **Symbol**: 🛡️
*   **Mission**: "An Intent-Layer Firewall for Autonomous Agents".
*   **Core Value**: We don't just block commands; we understand *why* they were issued and block malicious intent (Hallucinations, Jailbreaks, Leaks).
*   **Philosophy**: "Zero-Trust for AI Agents". Every action must be verified against context.


## 2. Technical Stack (The "Ironclad" Ecosystem)
*   **Kernel Probe (Sentry)**: Rust + Aya (eBPF). Direct kernel interception effectively impossible to bypass by user-space agents.
*   **Intelligence Core (Notary)**: Python + Litellm + Groq (Llama-3). Semantic analysis.
*   **Frontend (Tower)**: React. Visual dashboard for events.
*   **Communication**: HTTP (JSON) for IPC.

## 3. Architecture Evolution (Why we are here)

### 3.1 The "Netlink" Failure (Sprint 1.3)
We tried using `cn_proc` (Netlink Connector) to track processes.
*   **Why it failed**: It was asynchronous. By the time we received the event, the process (e.g., `rm -rf`) had already executed and exited.
*   **Lesson**: We need *synchronous blocking interception*.

### 3.2 The eBPF Pivot (Sprint 1.8)
We switched to **Extended Berkeley Packet Filter (eBPF)**.
*   **Mechanism**: A `Tracepoint` hook on `sys_enter_execve`.
*   **Advantage**: We catch the command *before* the kernel executes it.

### 3.3 Argument Capture (Sprint 1.9)
Capturing just the filename (`ls`) wasn't enough. We needed arguments (`ls -la /etc/shadow`).
*   **Solution**: Implemented a per-CPU array map (`ARG_SLOTS`) to capture up to 512 bytes of argument data from user space memory.

### 3.4 The "Race Condition" (Sprint 2.0)
Short-lived processes (like `ls` running for 2ms) were disappearing before our User-Space Code could read their Parent PID from `/proc`.
*   **Impact**: Events appeared "Unresolved" (No link to the Agent).

### 3.5 The BTF Solution (Sprint 2.0)
We implemented Kernel-Space PPID resolution.
*   **How**: The eBPF program walks the `task_struct` pointer in the kernel to find `real_parent`.
*   **Portability**: We use `bpftool` to dynamically find the offsets (`real_parent`, `tgid`) on the host machine, making the binary compatible with any Linux distro.

### 3.6 Deep Visibility: Inheritance (Sprint 2.1)
*   **Problem**: Shell scripts spawning sub-processes broke the chain.
*   **Solution**: **Inheritance Cache**. Sentry maintains an LRU Cache of known "Session Children".
    *   If `sh` (PID 100) is detected as a child of Session Agent (PID 1), it is cached.
    *   When `ls` (PID 101) executes with PPID=100, Sentry resolves 100 -> Session Agent recursively.
*   **Impact**: Zero Unresolved Events. Full visibility.

### 3.7 Active Defense: The Kill Switch (Sprint 2.2)
*   **Mechanism**: Sentry is no longer just an observer. It now enforces policy in real-time.
*   **Flow**:
    1.  **Capture**: eBPF tracepoint captures `execve`.
    2.  **Freeze**: Sentry uses `SIGSTOP` to pause execution immediately.
    3.  **Consult**: Sentry sends context to the Notary Engine via HTTP (`/analyze`).
    4.  **Verdict**: Notary returns `{ "allowed": false }`.
    5.  **Enforce**: Sentry issues `SIGKILL` (Block) or `SIGCONT` (Resume).
*   **Fail-Safety**: If Notary is offline, defaults to "Fail-Open" (Allow) for stability.

### 3.8 Real-Time Dashboard: The Tower (Sprint 3.0)
*   **Goal**: Provide users with visibility and control over governance events.
*   **Implementation**:
    *   **WebSocket Server**: Sentry broadcasts events (DETECTED, ALLOWED, BLOCKED) in real-time on port 9001.
    *   **React Dashboard**: Modern UI with EventStream component, filtering, and statistics.
    *   **Event Deduplication**: Dashboard uses ID-based filtering to prevent duplicate events from appearing.
*   **Critical Fixes Applied**:
    1.  **Dashboard Duplication Bug**: Events were appearing 10+ times due to missing deduplication logic.
        *   **Solution**: Added `event.id` check before adding events to state.
    2.  **Command Parsing Contamination**: Commands included garbage from previous events (e.g., `cat /etc/hostname dev metadata`).
        *   **Root Cause**: eBPF `PerCpuArray` buffer was not initialized to zeros, causing memory contamination.
        *   **Solution**: Added buffer initialization loop (`for i in 0..256 { event.command[i] = 0; }`) before each capture.
    3.  **Numeric Argument Filtering**: PIDs were being captured as command arguments.
        *   **Solution**: Sentry now rejects arguments that are purely numeric.
*   **Result**: Clean, accurate command capture with zero duplicates in the UI. 
    *   *Update (2026-02-24)*: The system was successfully verified End-to-End. Dashboard UI was recovered and properly linked with Notary (`localhost:8000`) and Sentry (`localhost:9001`), providing a real-time, clean visual stream of all system events.

### 3.9 Dual-Layer Governance (Phase 3 / Enterprise)
*   **Concept**: Linking **Intent** (API Layer / Prompt) with **Action** (System Layer / Syscall).
*   **Technical Solution**: **Trace ID Injection**.
    *   The **Onefend Gateway** (Proxy) intercepts the Prompt and tags it with a `TraceID` (e.g., `req_123`).
    *   This ID is injected into the Agent's environment variables or wrapper context.
    *   When the Agent executes a command, the **Sentry** (eBPF) reads this ID from the process environment.
*   **Benefit**: This allows Onefend to detect:
    *   **Hallucinations/Lying**: Agent said "I will list files" but executed `curl hacker.com`.
    *   **Data Exfiltration**: Agent read a sensitive file locally and sent its content to the Cloud API.

### 3.10 Adaptive Defense: The Dual-Engine (Sprint 3.2)
*   **Concept**: Operating seamlessly across reactive and pre-emptive blocking models to guarantee maximum security.
*   **The Problem**: While Tracepoints catch and `SIGSTOP` early, they operate asynchronously via perf arrays. There is technically a small overhead window in high-volume situations.
*   **The Solution**: BPF LSM Hooks (`bprm_check_security`). The LSM denies execution synchronously returning `-EPERM`. However, we combine them:
    1. **Tracepoint** catches command. **Notary** uses AI to decide if it's explicitly malicious. If **BLOCK**, Sentry sends `SIGKILL` and writes the binary directly to a BPF Map (BLOCKLIST).
    2. Future executions of that specific exact payload are caught by the **LSM** and actively denied *before* tracepoint or process creation.
*   **Design Paradigm**: No auto-populating BLOCKLIST via AI directly because AI context matters. E.g., `cat /etc/shadow` is banned, but `cat /tmp/a` isn't.

### 3.11 Per-Agent Context and Policies (Sprint 3.3)
*   **Concept**: The AI Notary's verdict should dynamically change based on what the Agent is *intended* to do. 
*   **Problem**: An isolated web-scraper running Python (`curl`) is normal. A code-formatter running `curl` is an anomaly. The rules for an agent must be custom.
*   **Architecture**:
    *   **YAML Definition**: E.g., `developer-agent.yml` configures valid scope.
    *   **CLI Orchestration**: `onefend-ac run --policy developer-agent`
    *   **Augmented Context**: The `ac-core` receives the `Role`, `Allowed`, and `Denied` patterns as parts of its System Prompt directly bound to the trace session.

## 4. Key Terminology for Agents
*   **"Agent"**: The 3rd party tool we are watching (e.g., VS Code, Python script).
*   **"Intent"**: What the agent *wants* to do (e.g., "Delete database").
*   **"Thought Trace"**: The text the agent outputs (logs/reasoning) *before* executing an action. Used to detect hallucinations.
*   **"Deep Context"**: The combination of {Action + Thought Trace + User Instructions} used by the Notary to judge risk.
*   **"Ledger"**: The immutable log of all actions taken by agents.
*   **"Watchlist"**: The set of PIDs currently being supervised by the Sentry.

## 5. Integration Strategy (Governance Models)
Onefend Agent Control allows users to explicitly define *what* to govern, avoiding system-wide noise.
1.  **Wrapper Mode (`onefend-ac supervise`)**: For CLI agents (e.g., MoltBot, AutoGPT). Onefend runs the agent as a child process and filters kernel events for that process tree.
2.  **Attach Mode (`onefend-ac attach`)**: For long-running daemons. Onefend locks onto an existing PID.
3.  **Container Mode (Sidecar)**: Enterprise deployment. One Onefend instance for each Agent Container.

## 6. Market Landscape & Targets (2026)

### 6.1 Local Autonomous Agents (High Risk)
Agents that run directly on the user's kernel/shell.
*   **MoltBot**: Direct shell access.
*   **AutoGPT**: Recursive task loops.

### 6.2 Enterprise SaaS (API Risk)
Cloud-hosted agents.
*   **Strategy**: Requires Onefend Gateway (Reverse Proxy) + Trace ID Injection.
