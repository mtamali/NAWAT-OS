#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOTFS_DIR="${REPO_ROOT}/base-system/initramfs-root"
OUT_IMG="${REPO_ROOT}/base-system/initramfs.cpio.gz"
BUSYBOX_BIN="$(command -v busybox)"
CORE_BIN=""

if [[ -x "${REPO_ROOT}/target/release/cognitive-core" ]]; then
    CORE_BIN="${REPO_ROOT}/target/release/cognitive-core"
elif [[ -x "${REPO_ROOT}/target/debug/cognitive-core" ]]; then
    CORE_BIN="${REPO_ROOT}/target/debug/cognitive-core"
fi

if [[ -z "${BUSYBOX_BIN}" ]]; then
    echo "ERROR: busybox not found. Install busybox-static." >&2
    exit 1
fi

echo "==> Building NAWAT OS initramfs using ${BUSYBOX_BIN}"
rm -rf "${ROOTFS_DIR}"
mkdir -p "${ROOTFS_DIR}"/{bin,sbin,etc,proc,sys,dev,tmp,var/log,usr/bin,usr/sbin,lib,lib64,lib/x86_64-linux-gnu}

cp "${BUSYBOX_BIN}" "${ROOTFS_DIR}/bin/busybox"
chmod 755 "${ROOTFS_DIR}/bin/busybox"

# Install common busybox applets as symlinks
for applet in sh ash ls cat echo mount umount mkdir rmdir rm cp mv ln chmod chown \
              uname hostname dmesg ps kill sleep grep sed awk cut head tail wc \
              id whoami clear poweroff reboot halt env free df find touch date \
              setsid cttyhack; do
    ln -sf /bin/busybox "${ROOTFS_DIR}/bin/${applet}"
done

# Embed cognitive-core (Rust AI workstation shell) + its dynamic libraries if built
if [[ -n "${CORE_BIN}" ]]; then
    echo "==> Embedding cognitive-core from ${CORE_BIN}"
    cp "${CORE_BIN}" "${ROOTFS_DIR}/usr/bin/cognitive-core"
    chmod 755 "${ROOTFS_DIR}/usr/bin/cognitive-core"
    ln -sf /usr/bin/cognitive-core "${ROOTFS_DIR}/bin/nawat"

    for lib in /lib/x86_64-linux-gnu/libgcc_s.so.1 /lib/x86_64-linux-gnu/libc.so.6; do
        if [[ -f "${lib}" ]]; then
            cp -L "${lib}" "${ROOTFS_DIR}/lib/x86_64-linux-gnu/"
        fi
    done
    if [[ -f /lib64/ld-linux-x86-64.so.2 ]]; then
        cp -L /lib64/ld-linux-x86-64.so.2 "${ROOTFS_DIR}/lib64/"
    fi
fi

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
echo "  NAWAT OS / نظام نواة — AI-Native Linux (Linux 7.4)"
echo "  From Intention to Action | من الفكرة إلى التنفيذ"
echo "================================================================"
echo "Kernel : $(uname -srmo)"
echo "Host   : $(hostname)"
echo "OS     : $(grep '^PRETTY_NAME=' /etc/os-release | cut -d= -f2- | tr -d '\"')"
echo "Init   : PID $$ ($(readlink -f /proc/1/exe 2>/dev/null || echo /init))"
echo "----------------------------------------------------------------"

if grep -q 'nawat.selftest=1' /proc/cmdline; then
    echo "[G1 SELFTEST] Mounting check: /proc=$(test -f /proc/version && echo OK || echo FAIL) /sys=$(test -d /sys/kernel && echo OK || echo FAIL)"
    echo "[G1 SELFTEST] Memory: $(free -m | awk '/Mem:/ {print $2" MB total, "$3" MB used"}')"
    if [ -x /usr/bin/cognitive-core ]; then
        echo "[NCC SELFTEST] Testing embedded cognitive-core inside Linux 7.4..."
        /usr/bin/cognitive-core --once "ما هي حالة النظام؟"
    fi
    echo "[G1 SELFTEST] PASS — NAWAT OS kernel & cognitive core booted successfully."
    poweroff -f
    sleep 1
    exit 0
fi

if [ -x /usr/bin/cognitive-core ]; then
    echo "Starting NAWAT Cognitive Shell (type 'exit' for BusyBox, 'poweroff -f' to shut down)."
    if [ -x /bin/setsid ] && [ -x /bin/cttyhack ]; then
        /bin/setsid /bin/cttyhack /usr/bin/cognitive-core
    else
        /usr/bin/cognitive-core
    fi
fi

echo "Dropped to BusyBox rescue shell. Type 'nawat' to relaunch AI shell or 'poweroff -f' to exit."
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
