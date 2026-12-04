#!/usr/bin/env python3
"""P08 POC — shared structured audit record writer.

NOT the real daemon audit sink (daemon doesn't exist yet, M0 is docs-only).
Minimal stand-in so every deny decision across all 6 channels (MCP, network,
subprocess, file, browser, archive) is written in the same JSON shape, per
docs/engineering/security-observability.md ("Audit before/after and actor";
structured tracing fields) and the field set the PO asked for:
actor/scope/capability/decision/time.

sandbox-exec itself has no structured audit output (it prints an unstructured
message to stderr, or just aborts — see P08.md mục 0/2-4). For those channels
this module is called by the calling script *after* capturing sandbox-exec's
raw stderr/exit code, wrapping it into the same structured record (field
raw_stderr carries the original text, truncated).
"""
import json
import os
import time

AUDIT_LOG_DEFAULT = os.path.join(os.path.dirname(__file__), "..", "logs", "audit.jsonl")


def audit(channel: str, actor: str, scope: str, capability: str, decision: str,
          reason: str = "", raw_stderr: str = "", log_path: str = None) -> dict:
    assert decision in ("allow", "deny")
    entry = {
        "ts": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "channel": channel,       # mcp | network | subprocess | file | browser | archive
        "actor": actor,           # which POC harness / simulated principal made the call
        "scope": scope,           # project/vault scope the action was attempted under
        "capability": capability, # the capability/action being gated
        "decision": decision,     # allow | deny
        "reason": reason,
    }
    if raw_stderr:
        entry["raw_stderr"] = raw_stderr[:500]
    path = log_path or AUDIT_LOG_DEFAULT
    with open(path, "a") as f:
        f.write(json.dumps(entry) + "\n")
    return entry


if __name__ == "__main__":
    import sys
    print(json.dumps(audit("test", "poc-self-test", "project:poc", "noop", "deny", "self-test")))
    sys.exit(0)
