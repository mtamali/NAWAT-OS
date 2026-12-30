#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KERNEL_DIR="${REPO_ROOT}/kernel/linux-7.4"
CONFIG_SRC="${REPO_ROOT}/kernel/configs/nawat-x86_64.config"
JOBS="${NAWAT_JOBS:-$(nproc)}"

if [[ ! -d "${KERNEL_DIR}" ]]; then
    echo "ERROR: Kernel source not found at ${KERNEL_DIR}" >&2
    echo "Download and GPG-verify linux-7.4.tar.xz into kernel/ first (see Section 09 of the design brief)." >&2
    exit 1
fi

if [[ -f "${CONFIG_SRC}" ]]; then
    echo "==> Syncing kernel config from ${CONFIG_SRC}"
    cp "${CONFIG_SRC}" "${KERNEL_DIR}/.config"
fi

echo "==> Building NAWAT OS Linux kernel (${JOBS} jobs)"
make -C "${KERNEL_DIR}" -j"${JOBS}" bzImage

echo "==> Kernel ready: ${KERNEL_DIR}/arch/x86/boot/bzImage"
