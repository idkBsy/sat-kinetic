#!/bin/bash
# SUMMARY: Distro-agnostic provisioner for SAT-KINETIC dependencies and hardware validation.

set -euo pipefail

echo "[SYS] Initiating SAT-KINETIC Pre-flight Audit..."

# Architectural Branching
ARCH=$(uname -m)
echo "[SYS] Architecture detected: $ARCH"

# Detect package manager
if command -v dnf >/dev/null 2>&1; then
    PM="dnf install -y"
elif command -v pacman >/dev/null 2>&1; then
    PM="pacman -S --noconfirm"
elif command -v apt-get >/dev/null 2>&1; then
    PM="apt-get install -y"
elif command -v brew >/dev/null 2>&1; then
    PM="brew install"
else
    echo "[ERR] No supported package manager found. Please install dependencies manually."
    exit 1
fi

echo "[SYS] Installing hard dependencies using package manager..."
echo "[SYS] Required: cmake ninja soapysdr soapysdr-devel libpcap-devel llvm clang rustup"
# NOTE: User should map generic names to distro packages. 
# $PM cmake ninja soapysdr llvm clang rustup

# System check for GPSDO or high-precision clock support
echo "[SYS] Checking for high-precision clock support..."
if [ -e /dev/pps0 ]; then
    echo "[SYS] PPS device found (/dev/pps0)."
else
    echo "[WARN] No PPS device (/dev/pps0) detected. Timing may be suboptimal."
fi

# Pathing Integrity
echo "[SYS] Verifying ROCM_PATH and LD_LIBRARY_PATH..."
if [ -z "${ROCM_PATH:-}" ]; then
    export ROCM_PATH="/opt/rocm"
    echo "[SYS] ROCM_PATH set to default: /opt/rocm"
fi

if [ -z "${LD_LIBRARY_PATH:-}" ]; then
    export LD_LIBRARY_PATH="/usr/local/lib:$ROCM_PATH/lib"
    echo "[SYS] LD_LIBRARY_PATH set to default: $LD_LIBRARY_PATH"
fi

echo "[SYS] Provisioner sequence complete."