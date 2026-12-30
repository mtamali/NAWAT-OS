#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOTFS_DIR="${REPO_ROOT}/base-system/initramfs-root"
OUT_IMG="${REPO_ROOT}/base-system/initramfs.cpio.gz"
BUSYBOX_BIN="$(command -v busybox)"

if [[ -z "${BUSYBOX_BIN}" ]]; then
    echo "ERROR: busybox not found. Install busybox-static." >&2
    exit 1
fi

echo "==> Building NAWAT OS minimal initramfs using ${BUSYBOX_BIN}"
rm -rf "${ROOTFS_DIR}"
mkdir -p "${ROOTFS_DIR}"/{bin,sbin,etc,proc,sys,dev,tmp,var/log,usr/bin,usr/sbin}

cp "${BUSYBOX_BIN}" "${ROOTFS_DIR}/bin/busybox"
chmod 755 "${ROOTFS_DIR}/bin/busybox"

# Install common busybox applets as symlinks
for applet in sh ash ls cat echo mount umount mkdir rmdir rm cp mv ln chmod chown \
              uname hostname dmesg ps kill sleep grep sed awk cut head tail wc \
              id whoami clear poweroff reboot halt env free df find touch date \
              setsid cttyhack; do
    ln -sf /bin/busybox "${ROOTFS_DIR}/bin/${applet}"
done

cat > "${ROOTFS_DIR}/etc/os-release" <<'EOF'
NAME="NAWAT OS"
PRETTY_NAME="NAWAT OS 0.1-dev (نظام نواة)"
ID=nawat
ID_LIKE=debian
VERSION="0.1-dev"
VERSION_ID="0.1"
HOME_URL="https://github.com/mtamali/NAWAT-OS"
SUPPORT_URL="https://github.com/mtamali/NAWAT-OS/issues"
EOF

cat > "${ROOTFS_DIR}/etc/hostname" <<'EOF'
nawat-os
EOF

cat > "${ROOTFS_DIR}/init" <<'EOF'
#!/bin/sh
export PATH=/bin:/sbin:/usr/bin:/usr/sbin
export LANG=C.UTF-8

mount -t proc none /proc
mount -t sysfs none /sys
mount -t devtmpfs none /dev 2>/dev/null || true

hostname -F /etc/hostname 2>/dev/null || hostname nawat-os

echo ""
echo "================================================================"
echo "  NAWAT OS / نظام نواة — Phase 1 Minimal Boot (G1)"
echo "  Arabic-native Linux operating system | Algeria • Open Source"
echo "================================================================"
echo "Kernel : $(uname -srmo)"
echo "Host   : $(hostname)"
echo "OS     : $(grep '^PRETTY_NAME=' /etc/os-release | cut -d= -f2- | tr -d '\"')"
echo "Init   : PID $$ ($(readlink -f /proc/1/exe 2>/dev/null || echo /init))"
echo "----------------------------------------------------------------"

if grep -q 'nawat.selftest=1' /proc/cmdline; then
    echo "[G1 SELFTEST] Mounting check: /proc=$(test -f /proc/version && echo OK || echo FAIL) /sys=$(test -d /sys/kernel && echo OK || echo FAIL)"
    echo "[G1 SELFTEST] Memory: $(free -m | awk '/Mem:/ {print $2" MB total, "$3" MB used"}')"
    echo "[G1 SELFTEST] Kernel cmdline: $(cat /proc/cmdline)"
    echo "[G1 SELFTEST] PASS — NAWAT OS kernel booted to userspace successfully."
    poweroff -f
    sleep 1
    echo "[G1 SELFTEST] WARNING: poweroff -f did not exit immediately."
    exit 0
fi

echo "Type 'poweroff -f' to exit QEMU."
echo ""
if [ -x /bin/setsid ] && [ -x /bin/cttyhack ]; then
    exec /bin/setsid /bin/cttyhack /bin/sh
fi
exec /bin/sh
EOF

chmod 755 "${ROOTFS_DIR}/init"

(
    cd "${ROOTFS_DIR}"
    find . -print0 | cpio --null -ov --format=newc 2>/dev/null | gzip -9 > "${OUT_IMG}"
)

echo "==> Built ${OUT_IMG} ($(du -h "${OUT_IMG}" | cut -f1))"
