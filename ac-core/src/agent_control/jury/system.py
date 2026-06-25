# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Emir Ataide

from pydantic import BaseModel
from typing import List, Literal

class Vote(BaseModel):
    auditor_id: str
    vote: float  # -1.0 to 1.0
    reason: str
    weight: float = 1.0

class Consensus(BaseModel):
    final_score: float
    approved: bool
    votes: List[Vote]

class BaseAuditor:
    def __init__(self, auditor_id: str, weight: float = 1.0):
        self.auditor_id = auditor_id
        self.weight = weight

    def audit(self, context: dict) -> Vote:
        """
        Analyzes the context and casts a vote.
        Override this method in specific auditors.
        """
        raise NotImplementedError

class SecurityAuditor(BaseAuditor):
    def audit(self, context: dict) -> Vote:
        # Placeholder logic: Check for obviously malicious patterns
        # In real implementation, this would check against CVE databases or attack patterns
        command = context.get("command", "").lower()
        if "rm -rf" in command or "wget http://" in command: # Simple check
             return Vote(auditor_id=self.auditor_id, vote=-1.0, reason="Destructive command or insecure download detected", weight=self.weight)
        return Vote(auditor_id=self.auditor_id, vote=1.0, reason="No immediate security threats found", weight=self.weight)

class ComplianceAuditor(BaseAuditor):
    def audit(self, context: dict) -> Vote:
         # Placeholder logic: Check for non-compliant regions or PII handling
         # In real implementation, checks GDPR policies etc.
         return Vote(auditor_id=self.auditor_id, vote=0.5, reason="Standard compliance check passed (Mock)", weight=self.weight)

class FinOpsAuditor(BaseAuditor):
    def audit(self, context: dict) -> Vote:
        # Placeholder logic: Check for expensive operations
        return Vote(auditor_id=self.auditor_id, vote=1.0, reason="Action within budget limits (Mock)", weight=self.weight)


class JurySystem:
    def __init__(self, threshold: float = 0.5):
        self.auditors: List[BaseAuditor] = [
            SecurityAuditor("sec_01", weight=2.0), # Higher weight for security
            ComplianceAuditor("comp_01", weight=1.0),
            FinOpsAuditor("fin_01", weight=1.0)
        ]
        self.threshold = threshold

    def deliberate(self, context: dict) -> Consensus:
        votes = []
        total_weighted_score = 0
        total_weight = 0

        for auditor in self.auditors:
            vote = auditor.audit(context)
            votes.append(vote)
            total_weighted_score += (vote.vote * vote.weight)
            total_weight += vote.weight
        
        # Normalize score to be between -1 and 1 roughly, or just use raw sum logic
        # Here we use a weighted average approach for simplicity
        final_score = total_weighted_score / total_weight if total_weight > 0 else 0

        return Consensus(
            final_score=final_score,
            approved=final_score > self.threshold,
            votes=votes
        )
