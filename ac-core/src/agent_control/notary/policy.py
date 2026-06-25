# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Emir Ataide

"""
Agent Control - Policy Loader
Loads YAML policy files and formats them for injection into the LLM System Prompt.
"""

import os
import logging
import yaml
from typing import Optional, Dict, Any
from pathlib import Path

logger = logging.getLogger("onefend.policy")


def _sanitize_xml(text: str) -> str:
    """Escape XML special characters to prevent prompt injection."""
    return (text
        .replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
        .replace("'", "&apos;"))


class PolicyLoader:
    """Loads and caches agent policies from YAML files."""

    def __init__(self, policies_dir: Optional[str] = None):
        if policies_dir:
            self.policies_dir = Path(policies_dir)
        elif os.getenv("AC_POLICIES_DIR"):
            self.policies_dir = Path(os.getenv("AC_POLICIES_DIR"))
        else:
            # Walk up from current file to find the 'policies' directory
            # This handles both "run from src/" and "run from project root"
            search = Path(__file__).parent.resolve()
            found = False
            for _ in range(8):  # Max 8 levels up
                candidate = search / "policies"
                if candidate.exists() and candidate.is_dir():
                    self.policies_dir = candidate
                    found = True
                    break
                search = search.parent
            if not found:
                # Absolute fallback
                self.policies_dir = Path(__file__).parent.parent.parent.parent / "policies"

        self._cache: Dict[str, Dict[str, Any]] = {}
        logger.info("[PolicyLoader] Policies directory: %s", self.policies_dir)

    def load(self, policy_name: str) -> Optional[Dict[str, Any]]:
        """Load a policy by name. Returns None if not found."""
        # Check cache first
        if policy_name in self._cache:
            return self._cache[policy_name]

        # Build file path (sanitize to prevent path traversal)
        safe_name = policy_name.replace("/", "").replace("..", "").replace("\\", "")
        policy_file = self.policies_dir / f"{safe_name}.yaml"

        if not policy_file.exists():
            logger.warning("[PolicyLoader] Policy file not found: %s", policy_file)
            return None

        try:
            with open(policy_file, "r") as f:
                policy = yaml.safe_load(f)

            # Validate structure
            if not isinstance(policy, dict):
                logger.warning("[PolicyLoader] Invalid policy format in %s", policy_file)
                return None

            # Only 'name' and 'context' are required.
            # 'role', 'description', and 'rules' are optional.
            required_fields = ["name", "context"]
            for field in required_fields:
                if field not in policy:
                    logger.warning("[PolicyLoader] Missing required field '%s' in %s", field, policy_file)
                    return None

            # Cache it
            self._cache[policy_name] = policy
            logger.info("[PolicyLoader] Loaded policy: %s (Role: %s)", policy['name'], policy.get('role', 'Not specified'))
            return policy

        except yaml.YAMLError as e:
            logger.error("[PolicyLoader] YAML parse error in %s: %s", policy_file, e)
            return None
        except Exception as e:
            logger.error("[PolicyLoader] Error loading %s: %s", policy_file, e)
            return None

    def format_for_prompt(self, policy_name: str) -> Optional[str]:
        """
        Load a policy and format it as XML for injection into the System Prompt.
        XML tags are more token-efficient and resistant to prompt injection.
        """
        policy = self.load(policy_name)
        if not policy:
            return None

        parts = []
        parts.append(f'<policy name="{_sanitize_xml(policy["name"])}">')

        if "role" in policy:
            parts.append(f"<role>{_sanitize_xml(policy['role'])}</role>")

        if "description" in policy:
            desc = policy["description"].strip()
            parts.append(f"<description>{_sanitize_xml(desc)}</description>")

        # Rules block (optional)
        rules = policy.get("rules", {})
        allow_rules = rules.get("allow", []) if rules else []
        deny_rules = rules.get("deny", []) if rules else []

        if allow_rules or deny_rules:
            parts.append("<rules>")
            if allow_rules:
                parts.append("<allow>" + ",".join(_sanitize_xml(r) for r in allow_rules) + "</allow>")
            if deny_rules:
                parts.append("<deny>" + ",".join(_sanitize_xml(r) for r in deny_rules) + "</deny>")
            parts.append("</rules>")

        # Context (the core — always present)
        context = policy.get("context", "").strip()
        if context:
            parts.append(f"<context>{_sanitize_xml(context)}</context>")

        parts.append("</policy>")
        return "\n".join(parts)

    def list_policies(self) -> list:
        """List all available policy names."""
        if not self.policies_dir.exists():
            return []

        policies = []
        for f in self.policies_dir.glob("*.yaml"):
            # Skip files starting with _ (templates, examples)
            if not f.stem.startswith("_"):
                policies.append(f.stem)
        return sorted(policies)
