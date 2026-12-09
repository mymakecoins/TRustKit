#!/usr/bin/env bash
# TRustKit UserPromptSubmit Hook Integration for Claude Code & Agent Harnesses
# Reinjects ultra-lean operational focus and recent error notes to prevent context rot.

set -euo pipefail

cat >/dev/null || true

if [ ! -f ".trustkit/state.db" ]; then
    exit 0
fi

TRUSTKIT_BIN=$(command -v trustkit 2>/dev/null || command -v tk 2>/dev/null || echo "${HOME}/.local/bin/trustkit")
if [ ! -x "$TRUSTKIT_BIN" ]; then
    exit 0
fi

OUTPUT=$("$TRUSTKIT_BIN" hook prompt-submit --json 2>/dev/null || true)
if [ -z "$OUTPUT" ]; then
    exit 0
fi

python3 -c '
import sys, json
try:
    data = json.loads(sys.argv[1])
except Exception:
    sys.exit(0)
if data.get("has_active_cycle") and data.get("additional_context"):
    print(json.dumps({
        "hookSpecificOutput": {
            "hookEventName": "UserPromptSubmit",
            "additionalContext": data["additional_context"]
        }
    }))
' "$OUTPUT"
