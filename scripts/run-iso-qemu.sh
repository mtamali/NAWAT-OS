#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ISO_PATH="${1:-${REPO_ROOT}/iso-builder/out/nawat-os-0.1-desktop-amd64.iso}"
MEMORY="${NAWAT_ISO_MEM:-4096M}"
CPUS="${NAWAT_ISO_CPUS:-4}"
OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS_4M.fd"
OVMF_VARS_WORK="${REPO_ROOT}/iso-builder/out/OVMF_VARS.fd"

if [[ ! -f "${ISO_PATH}" ]]; then
    echo "ERROR: ISO not found at ${ISO_PATH}" >&2
    echo "Build it first with: sudo ./scripts/build-iso.sh" >&2
    exit 1
fi

if [[ ! -f "${OVMF_CODE}" || ! -f "${OVMF_VARS_SRC}" ]]; then
    echo "ERROR: OVMF UEFI firmware not found under /usr/share/OVMF/" >&2
    exit 1
fi

mkdir -p "$(dirname "${OVMF_VARS_WORK}")"
if [[ ! -f "${OVMF_VARS_WORK}" ]]; then
    cp "${OVMF_VARS_SRC}" "${OVMF_VARS_WORK}"
fi

KVM_ARGS=()
if [[ -r /dev/kvm && -w /dev/kvm ]]; then
    KVM_ARGS=(-enable-kvm -cpu host)
fi

echo "==> Booting ${ISO_PATH} in QEMU (UEFI / OVMF, ${MEMORY} RAM, ${CPUS} CPUs)"
exec qemu-system-x86_64 \
    "${KVM_ARGS[@]}" \
    -m "${MEMORY}" \
    -smp "${CPUS}" \
    -drive "if=pflash,format=raw,readonly=on,file=${OVMF_CODE}" \
    -drive "if=pflash,format=raw,file=${OVMF_VARS_WORK}" \
    -cdrom "${ISO_PATH}" \
    -boot d \
    -vga virtio \
    -netdev user,id=net0 \
    -device virtio-net-pci,netdev=net0
