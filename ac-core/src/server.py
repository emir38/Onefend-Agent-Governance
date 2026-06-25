# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Emir Ataide

"""
Onefend Agent Control — Core API Server
Sprint 3.5: Command Center Backend Extensions

Endpoints:
  Core:     /health, /intent, /analyze
  Sessions: /session/{id}/report, /session/{id}/close
  Policies: GET/POST /policies, GET/PUT/DELETE /policies/{name}
  Audit:    GET /audit/sessions, GET /audit/sessions/{id}
  Aliases:  GET/POST /aliases, DELETE /aliases/{command_hash}
  Settings: GET/PUT /settings
"""

from fastapi import FastAPI, HTTPException, Body, Depends, Header
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel, Field
from typing import List, Optional, Dict, Any
from collections import OrderedDict
import uvicorn
import os
import json
import yaml
import hashlib
import logging
import stat
import base64
from pathlib import Path
from datetime import datetime, timezone
from cryptography.fernet import Fernet, InvalidToken
from agent_control.notary.analysis import SemanticNotary, Verdict
from agent_control.notary.policy import PolicyLoader
from agent_control.notary.audit import AuditLogger

logger = logging.getLogger("onefend")

_API_TOKEN = os.getenv("AC_API_TOKEN")

def _require_auth(authorization: str = Header(None)):
    """Require Bearer token on mutating endpoints. Skipped if AC_API_TOKEN is not set."""
    if not _API_TOKEN:
        return  # No token configured, allow (development mode)
    if not authorization or not authorization.startswith("Bearer "):
        raise HTTPException(status_code=401, detail="Missing or invalid Authorization header.")
    if authorization[7:] != _API_TOKEN:
        raise HTTPException(status_code=403, detail="Invalid API token.")

# ─────────────────────────────────────────
# App Initialization
# ─────────────────────────────────────────

app = FastAPI(
    title="Onefend Agent Control API",
    description="Command Center Backend — Sprint 3.5",
    version="3.5.0",
)

# CORS — Allow React dev server and Tauri app
app.add_middleware(
    CORSMiddleware,
    allow_origins=["http://localhost:5173", "http://localhost:3000", "tauri://localhost"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# ─────────────────────────────────────────
# Singletons
# ─────────────────────────────────────────

notary = SemanticNotary()
audit = AuditLogger()

# In-memory storage for MVP
_MAX_ACTIVE_INTENTS = 1000

class BoundedIntentCache(OrderedDict):
    """LRU cache for active intents with max size."""
    def __setitem__(self, key, value):
        if key in self:
            self.move_to_end(key)
        super().__setitem__(key, value)
        if len(self) > _MAX_ACTIVE_INTENTS:
            self.popitem(last=False)

active_intents: BoundedIntentCache = BoundedIntentCache()

# ─────────────────────────────────────────
# Helper: Resolve Key Paths
# ─────────────────────────────────────────

def _onefend_dir() -> Path:
    """Returns ~/.onefend, creating it if needed."""
    d = Path.home() / ".onefend"
    d.mkdir(parents=True, exist_ok=True)
    return d

def _aliases_file() -> Path:
    return _onefend_dir() / "aliases.json"

def _settings_file() -> Path:
    return _onefend_dir() / "settings.json"

def _key_file() -> Path:
    return _onefend_dir() / ".keyfile"

# ─────────────────────────────────────────
# Encryption helpers for sensitive settings
# ─────────────────────────────────────────

_SENSITIVE_KEYS = {"groq_api_key"}

def _get_fernet() -> Fernet:
    """Get or create a Fernet cipher keyed to this machine/user."""
    kf = _key_file()
    if kf.exists():
        key = kf.read_bytes().strip()
    else:
        key = Fernet.generate_key()
        kf.write_bytes(key)
        kf.chmod(stat.S_IRUSR | stat.S_IWUSR)  # 600 — owner only
    return Fernet(key)

def _encrypt_value(value: str) -> str:
    """Encrypt a string value. Returns base64-encoded ciphertext prefixed with 'enc:'."""
    return "enc:" + _get_fernet().encrypt(value.encode()).decode()

def _decrypt_value(value: str) -> str:
    """Decrypt a value. If not prefixed with 'enc:', returns as-is (migration support)."""
    if not value.startswith("enc:"):
        return value  # plaintext from before encryption was added
    try:
        return _get_fernet().decrypt(value[4:].encode()).decode()
    except InvalidToken:
        logger.warning("[Settings] Failed to decrypt value — key may have changed.")
        return ""

def _audit_dir() -> Path:
    d = _onefend_dir() / "audit"
    d.mkdir(parents=True, exist_ok=True)
    return d

def _policies_dir() -> Path:
    """Resolve the policies directory (same logic as PolicyLoader)."""
    env = os.getenv("AC_POLICIES_DIR")
    if env:
        return Path(env)
    search = Path(__file__).parent.resolve()
    for _ in range(8):
        candidate = search / "policies"
        if candidate.exists() and candidate.is_dir():
            return candidate
        search = search.parent
    return Path(__file__).parent.parent.parent / "policies"

def _load_aliases() -> Dict[str, Any]:
    f = _aliases_file()
    if not f.exists():
        return {}
    try:
        return json.loads(f.read_text())
    except Exception:
        return {}

def _save_aliases(data: Dict[str, Any]):
    _aliases_file().write_text(json.dumps(data, indent=2, ensure_ascii=False))

def _load_settings() -> Dict[str, Any]:
    f = _settings_file()
    if not f.exists():
        return {}
    try:
        raw = json.loads(f.read_text())
        # Decrypt sensitive fields on read
        for key in _SENSITIVE_KEYS:
            if key in raw and isinstance(raw[key], str) and raw[key]:
                raw[key] = _decrypt_value(raw[key])
        return raw
    except Exception:
        return {}

def _save_settings(data: Dict[str, Any]):
    # Encrypt sensitive fields before writing to disk
    to_write = dict(data)
    for key in _SENSITIVE_KEYS:
        if key in to_write and isinstance(to_write[key], str) and to_write[key]:
            if not to_write[key].startswith("enc:"):
                to_write[key] = _encrypt_value(to_write[key])
    sf = _settings_file()
    sf.write_text(json.dumps(to_write, indent=2, ensure_ascii=False))
    sf.chmod(stat.S_IRUSR | stat.S_IWUSR)  # 600 — owner only

def _sanitize_name(name: str) -> str:
    """Prevent path traversal in policy names."""
    return name.replace("/", "").replace("..", "").replace("\\", "").strip()


# ═══════════════════════════════════════════════════════════════
# SECTION 1 — Core Analysis Endpoints (unchanged from Sprint 3.4)
# ═══════════════════════════════════════════════════════════════

class IntentRequest(BaseModel):
    trace_id: str = Field(..., max_length=256)
    intent: str = Field(..., max_length=8192)

@app.post("/intent", tags=["Core"], dependencies=[Depends(_require_auth)])
def submit_intent(req: IntentRequest):
    """Store the user's stated intent, linked to a trace_id."""
    logger.info("[Intent Stored] TraceID: %s | Intent: %s...", req.trace_id, req.intent[:50].replace(chr(10), ' '))
    active_intents[req.trace_id] = req.intent
    return {"status": "stored"}


class AnalysisRequest(BaseModel):
    command: str = Field(..., max_length=4096)
    trace_buffer: List[str] = Field(default=[], max_length=50)
    pid: int
    trace_id: Optional[str] = Field(None, max_length=256)
    policy: Optional[str] = Field(None, max_length=128)
    alias: Optional[str] = Field(None, max_length=256)  # Sprint 3.5: agent alias


class AnalysisResponse(BaseModel):
    allowed: bool
    verdict: Verdict
    policy_applied: Optional[str] = None


@app.get("/health", tags=["Core"])
def health_check():
    return {"status": "Agent Control Online", "version": "3.5.0"}


@app.post("/analyze", response_model=AnalysisResponse, tags=["Core"], dependencies=[Depends(_require_auth)])
def analyze_intent(req: AnalysisRequest):
    alias_label = f" | Alias: {req.alias}" if req.alias else ""
    policy_label = f" | Policy: {req.policy}" if req.policy else ""
    logger.info("[Received] PID: %s | CMD: %s | TraceID: %s%s%s", req.pid, req.command, req.trace_id, alias_label, policy_label)

    context = req.trace_buffer.copy()

    if req.trace_id and req.trace_id in active_intents:
        prior_intent = active_intents[req.trace_id]
        context.insert(0, f"USER STATED INTENT: {prior_intent}")
        logger.info("[Correlation] Linked action to intent: %s...", prior_intent[:40].replace(chr(10), ' '))

    verdict = notary.analyze(req.command, context, policy_name=req.policy)
    allowed = verdict.suggested_action in ("ALLOW", "WARN")

    logger.info("[Verdict] %s (Risk: %s)", verdict.suggested_action, verdict.risk_level)

    audit.log(
        pid=req.pid,
        command=req.command,
        action=verdict.suggested_action,
        risk_level=verdict.risk_level,
        intention=verdict.intention,
        explanation=verdict.explanation,
        session_id=req.trace_id,
        policy=req.policy,
    )

    return AnalysisResponse(allowed=allowed, verdict=verdict, policy_applied=req.policy)


# ═══════════════════════════════════════════════════════════════
# SECTION 2 — Session Report Endpoints (Sprint 3.4)
# ═══════════════════════════════════════════════════════════════

@app.get("/session/{session_id}/report", tags=["Sessions"])
def get_session_report(session_id: str):
    """Get a live report for an active (in-memory) session."""
    report = audit.get_session_report(session_id)
    if not report:
        raise HTTPException(status_code=404, detail=f"No active data for session: {session_id}")
    return report


@app.post("/session/{session_id}/close", tags=["Sessions"])
def close_session(session_id: str):
    """
    Close a session: generate final report, save to disk, clean up memory.
    Called by ac-cli when the agent process exits.
    """
    report = audit.close_session(session_id)
    if not report:
        return {
            "session_id": session_id,
            "message": "No audit data for this session.",
            "summary": {"total_commands": 0, "allowed": 0, "warned": 0, "blocked": 0},
            "violations": [],
            "clean": True,
        }
    return report


# ═══════════════════════════════════════════════════════════════
# SECTION 3 — Policy CRUD Endpoints (Sprint 3.5)
# ═══════════════════════════════════════════════════════════════

class PolicyCreateRequest(BaseModel):
    name: str = Field(..., max_length=128)                               # file stem, e.g. "finance_bot"
    display_name: str = Field(..., max_length=256)                       # human-readable, e.g. "Finance Bot"
    role: Optional[str] = Field(None, max_length=256)
    description: Optional[str] = Field(None, max_length=1024)
    context: str = Field(..., max_length=8192)
    rules: Optional[Dict[str, List[str]]] = None  # {"allow": [...], "deny": [...]}


class PolicyUpdateRequest(BaseModel):
    display_name: Optional[str] = None
    role: Optional[str] = None
    description: Optional[str] = None
    context: Optional[str] = None
    rules: Optional[Dict[str, List[str]]] = None


@app.get("/policies", tags=["Policies"])
def list_policies():
    """List all available agent policies with their metadata."""
    loader = PolicyLoader()
    policies = loader.list_policies()
    details = []
    for p in policies:
        data = loader.load(p)
        if data:
            details.append({
                "name": p,
                "display_name": data.get("name", p),
                "role": data.get("role", "Unknown"),
                "description": data.get("description", ""),
            })
    return {"policies": details}


@app.get("/policies/{policy_name}", tags=["Policies"])
def get_policy(policy_name: str):
    """Get the full content of a specific policy."""
    safe_name = _sanitize_name(policy_name)
    policy_file = _policies_dir() / f"{safe_name}.yaml"

    if not policy_file.exists():
        raise HTTPException(status_code=404, detail=f"Policy '{safe_name}' not found.")

    try:
        raw_yaml = policy_file.read_text()
        data = yaml.safe_load(raw_yaml)
        return {
            "name": safe_name,
            "display_name": data.get("name", safe_name),
            "role": data.get("role"),
            "description": data.get("description"),
            "context": data.get("context", ""),
            "rules": data.get("rules", {}),
            "raw_yaml": raw_yaml,
        }
    except yaml.YAMLError as e:
        raise HTTPException(status_code=500, detail=f"YAML parse error: {e}")


@app.post("/policies", tags=["Policies"], status_code=201, dependencies=[Depends(_require_auth)])
def create_policy(req: PolicyCreateRequest):
    """Create a new policy file."""
    safe_name = _sanitize_name(req.name)
    if not safe_name:
        raise HTTPException(status_code=400, detail="Invalid policy name.")

    policy_file = _policies_dir() / f"{safe_name}.yaml"
    if policy_file.exists():
        raise HTTPException(status_code=409, detail=f"Policy '{safe_name}' already exists. Use PUT to update.")

    policy_data: Dict[str, Any] = {
        "name": req.display_name,
        "context": req.context,
    }
    if req.role:
        policy_data["role"] = req.role
    if req.description:
        policy_data["description"] = req.description
    if req.rules:
        policy_data["rules"] = req.rules

    try:
        policy_file.write_text(yaml.dump(policy_data, allow_unicode=True, sort_keys=False, default_flow_style=False))
        logger.info("[Policies] Created: %s.yaml", safe_name)
        return {"status": "created", "name": safe_name}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Failed to write policy file: {e}")


@app.put("/policies/{policy_name}", tags=["Policies"], dependencies=[Depends(_require_auth)])
def update_policy(policy_name: str, req: PolicyUpdateRequest):
    """Update an existing policy. Only provided fields are modified."""
    safe_name = _sanitize_name(policy_name)

    PROTECTED = {"developer", "sysadmin", "datascience", "restricted"}
    if safe_name in PROTECTED:
        raise HTTPException(
            status_code=403,
            detail=f"Policy '{safe_name}' is a built-in policy and cannot be modified via API."
        )

    policy_file = _policies_dir() / f"{safe_name}.yaml"

    if not policy_file.exists():
        raise HTTPException(status_code=404, detail=f"Policy '{safe_name}' not found.")

    try:
        data = yaml.safe_load(policy_file.read_text())

        # Merge only provided fields
        if req.display_name is not None:
            data["name"] = req.display_name
        if req.role is not None:
            data["role"] = req.role
        if req.description is not None:
            data["description"] = req.description
        if req.context is not None:
            data["context"] = req.context
        if req.rules is not None:
            data["rules"] = req.rules

        policy_file.write_text(yaml.dump(data, allow_unicode=True, sort_keys=False, default_flow_style=False))
        logger.info("[Policies] Updated: %s.yaml", safe_name)
        return {"status": "updated", "name": safe_name}

    except yaml.YAMLError as e:
        raise HTTPException(status_code=500, detail=f"YAML parse error: {e}")
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Failed to update policy: {e}")


@app.delete("/policies/{policy_name}", tags=["Policies"], dependencies=[Depends(_require_auth)])
def delete_policy(policy_name: str):
    """Delete a policy file. Cannot delete built-in policies."""
    safe_name = _sanitize_name(policy_name)

    # Guard: protect the built-in policies from deletion via API
    PROTECTED = {"developer", "sysadmin", "datascience", "restricted"}
    if safe_name in PROTECTED:
        raise HTTPException(
            status_code=403,
            detail=f"Policy '{safe_name}' is a built-in policy and cannot be deleted via API."
        )

    policy_file = _policies_dir() / f"{safe_name}.yaml"
    if not policy_file.exists():
        raise HTTPException(status_code=404, detail=f"Policy '{safe_name}' not found.")

    policy_file.unlink()
    logger.info("[Policies] Deleted: %s.yaml", safe_name)
    return {"status": "deleted", "name": safe_name}


# ═══════════════════════════════════════════════════════════════
# SECTION 4 — Audit History Endpoints (Sprint 3.5)
# ═══════════════════════════════════════════════════════════════

@app.get("/audit/sessions", tags=["Audit"])
def list_audit_sessions(filter: Optional[str] = None):
    """
    List all closed sessions from disk (report_*.json files).
    Optional ?filter=clean | ?filter=violations
    """
    audit_dir = _audit_dir()
    sessions = []

    for report_file in sorted(audit_dir.glob("report_*.json"), key=lambda f: f.stat().st_mtime, reverse=True):
        try:
            data = json.loads(report_file.read_text())
            is_clean = data.get("clean", True)

            # Apply filter
            if filter == "clean" and not is_clean:
                continue
            if filter == "violations" and is_clean:
                continue

            sessions.append({
                "session_id": data.get("session_id", report_file.stem.replace("report_", "")),
                "policy": data.get("policy"),
                "started_at": data.get("started_at"),
                "ended_at": data.get("ended_at"),
                "summary": data.get("summary", {}),
                "clean": is_clean,
                "violation_count": len(data.get("violations", [])),
                "file": report_file.name,
            })
        except Exception as e:
            logger.warning("[Audit] Could not parse %s: %s", report_file.name, e)
            continue

    # Also include in-memory active sessions
    active = []
    for sid in audit.get_active_sessions():
        report = audit.get_session_report(sid)
        if report:
            is_clean = report.get("clean", True)
            if filter == "clean" and not is_clean:
                continue
            if filter == "violations" and is_clean:
                continue
            active.append({
                "session_id": sid,
                "policy": report.get("policy"),
                "started_at": report.get("started_at"),
                "ended_at": None,
                "summary": report.get("summary", {}),
                "clean": is_clean,
                "violation_count": len(report.get("violations", [])),
                "status": "active",
                "file": None,
            })

    return {
        "active": active,
        "closed": sessions,
        "total": len(active) + len(sessions),
    }


@app.get("/audit/sessions/{session_id}", tags=["Audit"])
def get_audit_session(session_id: str):
    """Get the full report for a closed session by session_id (first 8 chars)."""
    audit_dir = _audit_dir()
    safe_id = session_id[:8].replace("/", "").replace("..", "")

    # Check in-memory (active) first
    live_report = audit.get_session_report(session_id)
    if live_report:
        return {**live_report, "status": "active"}

    # Then check disk
    report_file = audit_dir / f"report_{safe_id}.json"
    if not report_file.exists():
        # Try full session_id prefix search
        matches = list(audit_dir.glob(f"report_{safe_id}*.json"))
        if not matches:
            raise HTTPException(status_code=404, detail=f"No report found for session: {session_id}")
        report_file = matches[0]

    try:
        data = json.loads(report_file.read_text())
        return {**data, "status": "closed"}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Failed to read report: {e}")


# ═══════════════════════════════════════════════════════════════
# SECTION 5 — Agent Alias Endpoints (Sprint 3.5)
# ═══════════════════════════════════════════════════════════════

class AliasCreateRequest(BaseModel):
    command: str    # The raw command, e.g. "python3 finance_agent.py"
    alias: str      # The human-readable name, e.g. "Finance Bot"
    policy: Optional[str] = None  # Default policy to apply when this command runs


@app.get("/aliases", tags=["Aliases"])
def list_aliases():
    """List all registered agent aliases."""
    aliases = _load_aliases()
    result = []
    for cmd_hash, data in aliases.items():
        result.append({
            "id": cmd_hash,
            "command": data.get("command"),
            "alias": data.get("alias"),
            "policy": data.get("policy"),
            "created_at": data.get("created_at"),
        })
    return {"aliases": result, "total": len(result)}


@app.post("/aliases", tags=["Aliases"], status_code=201, dependencies=[Depends(_require_auth)])
def create_alias(req: AliasCreateRequest):
    """Register a human-readable alias for a command."""
    aliases = _load_aliases()

    # Use a deterministic hash of the command as the key
    cmd_hash = hashlib.md5(req.command.strip().encode()).hexdigest()[:12]

    aliases[cmd_hash] = {
        "command": req.command.strip(),
        "alias": req.alias.strip(),
        "policy": req.policy,
        "created_at": datetime.now(timezone.utc).isoformat(),
    }

    _save_aliases(aliases)
    logger.info("[Aliases] Registered: '%s' -> '%s'", req.alias, req.command)
    return {"status": "created", "id": cmd_hash, "alias": req.alias}


@app.put("/aliases/{alias_id}", tags=["Aliases"], dependencies=[Depends(_require_auth)])
def update_alias(alias_id: str, req: AliasCreateRequest):
    """Update an existing alias by its ID."""
    aliases = _load_aliases()
    if alias_id not in aliases:
        raise HTTPException(status_code=404, detail=f"Alias '{alias_id}' not found.")

    aliases[alias_id].update({
        "command": req.command.strip(),
        "alias": req.alias.strip(),
        "policy": req.policy,
    })

    _save_aliases(aliases)
    logger.info("[Aliases] Updated: '%s' -> '%s'", alias_id, req.alias)
    return {"status": "updated", "id": alias_id}


@app.delete("/aliases/{alias_id}", tags=["Aliases"], dependencies=[Depends(_require_auth)])
def delete_alias(alias_id: str):
    """Remove an alias by its ID."""
    aliases = _load_aliases()
    if alias_id not in aliases:
        raise HTTPException(status_code=404, detail=f"Alias '{alias_id}' not found.")

    removed = aliases.pop(alias_id)
    _save_aliases(aliases)
    logger.info("[Aliases] Removed: '%s' (%s)", removed.get('alias'), alias_id)
    return {"status": "deleted", "id": alias_id, "alias": removed.get("alias")}


@app.get("/aliases/resolve", tags=["Aliases"])
def resolve_alias(command: str):
    """
    Given a raw command string, return the matching alias (if any).
    Used by ac-cli to auto-apply aliases at startup.
    """
    aliases = _load_aliases()
    cmd_hash = hashlib.md5(command.strip().encode()).hexdigest()[:12]

    if cmd_hash in aliases:
        entry = aliases[cmd_hash]
        return {
            "found": True,
            "id": cmd_hash,
            "alias": entry.get("alias"),
            "policy": entry.get("policy"),
        }
    return {"found": False, "command": command}


# ═══════════════════════════════════════════════════════════════
# SECTION 6 — Settings Endpoints (Sprint 3.5)
# ═══════════════════════════════════════════════════════════════

ALLOWED_SETTINGS_KEYS = {"groq_api_key", "default_policy", "audit_retention_days", "theme"}


@app.get("/settings", tags=["Settings"])
def get_settings():
    """Read current settings. Sensitive values are masked."""
    settings = _load_settings()

    # Mask the API key — show only last 4 chars
    display = dict(settings)
    if "groq_api_key" in display and display["groq_api_key"]:
        key = display["groq_api_key"]
        display["groq_api_key"] = f"{'*' * (len(key) - 4)}{key[-4:]}" if len(key) > 4 else "****"

    return {"settings": display}


@app.put("/settings", tags=["Settings"], dependencies=[Depends(_require_auth)])
def update_settings(updates: Dict[str, Any] = Body(...)):
    """Update one or more settings. Unknown keys are rejected."""
    invalid_keys = set(updates.keys()) - ALLOWED_SETTINGS_KEYS
    if invalid_keys:
        raise HTTPException(
            status_code=400,
            detail=f"Unknown settings key(s): {', '.join(invalid_keys)}. Allowed: {', '.join(ALLOWED_SETTINGS_KEYS)}"
        )

    settings = _load_settings()
    settings.update(updates)
    _save_settings(settings)

    logger.info("[Settings] Updated keys: %s", list(updates.keys()))
    return {"status": "updated", "updated_keys": list(updates.keys())}


# ═══════════════════════════════════════════════════════════════
# Entry Point
# ═══════════════════════════════════════════════════════════════

if __name__ == "__main__":
    port = int(os.getenv("AC_PORT", 8000))
    logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(name)s] %(message)s")
    logger.info("Starting Onefend Agent Control v3.5 on port %s", port)
    uvicorn.run(app, host="127.0.0.1", port=port)
