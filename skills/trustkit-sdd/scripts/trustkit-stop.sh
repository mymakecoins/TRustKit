#!/usr/bin/env bash
# TRustKit Stop Hook Integration for Claude Code & Agent Harnesses
# Verifies .trustkit/state.db for open in_progress tasks before ending a turn.

set -euo pipefail

PAYLOAD=$(cat || true)

if [ ! -f ".trustkit/state.db" ]; then
    exit 0
fi

TRUSTKIT_BIN=$(command -v trustkit 2>/dev/null || command -v tk 2>/dev/null || echo "${HOME}/.local/bin/trustkit")
if [ ! -x "$TRUSTKIT_BIN" ]; then
    exit 0
fi

STOP_ACTIVE=$(python3 -c '
import sys, json
try:
    data = json.loads(sys.argv[1]) if len(sys.argv) > 1 and sys.argv[1] else {}
    print("1" if data.get("stop_hook_active") else "0")
except Exception:
    print("0")
' "$PAYLOAD")

if [ "$STOP_ACTIVE" = "1" ]; then
    OUTPUT=$("$TRUSTKIT_BIN" hook stop --stop-hook-active --json 2>/dev/null || true)
else
    OUTPUT=$("$TRUSTKIT_BIN" hook stop --json 2>/dev/null || true)
fi

if [ -z "$OUTPUT" ]; then
    exit 0
fi

python3 -c '
import sys, json
try:
    data = json.loads(sys.argv[1])
except Exception:
    sys.exit(0)
if data.get("decision") == "block":
    print(json.dumps({
        "decision": "block",
        "reason": data.get("reason", "Active TRustKit task is still in_progress.")
    }))
' "$OUTPUT"
