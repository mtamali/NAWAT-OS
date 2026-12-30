# NAWAT OS Live ISO Builder (Phase 2 / Gate G2)

Debian `live-build` configuration for **NAWAT OS 0.1 Desktop** (`amd64`, UEFI, KDE Plasma on Wayland, Arabic-first `ar_DZ.UTF-8` profile).

## Layout

- `auto/config` — `lb config` wrapper (`Debian trixie`, `iso-hybrid`, Algeria boot defaults)
- `config/package-lists/nawat-core.list.chroot` — Base system, PipeWire, AppArmor, LUKS2, Flatpak, Calamares
- `config/package-lists/nawat-desktop.list.chroot` — KDE Plasma (Wayland), SDDM, core apps
- `config/package-lists/nawat-arabic.list.chroot` — Noto Sans/Naskh Arabic, Amiri, Hunspell (`ar`/`fr`/`en`), HarfBuzz, FriBidi
- `config/hooks/0100-nawat-branding.chroot` — `/etc/os-release`, hostname, `/etc/issue`
- `config/hooks/0200-nawat-arabic-locale.chroot` — `ar_DZ.UTF-8` / `fr_DZ.UTF-8` / `en_US.UTF-8`, `Africa/Algiers`, `ara,fr` keyboard layouts
- `config/includes.chroot/etc/xdg/kdeglobals` — Default KDE font (`Noto Sans Arabic`) & locale preference
- `config/includes.chroot/etc/calamares/branding/nawat/branding.desc` — Calamares installer branding

## Build & Test (requires `sudo` and internet access)

```bash
# Build the hybrid UEFI Live ISO (~20-40 min depending on bandwidth)
sudo ./scripts/build-iso.sh

# Boot the resulting ISO in QEMU with OVMF UEFI firmware
./scripts/run-iso-qemu.sh
```

> **Note:** Build artifacts under `iso-builder/work/` and `iso-builder/out/` are gitignored.
