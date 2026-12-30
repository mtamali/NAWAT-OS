#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ISO_PATH="${1:-${REPO_ROOT}/iso-builder/out/nawat-os-0.1-desktop-amd64.iso}"
VM_NAME="${NAWAT_VBOX_NAME:-NAWAT-OS-0.1}"
MEMORY_MB="${NAWAT_VBOX_MEM_MB:-4096}"
CPUS="${NAWAT_VBOX_CPUS:-4}"
DISK_MB="${NAWAT_VBOX_DISK_MB:-25600}"
DISK_PATH="${REPO_ROOT}/iso-builder/out/${VM_NAME}.vdi"

if ! command -v VBoxManage >/dev/null 2>&1; then
    echo "ERROR: VirtualBox (VBoxManage) not found. Install virtualbox or use scripts/run-iso-qemu.sh." >&2
    exit 1
fi

if [[ ! -f "${ISO_PATH}" ]]; then
    echo "ERROR: ISO not found at ${ISO_PATH}" >&2
    echo "Build it first with: sudo ./scripts/build-iso.sh" >&2
    exit 1
fi

if ! VBoxManage showvminfo "${VM_NAME}" >/dev/null 2>&1; then
    echo "==> Creating VirtualBox VM '${VM_NAME}' (UEFI, ${MEMORY_MB}MB RAM, ${CPUS} CPUs)"
    VBoxManage createvm --name "${VM_NAME}" --ostype "Debian_64" --register
    VBoxManage modifyvm "${VM_NAME}" \
        --memory "${MEMORY_MB}" \
        --cpus "${CPUS}" \
        --firmware efi \
        --vram 128 \
        --graphicscontroller vmsvga \
        --audio-enabled on \
        --nic1 nat \
        --boot1 dvd --boot2 disk --boot3 none --boot4 none

    if [[ ! -f "${DISK_PATH}" ]]; then
        VBoxManage createmedium disk --filename "${DISK_PATH}" --size "${DISK_MB}" --format VDI
    fi

    VBoxManage storagectl "${VM_NAME}" --name "SATA" --add sata --controller IntelAhci
    VBoxManage storageattach "${VM_NAME}" --storagectl "SATA" --port 0 --device 0 --type hdd --medium "${DISK_PATH}"
    VBoxManage storageattach "${VM_NAME}" --storagectl "SATA" --port 1 --device 0 --type dvddrive --medium "${ISO_PATH}"
else
    echo "==> Reusing existing VirtualBox VM '${VM_NAME}'"
fi

echo "==> Starting VirtualBox VM '${VM_NAME}'"
exec VBoxManage startvm "${VM_NAME}" --type gui
