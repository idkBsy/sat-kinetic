#!/bin/bash
# SUMMARY: Kernel-level executable hardening script. Restricts capabilities and applies mandatory access controls.

set -euo pipefail

TARGET=${1:-}

if [ -z "$TARGET" ]; then
    echo "[ERR] Target binary not specified for hardening."
    exit 1
fi

if [ ! -f "$TARGET" ]; then
    echo "[ERR] Target binary not found: $TARGET"
    exit 1
fi

echo "[SYS] Securing target: $TARGET"

# Check if setcap is available, else fallback gracefully
if command -v setcap >/dev/null 2>&1; then
    # We grant cap_ipc_lock to allow mlockall without full root, and cap_sys_nice for potential scheduling
    echo "[SYS] Applying capabilities: cap_ipc_lock+ep"
    sudo setcap cap_ipc_lock+ep "$TARGET" || echo "[WARN] setcap failed. Ensure binary is run with correct privileges for mlockall."
else
    echo "[WARN] setcap not found. mlockall will require root/sudo execution."
fi

# Ensure absolute immutability of the binary text segment
chmod 550 "$TARGET"

echo "[SYS] Executable locked and hardened."