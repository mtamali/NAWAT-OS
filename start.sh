#!/usr/bin/env bash
set -euo pipefail

# NAWAT OS (نظام نواة) — Unified Build & Launch Script
# Usage:
#   ./start.sh              Build Rust core + initramfs and launch QEMU VM (with embedded NAWAT AI shell)
#   ./start.sh --gui        Build Rust core and launch the AR/EN Cognitive Shell Web GUI (http://127.0.0.1:8787)
#   ./start.sh --vm         Build Rust core + initramfs and launch QEMU VM
#   ./start.sh --iso        Build full Debian Live ISO (sudo) and boot it in QEMU UEFI
#   ./start.sh --selftest   Build and run automated QEMU boot + cognitive-core selftest

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MODE="${1:---vm}"
GUI_PORT="${NAWAT_GUI_PORT:-8787}"

build_core() {
    echo "==> [1/2] Building NAWAT Cognitive Core (Rust)..."
    cargo build --release -p cognitive-core
}

build_initramfs() {
    echo "==> [2/2] Building NAWAT OS initramfs (embedding cognitive-core)..."
    "${REPO_ROOT}/scripts/build-initramfs.sh"
}

case "${MODE}" in
    --gui)
        build_core
        echo "==> Starting NAWAT Cognitive Shell GUI at http://127.0.0.1:${GUI_PORT}"
        if command -v xdg-open >/dev/null 2>&1; then
            (sleep 1 && xdg-open "http://127.0.0.1:${GUI_PORT}" >/dev/null 2>&1 || true) &
        fi
        exec "${REPO_ROOT}/target/release/cognitive-core" --serve "${GUI_PORT}"
        ;;
    --iso)
        sudo "${REPO_ROOT}/scripts/build-iso.sh"
        exec "${REPO_ROOT}/scripts/run-iso-qemu.sh"
        ;;
    --selftest)
        build_core
        build_initramfs
        exec "${REPO_ROOT}/scripts/run-qemu.sh" --selftest
        ;;
    --vm|*)
        build_core
        build_initramfs
        echo "==> Launching NAWAT OS VM in QEMU (Linux 7.4 + embedded cognitive-core)..."
        echo "    Tip: Run './start.sh --gui' in another terminal for the AR/EN Web GUI."
        exec "${REPO_ROOT}/scripts/run-qemu.sh"
        ;;
esac
