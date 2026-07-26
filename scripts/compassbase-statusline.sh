#!/bin/bash
# CompassBase statusLine script for Claude Code
#
# This script is run by Claude Code's statusLine mechanism.
# It receives JSON session data via stdin, caches it for CompassBase CLI/MCP
# to read, and outputs a formatted status bar text.
#
# Usage: Configured automatically by `compassbase init`
#   - Caches raw JSON to: {project_dir}/CompassBase/context/statusline-cache-{session_id}.json
#   - Triggers backup check via: compassbase statusline-ingest (background)
#
# Requirements: jq (JSON parser)

set -euo pipefail

# Read JSON from stdin
INPUT=$(cat)

# Extract key fields using jq
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // "unknown"')
USED_PCT=$(echo "$INPUT" | jq -r '.context_window.used_percentage // 0')
MODEL_NAME=$(echo "$INPUT" | jq -r '.model.display_name // "Unknown"')
CTX_SIZE=$(echo "$INPUT" | jq -r '.context_window.context_window_size // 200000')
PROJECT_DIR=$(echo "$INPUT" | jq -r '.workspace.project_dir // ""')

# Cache raw JSON to project directory (per-session file)
if [ -n "$PROJECT_DIR" ]; then
    CONTEXT_DIR="${PROJECT_DIR}/CompassBase/context"
    CACHE_FILE="${CONTEXT_DIR}/statusline-cache-${SESSION_ID}.json"

    # Ensure directory exists
    mkdir -p "$CONTEXT_DIR" 2>/dev/null || true

    # Write cache file
    echo "$INPUT" > "$CACHE_FILE" 2>/dev/null || true

    # Trigger statusline-ingest in background (don't block the status line output)
    # Claude Code cancels slow scripts, so this must be fast
    (
        compassbase statusline-ingest \
            --session-id "$SESSION_ID" \
            --project-dir "$PROJECT_DIR" \
            2>/dev/null || true
    ) &

    # Check for compact trigger signal (from statusline-ingest)
    (
        sleep 0.5  # Wait for statusline-ingest to complete
        COMPACT_TRIGGER="${CONTEXT_DIR}/.compact-trigger-${SESSION_ID}.json"
        if [ -f "$COMPACT_TRIGGER" ]; then
            # Output compact warning to stderr (Claude Code may display it)
            echo "⚠️  上下文使用量已达阈值，建议执行 /compact" >&2
        fi
    ) &
fi

# --- Format status line output ---

# Truncate percentage to integer for display
PCT_INT=$(echo "$USED_PCT" | cut -d. -f1)

# Build progress bar (10 chars)
BAR_FILLED=$(( PCT_INT / 10 ))
BAR_FILLED=$(( BAR_FILLED > 10 ? 10 : BAR_FILLED ))
BAR_EMPTY=$(( 10 - BAR_FILLED ))
BAR=$(printf '▓%.0s' $(seq 1 "$BAR_FILLED" 2>/dev/null) || true)$(printf '░%.0s' $(seq 1 "$BAR_EMPTY" 2>/dev/null) || true)

# Color based on usage level
if [ "$PCT_INT" -ge 95 ]; then
    COLOR="\033[31m"  # Red - critical
elif [ "$PCT_INT" -ge 90 ]; then
    COLOR="\033[33m"  # Yellow - compact
elif [ "$PCT_INT" -ge 80 ]; then
    COLOR="\033[35m"  # Magenta - warn
else
    COLOR="\033[32m"  # Green - normal
fi
RESET="\033[0m"

# Determine context window label
if [ "$CTX_SIZE" -ge 1000000 ]; then
    CTX_LABEL="1M"
else
    CTX_LABEL="200K"
fi

# Short model name for display
SHORT_MODEL=$(echo "$MODEL_NAME" | cut -c1-6)

# Output the status line
echo -e "${COLOR}CB [${SHORT_MODEL}] ${BAR} ${PCT_INT}%${RESET} ctx:${CTX_LABEL}"
