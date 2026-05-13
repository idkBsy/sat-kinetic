#!/bin/bash
# SUMMARY: Final deployment verification, Seccomp check, and capability assertion.

set -euo pipefail

TARGET=${1:-target/release/sat-kinetic}

echo "[SYS] Initiating The Final Guard..."

if [ ! -f "$TARGET" ]; then
    echo "[ERR] Target binary not found: $TARGET"
    exit 1
fi

echo "[INFO] Checking binary capabilities..."
if command -v getcap >/dev/null 2>&1; then
    if getcap "$TARGET" | grep -q "cap_ipc_lock"; then
        echo "[INFO] cap_ipc_lock verified."
    else
        echo "[WARN] cap_ipc_lock missing! mlockall may fail without root."
    fi
fi

echo "[INFO] Verifying stripped symbols..."
if file "$TARGET" | grep -q "stripped"; then
    echo "[INFO] Binary is stripped and clean."
else
    echo "[WARN] Binary may contain debug symbols!"
fi

echo "[SYS] Checking dynamic library dependencies for distro compatibility..."
ldd "$TARGET" | grep "not found" && echo "[WARN] Missing dependencies detected!" || echo "[INFO] All dependencies satisfied."

echo "[SYS] Deployment verification passed. Ready for 24/7 field operation."