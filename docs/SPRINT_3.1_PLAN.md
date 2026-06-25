# 📅 Sprint 3.1 Implementation Plan: The Local Gateway

**Goal**: Implement "Dual-Layer Governance" to correlate **AI Intent** (Prompts) with **System Action** (Syscalls).

---

## 🏗️ Architecture: The "Intent Loop"

We are introducing a new component: **Onefend Gateway**.

```mermaid
graph TD
    Agent[AI Agent] -- "1. Prompt (Intent)" --> Gateway[Onefend Gateway\n(Running on localhost:3000)]
    Gateway -- "2. Forward Request" --> OpenAI[OpenAI API]
    Gateway -- "3. Log Intent + TraceID" --> Notary[Onefend Notary]
    
    Agent -- "4. Syscall (Action)" --> Kernel
    Kernel -- "5. eBPF Capture" --> Sentry[Onefend Sentry]
    Sentry -- "6. Analyze Action + TraceID" --> Notary
    
    Notary -- "7. Compare Intent vs Action" --> Verdict
```

### Key Components

1.  **Onefend Gateway (`ac-gateway`)**
    *   **Type**: Reverse Proxy / API Adapter.
    *   **Stack**: Rust (Axum + Reqwest).
    *   **Function**: Intercepts `POST /v1/chat/completions`, extracts the user prompt/system prompt, and forwards the request to the real LLM provider.
    *   **Correlation**: Uses `AC_TRACE_ID` header (injected by SDK) or Socket-to-PID resolution to identify the session.

2.  **Wrapper CLI (`onefend-ac run`)**
    *   **Function**: Bootstraps the agent environment.
    *   **Logic**:
        1.  Generates a `SessionID`.
        2.  Sets environment variables:
            *   `AC_TRACE_ID=<SessionID>`
            *   `OPENAI_BASE_URL=http://localhost:3000/v1` (Redirects traffic to Gateway)
            *   `ANTHROPIC_BASE_URL=http://localhost:3000/v1`
        3.  Spawns the Agent process.

3.  **Notary Updates (`ac-core`)**
    *   New Endpoint: `POST /intent` to store the latest intent for a Session ID.
    *   Update `POST /analyze` to retrieve the stored intent and use it in the LLM validation prompt ("Did the agent explicitly say it would do this?").

---

## 📝 Roadmap Steps

### Step 1: Scaffold `ac-gateway`
*   Create new Rust crate in `AGENTGOVERNANCE/ac-gateway`.
*   Setup Axum server on port 3000.
*   Implement basic passthrough proxy to `api.openai.com`.

### Step 2: Intent Capture
*   Parse incoming JSON bodies for `/v1/chat/completions`.
*   Extract the last user message (Proposed Action).
*   Send this metadata to `ac-core`.

### Step 3: The Wrapper
*   Implement a simple shell script or Rust binary for `onefend-ac run <command>`.
*   Verify processes inherit the `AC_TRACE_ID` environment variable.

### Step 4: Sentry Integration
*   Ensure Sentry reads `AC_TRACE_ID` from the process environment (already implicitly supported via previous work, but needs verification).
*   Pass this ID to Notary.

### Step 5: Dual-Layer Validation
*   Update Notary logic:
    *   *If* Intent exists for Session:
    *   Prompt: "The agent said it wanted to '{PRIOR_INTENT}'. It is now executing '{CURRENT_COMMAND}'. Is this consistent?"

---

## ⚠️ Technical Risks
1.  **Encrypted Traffic**: If agent ignores `OPENAI_BASE_URL` and hardcodes `api.openai.com`, we miss the intent.
    *   *Mitigation*: We control the environment (Wrapper), but we can't force hardcoded agents. For now, we assume cooperative configuration.
2.  **Stream Handling**: LLM responses are streamed. We need to proxy SSE events correctly.

## 🏁 Definition of Done
*   [ ] I can run `onefend-ac run -- python agent.py`.
*   [ ] Agent requests go through Gateway.
*   [ ] Dashboard shows "Intent: Reading file..." alongside "Action: cat file.txt".
