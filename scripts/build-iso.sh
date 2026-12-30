#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILDER_DIR="${REPO_ROOT}/iso-builder"
WORK_DIR="${BUILDER_DIR}/work"
OUT_DIR="${BUILDER_DIR}/out"
OUT_ISO="${OUT_DIR}/nawat-os-0.1-desktop-amd64.iso"

if [[ "${EUID}" -ne 0 ]]; then
    echo "ERROR: live-build must run as root." >&2
    echo "Run: sudo ./scripts/build-iso.sh" >&2
    exit 1
fi

for cmd in lb debootstrap xorriso; do
    if ! command -v "${cmd}" >/dev/null 2>&1; then
        echo "ERROR: Missing required tool: ${cmd}" >&2
        exit 1
    fi
done

mkdir -p "${WORK_DIR}" "${OUT_DIR}"

echo "==> Syncing NAWAT OS live-build configuration into ${WORK_DIR}"
mkdir -p "${WORK_DIR}/auto" "${WORK_DIR}/config"
cp -a "${BUILDER_DIR}/auto/." "${WORK_DIR}/auto/"
cp -a "${BUILDER_DIR}/config/." "${WORK_DIR}/config/"
chmod +x "${WORK_DIR}/auto/config"
chmod +x "${WORK_DIR}/config/hooks/"*.chroot

cd "${WORK_DIR}"
echo "==> Running lb clean & lb config"
lb clean --purge || true
lb config

echo "==> Running lb build (downloads Debian packages; requires internet access)"
lb build

BUILT_ISO="$(find "${WORK_DIR}" -maxdepth 1 -name '*.iso' | head -n 1 || true)"
if [[ -z "${BUILT_ISO}" ]]; then
    echo "ERROR: lb build finished but no .iso image was found in ${WORK_DIR}" >&2
    exit 1
fi

mv -f "${BUILT_ISO}" "${OUT_ISO}"
echo "==> Built ISO: ${OUT_ISO} ($(du -h "${OUT_ISO}" | cut -f1))"
echo "==> Next: ./scripts/run-iso-qemu.sh"
