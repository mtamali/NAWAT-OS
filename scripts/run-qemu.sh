#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BZIMAGE="${NAWAT_BZIMAGE:-${REPO_ROOT}/kernel/linux-7.4/arch/x86/boot/bzImage}"
INITRAMFS="${NAWAT_INITRAMFS:-${REPO_ROOT}/base-system/initramfs.cpio.gz}"
MEMORY="${NAWAT_MEM:-1024M}"
CPUS="${NAWAT_CPUS:-2}"
APPEND="console=ttyS0 panic=5"

if [[ "${1:-}" == "--selftest" ]]; then
    APPEND="${APPEND} nawat.selftest=1 quiet"
fi

if [[ ! -f "${BZIMAGE}" ]]; then
    echo "ERROR: Kernel image not found at ${BZIMAGE}" >&2
    exit 1
fi

if [[ ! -f "${INITRAMFS}" ]]; then
    echo "ERROR: Initramfs not found at ${INITRAMFS}. Run scripts/build-initramfs.sh first." >&2
    exit 1
fi

echo "==> Booting NAWAT OS in QEMU (bzImage=$(du -h "${BZIMAGE}" | cut -f1), initramfs=$(du -h "${INITRAMFS}" | cut -f1))"
exec qemu-system-x86_64 \
    -kernel "${BZIMAGE}" \
    -initrd "${INITRAMFS}" \
    -m "${MEMORY}" \
    -smp "${CPUS}" \
    -append "${APPEND}" \
    -nographic \
    -no-reboot
