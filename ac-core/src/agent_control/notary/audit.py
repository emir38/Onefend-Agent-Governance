# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Emir Ataide

"""
Agent Control - Audit Logger
Writes structured JSONL audit entries for every governance verdict.
Maintains per-session accumulators for generating session reports.
"""

import os
import json
import logging
import threading
from datetime import datetime, timezone
from pathlib import Path
from typing import Optional, Dict, List, Any
from collections import defaultdict

logger = logging.getLogger("onefend.audit")


class AuditEntry:
    """A single audit log entry."""
    def __init__(
        self,
        timestamp: str,
        session_id: Optional[str],
        pid: int,
        command: str,
        policy: Optional[str],
        action: str,        # ALLOW, WARN, BLOCK
        risk_level: str,    # LOW, MEDIUM, HIGH, CRITICAL
        intention: str,
        explanation: str,
    ):
        self.timestamp = timestamp
        self.session_id = session_id
        self.pid = pid
        self.command = command
        self.policy = policy
        self.action = action
        self.risk_level = risk_level
        self.intention = intention
        self.explanation = explanation

    def to_dict(self) -> dict:
        return {
            "ts": self.timestamp,
            "session_id": self.session_id,
            "pid": self.pid,
            "cmd": self.command,
            "policy": self.policy,
            "action": self.action,
            "risk": self.risk_level,
            "intention": self.intention,
            "explanation": self.explanation,
        }

    def to_json(self) -> str:
        return json.dumps(self.to_dict(), ensure_ascii=False)


class SessionAccumulator:
    """Tracks verdicts for a single session to generate reports."""
    def __init__(self, session_id: str, policy: Optional[str] = None):
        self.session_id = session_id
        self.policy = policy
        self.started_at = datetime.now(timezone.utc).isoformat()
        self.total = 0
        self.allowed = 0
        self.warned = 0
        self.blocked = 0
        self.violations: List[dict] = []  # Only WARN and BLOCK entries

    def record(self, entry: AuditEntry):
        self.total += 1
        if entry.action == "ALLOW":
            self.allowed += 1
        elif entry.action == "WARN":
            self.warned += 1
            self.violations.append({
                "cmd": entry.command,
                "action": "WARN",
                "risk": entry.risk_level,
                "reason": entry.explanation,
            })
        elif entry.action == "BLOCK":
            self.blocked += 1
            self.violations.append({
                "cmd": entry.command,
                "action": "BLOCK",
                "risk": entry.risk_level,
                "reason": entry.explanation,
            })

    def generate_report(self) -> dict:
        ended_at = datetime.now(timezone.utc).isoformat()
        return {
            "session_id": self.session_id,
            "policy": self.policy,
            "started_at": self.started_at,
            "ended_at": ended_at,
            "summary": {
                "total_commands": self.total,
                "allowed": self.allowed,
                "warned": self.warned,
                "blocked": self.blocked,
            },
            "violations": self.violations,
            "clean": len(self.violations) == 0,
        }


class AuditLogger:
    """
    Writes JSONL audit logs and maintains session accumulators.
    Thread-safe for concurrent requests.
    """

    def __init__(self, log_dir: Optional[str] = None):
        # Determine log directory
        if log_dir:
            self.log_dir = Path(log_dir)
        elif os.getenv("AC_AUDIT_DIR"):
            self.log_dir = Path(os.getenv("AC_AUDIT_DIR"))
        else:
            self.log_dir = Path.home() / ".onefend" / "audit"

        # Create directories
        self.log_dir.mkdir(parents=True, exist_ok=True)

        # Global audit log file
        self.log_file = self.log_dir / "ac_audit.jsonl"

        # Per-session accumulators (in-memory)
        self._sessions: Dict[str, SessionAccumulator] = {}
        self._lock = threading.Lock()

        logger.info("[AuditLogger] Writing to: %s", self.log_file)

    def log(
        self,
        pid: int,
        command: str,
        action: str,
        risk_level: str,
        intention: str,
        explanation: str,
        session_id: Optional[str] = None,
        policy: Optional[str] = None,
    ):
        """Log a verdict and update the session accumulator."""
        entry = AuditEntry(
            timestamp=datetime.now(timezone.utc).isoformat(),
            session_id=session_id,
            pid=pid,
            command=command,
            policy=policy,
            action=action,
            risk_level=risk_level,
            intention=intention,
            explanation=explanation,
        )

        # Write to JSONL (append)
        with self._lock:
            with open(self.log_file, "a") as f:
                f.write(entry.to_json() + "\n")

            # Update session accumulator
            if session_id:
                if session_id not in self._sessions:
                    self._sessions[session_id] = SessionAccumulator(session_id, policy)
                self._sessions[session_id].record(entry)

    def get_session_report(self, session_id: str) -> Optional[dict]:
        """Generate a report for a specific session."""
        with self._lock:
            acc = self._sessions.get(session_id)
            if acc:
                return acc.generate_report()
        return None

    def close_session(self, session_id: str) -> Optional[dict]:
        """
        Generate final report and save it to disk.
        Returns the report dict, or None if session not found.
        """
        with self._lock:
            acc = self._sessions.get(session_id)
            if not acc:
                return None

            report = acc.generate_report()

            # Write report to its own file
            report_file = self.log_dir / f"report_{session_id[:8]}.json"
            with open(report_file, "w") as f:
                json.dump(report, f, indent=2, ensure_ascii=False)

            # Remove from memory
            del self._sessions[session_id]

            logger.info("[AuditLogger] Session report saved: %s", report_file)
            return report

    def get_active_sessions(self) -> List[str]:
        """List all sessions that have logged at least one verdict."""
        with self._lock:
            return list(self._sessions.keys())
