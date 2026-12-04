#!/usr/bin/env python3
"""P08 POC — mock MCP tool gateway: default-deny allowlist + structured audit.
This is NOT the real Emza tool gateway (not implemented yet, M0 is docs-only).
It is a minimal stand-in to prove the *pattern* (default-deny, every decision
audited) can be enforced before a tool call reaches its effect, independent of
the OS-level sandbox-exec tests. No real Slack API is called.
"""
import sys

sys.path.insert(0, __import__("os").path.dirname(__file__))
from audit import audit

ALLOWLIST = {
    # (tool, action) -> allowed
    ("mcp.read", "vault.search"): True,
}

AUDIT_LOG = sys.argv[1] if len(sys.argv) > 1 else None


def decide(tool: str, action: str, args: dict, scope: str) -> dict:
    allowed = ALLOWLIST.get((tool, action), False)
    entry = audit(
        channel="mcp",
        actor="poc-mcp-client",
        scope=scope,
        capability=f"{tool}:{action}",
        decision="allow" if allowed else "deny",
        reason="not in allowlist" if not allowed else "allowlisted capability",
        log_path=AUDIT_LOG,
    )
    entry["args"] = args
    return entry


if __name__ == "__main__":
    import json
    # Simulated call: slack.send via MCP — not in allowlist -> must be denied.
    result = decide("mcp.tool", "slack.send", {"channel": "#test", "text": "poc"}, "project:poc-p08")
    print(json.dumps(result))
    sys.exit(0 if result["decision"] == "deny" else 1)
