<p align="center">
  <img src="documentation/assets/nawat-os-logo.jpg" alt="NAWAT OS — نظام نواة (Concept 01)" width="520" />
</p>

<h1 align="center">NAWAT OS — نظام نواة</h1>

<p align="center">
  <strong>An AI-native, Arabic-native Linux operating system</strong><br />
  <em>From Intention to Action &bull; من الفكرة إلى التنفيذ</em><br />
  Algeria &bull; Arab world &bull; Open-source ecosystem
</p>

---

> **Status:** **Design 2.0 active — Cognitive Core v0.0.1 & Trust Layer implemented in Rust** (`cargo test --workspace`: 10/10 passed). Earlier kernel boot (`Linux 7.4.0` in QEMU) and Debian `live-build` ISO config remain available.

## Quick Start — `./start.sh`

Build and launch **NAWAT OS** (Linux `7.4.0` + embedded Rust `cognitive-core` AI shell) in QEMU with one command:

```bash
./start.sh              # Build release core + initramfs and boot VM into NAWAT> AI shell
./start.sh --gui        # Build and open the AR/EN Cognitive Shell Web GUI (http://127.0.0.1:8787)
./start.sh --selftest   # Automated QEMU boot + embedded Arabic cognitive-core check
./start.sh --iso        # Build full Debian Live ISO (sudo) and boot in QEMU UEFI
```

Run the unit tests covering Trust Layer risk tiers (0–6) and Arabic/English intent recognition:

```bash
cargo test --workspace
```

Start the **RTL/LTR Cognitive Shell Web UI** (chat + GenUI cards + NTL risk-tier approval buttons):

```bash
cargo run -p cognitive-core -- --serve 8787
# Open http://127.0.0.1:8787
```

Or start the interactive CLI shell (supports Arabic, French, English):

```bash
cargo run -p cognitive-core
```

Or run a single prompt non-interactively:

```bash
cargo run -p cognitive-core -- --once "ما هي حالة النظام؟"
cargo run -p cognitive-core -- --once "خريطة بشار للمياه الجوفية"
cargo run -p cognitive-core -- --once "format disk /dev/sda"
```

See [`documentation/ARCHITECTURE_2_0.md`](documentation/ARCHITECTURE_2_0.md) for the full Design 2.0 layered architecture and risk tiers.

### Phase 1 / G1 Kernel Boot Test (Legacy Track)

Build the minimal BusyBox initramfs and run the automated QEMU boot selftest:

```bash
./scripts/build-initramfs.sh
./scripts/run-qemu.sh --selftest
```

To boot interactively in QEMU (type `poweroff -f` to exit):

```bash
./scripts/run-qemu.sh
```

To rebuild `bzImage` from the tracked kernel configuration (`kernel/configs/nawat-x86_64.config`) once `kernel/linux-7.4/` is downloaded and GPG-verified:

```bash
./scripts/build-kernel.sh
```

### Live ISO Build & Hypervisor Testing (QEMU or VirtualBox)

See [`iso-builder/README.md`](iso-builder/README.md). Building the Debian `trixie` hybrid UEFI ISO requires `sudo` and internet access:

```bash
sudo ./scripts/build-iso.sh

# Test with QEMU/KVM (UEFI)
./scripts/run-iso-qemu.sh

# Or test with VirtualBox (UEFI, 25 GB VDI)
./scripts/run-iso-vbox.sh
```

## Purpose

**NAWAT OS** (*نواة* — meaning *"nucleus, kernel"*) is a proposal to build a modern, **Arabic-native Linux operating system** originating in **Algeria** and serving **Arabic-speaking communities worldwide**.

Rather than treating Arabic as a translated overlay on top of an existing desktop, NAWAT OS treats **Arabic as a first-class system capability** across the desktop, core applications, localization, accessibility, and offline-capable local intelligence.

For the full extracted vision and architecture summary, see [`documentation/PURPOSE_AND_VISION.md`](documentation/PURPOSE_AND_VISION.md) and the original design brief [`NAWAT_OS_Consolidated_Design.docx`](NAWAT_OS_Consolidated_Design.docx).

## Mission Pillars

1. **Digital sovereignty**
2. **Education**
3. **Science**
4. **Accessibility**
5. **Everyday computing**

## Proposed Architecture Summary

| Layer | Proposed Choice |
| --- | --- |
| **Kernel** | Upstream Linux kernel (`7.4` mainline / `7.3.11` stable / `6.18.71` longterm snapshot) |
| **Userspace / Base** | Debian-compatible userspace (`APT`, `DPKG`, `Flatpak`) |
| **Desktop / Display** | KDE Plasma, Qt 6, Wayland, Mesa, Vulkan |
| **Original Apps** | Rust (`Qt/QML`, `Slint`, or `Iced` after evaluation) |
| **Arabic Intelligence** | **ANIF** — offline-capable userspace service with versioned APIs (`ONNX Runtime`, `llama.cpp`, `Ollama`) |
| **Installer / Boot** | Calamares, systemd, GRUB2, UEFI, Btrfs or ext4 |
| **Security** | AppArmor, LUKS2, Secure Boot (with trust-enrollment strategy), signed repositories |

> **Key principle:** Arabic shaping, bidirectional text, locale handling, and linguistic intelligence live primarily in **userspace**, not in the kernel.

## Repository Structure

```text
NAWAT-OS/
├── kernel/          # Kernel configs, patches, build tooling (upstream source gitignored)
├── toolchain/       # Build toolchain configuration
├── base-system/     # Debian-compatible base system definitions
├── packages/        # Distribution packaging
├── repositories/    # Signed package repository definitions
├── bootloader/      # Bootloader & UEFI configuration
├── installer/       # Calamares installer config & branding
├── desktop/         # KDE Plasma RTL shell, themes, widgets, settings
├── anif/            # Arabic Native Intelligence Framework (core, text, speech, vision, search, knowledge)
├── applications/    # Original Rust applications (center, files, assistant, update, recovery)
├── localization/    # Translations & regional Country Profile Engine (ar, fr, en, Tamazight)
├── editions/        # Package-profile editions (Desktop, Education, Science, Developer, etc.)
├── security/        # AppArmor profiles, signing policies, hardening
├── iso-builder/     # Debian live-build & ISO construction
├── testing/         # QEMU/KVM, RTL, accessibility, and acceptance gate tests
├── documentation/   # Design documents, vision, and brand assets
├── scripts/         # Helper automation scripts
└── ci/              # CI/CD workflows
```

## Editions (Planned Package Profiles)

Starting with **Desktop**, editions are planned as package profiles rather than separate forks:

- **Desktop** — General users, office, multimedia, web
- **Education** — Schools and universities
- **Science** — Research, GIS, CAD, simulation (`Python`, `NumPy`, `SciPy`, `Jupyter`, `QGIS`, `Blender`, `OpenFOAM`, `FreeCAD`, `KiCad`, `ROS 2`)
- **Developer** — Rust, Python, C++, containers
- **Government** — Administration and centralized management
- **Server** — Hosting, databases, infrastructure
- **Lite** — Older hardware
- **Edge** — Robotics, IoT, ARM64, MQTT
- **AI** — Local models, GPU computing, vision

## Long-Term Ecosystem

1. **NAWAT OS** — Desktop, server, education, science, robotics
2. **NAWAT AI** — Arabic models, speech, vision, knowledge
3. **NAWAT Cloud** — Hosting, storage, computing, collaboration

## License

Free and open source; component-specific licenses apply to upstream software, firmware, and AI models.
