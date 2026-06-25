# 🛡️ Sprint 3.3: Per-Agent Policies & Context

## Objective
Give the AI Notary **role-specific context** so it can make governance decisions based on *what kind of agent* is being supervised (e.g., a Coding Agent vs. a Sysadmin Bot).

## Architecture

### Binding Mechanism: JSON Session Registry
Instead of flat-file IPC (`ac.watch`), we migrate to a structured JSON registry that maps sessions to their metadata, including policy.

**File**: `/tmp/ac.registry.json`

```json
{
  "sessions": {
    "a1b2c3d4-uuid": {
      "pid": 42001,
      "policy": "developer",
      "started_at": "2026-02-25T18:35:00Z"
    },
    "e5f6a7b8-uuid": {
      "pid": 42002,
      "policy": "sysadmin",
      "started_at": "2026-02-25T18:36:00Z"
    }
  }
}
```

### Data Flow

```
ac-cli --policy developer -- python agent.py
  │
  ├─ 1. Spawns agent process (PID 42001)
  ├─ 2. Writes session to /tmp/ac.registry.json
  └─ 3. Sets env: AC_TRACE_ID, OPENAI_BASE_URL
         │
         ▼
ac-sentry (eBPF listener)
  │
  ├─ 4. Reads /tmp/ac.registry.json on startup + per-event
  ├─ 5. Resolves PID → (session_id, policy_name)
  └─ 6. POST /analyze { command, pid, trace_id, policy: "developer" }
         │
         ▼
ac-core (FastAPI + LiteLLM)
  │
  ├─ 7. Receives policy name: "developer"
  ├─ 8. Loads policies/developer.yaml
  ├─ 9. Injects policy rules into LLM System Prompt
  └─ 10. Returns ALLOW / WARN / BLOCK based on role context
```

### Backward Compatibility
- If `--policy` is not provided, no policy is sent → Core uses the default generic prompt (current behavior).
- The legacy `ac.watch` file is still written for backward compat with LSM PID seeding.

---

## Implementation Steps

### Step 1: Policy Format (YAML Design) ✅
- Create `policies/` directory with example policies.
- Define the YAML schema: `name`, `role`, `description`, `rules.allow`, `rules.deny`, `context`.

### Step 2: ac-core — PolicyLoader
- Create `agent_control/notary/policy.py` module.
- Load YAML files from `policies/` directory.
- Inject policy into the LLM System Prompt dynamically.
- Update `/analyze` endpoint to accept optional `policy` field.

### Step 3: ac-sentry — Registry Reader + Policy Propagation
- Add `serde_json` dependency for JSON parsing.
- Replace `lookup_file_session()` with `lookup_registry_session()`.
- Update `AnalysisRequest` to include `policy: Option<String>`.
- Update process cache from `HashMap<u32, String>` to `HashMap<u32, SessionInfo>`.

### Step 4: ac-cli — `--policy` Flag + JSON Registry Writer
- Add `--policy` argument to `Commands::Run`.
- Write session metadata to `/tmp/ac.registry.json` (with file locking).
- Maintain backward compat: also write to `/tmp/ac.watch`.

---

## Policy YAML Schema

```yaml
# policies/<name>.yaml
name: "Human-readable name"
role: "Agent Role"
description: "What this agent does"

rules:
  allow:
    - "pattern1"    # Glob patterns of allowed commands
    - "pattern2"
  deny:
    - "pattern3"    # Glob patterns of denied commands
    - "pattern4"

context: |
  Free-form text injected into the LLM System Prompt.
  This gives the AI the full context of what this agent
  is expected to do, so it can make accurate decisions.
```
