# NAWAT OS (نظام نواة) — Purpose & Vision

> **Source:** Extracted from `NAWAT_OS_Consolidated_Design.docx` (Technical Design Brief, Research & Development / Concept 01, Version 0.1 — 30 December 2026) and the Concept 01 logo.
>
> **Status:** Design proposal only. No operating system has been compiled or validated yet.

---

## 1. Core Purpose

Build a **modern, Arabic-native Linux operating system** originating in **Algeria** and serving **Arabic-speaking communities worldwide**, within an open-source ecosystem.

Unlike standard Linux distributions that treat Arabic as a translated interface layer, NAWAT OS treats **Arabic as a first-class system capability** across the desktop, core applications, localization, accessibility, and local AI.

---

## 2. Mission Pillars

From Section 01 (*Identity and distribution strategy*):

- **Digital sovereignty**
- **Education**
- **Science**
- **Accessibility**
- **Everyday computing**

---

## 3. Identity & Brand Alignment

- **Working name:** **NAWAT OS** (*نواة* — meaning *"nucleus, kernel"*), pending trademark and existing-project checks.
- **Cover tagline (document & logo):**
  - `NAWAT OS / نظام نواة`
  - `RESEARCH & DEVELOPMENT / CONCEPT 01`
  - `ARABIC-NATIVE LINUX OPERATING SYSTEM`
  - `ALGERIA • ARAB WORLD • OPEN-SOURCE ECOSYSTEM`
- **Visual identity:** The emblem reinforces the *"nucleus / kernel"* concept with a geometric faceted core encircled by intersecting orbital rings forming stylized Arabic/Latin motifs. The desktop UI itself is specified to use restrained geometric light and dark themes.

![NAWAT OS Concept 01 Logo](assets/nawat-os-logo.jpg)

---

## 4. Technical Foundation & Design Principles

Start pragmatically with mature open-source components rather than reinventing the entire stack:

- **Kernel:** Upstream Linux kernel (snapshot checked 30 Dec 2026: `7.4` mainline, `7.3.11` stable, `6.18.71` longterm). Keep patches minimal and upstream changes where possible.
- **Base userspace:** Debian-compatible derivative (`APT`, `DPKG`, `Flatpak`), balancing independence and maintenance effort. Progress toward independent build infrastructure only when maintenance capacity permits.
- **Desktop & display:** KDE Plasma, Qt 6, Wayland, Mesa, Vulkan.
- **Original applications:** Rust (`Qt/QML`, `Slint`, or `Iced` after RTL and accessibility evaluation).
- **Engineering principles:**
  - Keep Arabic shaping, bidirectional text, locale handling, and linguistic intelligence **in userspace**, not in the kernel.
  - Keep privileged services small and use explicit APIs.
  - Separate system packages from AI packages.
  - Maintain compatibility with upstream packages.
  - Validate GUI frameworks with RTL and accessibility tests.

---

## 5. Flagship Differentiator: ANIF (Arabic Native Intelligence Framework)

ANIF is a shared, **offline-capable userspace service and library ecosystem** exposing Arabic capabilities through versioned APIs so applications can run locally without cloud services:

| Module | Function |
| --- | --- |
| **Text** | Normalization, morphology, bidirectional text support |
| **Grammar** | Spelling and grammar correction |
| **Tashkeel** | Automatic diacritization |
| **Speech** | Arabic STT, TTS, and voice control |
| **Vision** | OCR, document, and handwriting recognition |
| **Search** | Arabic indexing and semantic retrieval |
| **Translate** | Arabic, French, and English translation |
| **Assistant** | Local AI assistant |
| **Knowledge** | Offline educational resources |
| **Input** | Predictive and phonetic Arabic keyboard |
| **Accessibility** | Screen reader and voice navigation |

Language models remain optional and independently updatable. Modern Standard Arabic and regional dialects are evaluated separately using OCR character error rate, speech word error rate, and diacritization accuracy.

---

## 6. Desktop & Country Profile Engine

- **Direction:** Native RTL and LTR switching, including mixed-direction text.
- **Languages:** Arabic first; French, English, Tamazight.
- **Typography:** Noto Sans Arabic, Noto Naskh Arabic, Amiri.
- **Calendar & numerals:** Gregorian and optional Hijri calendar; configurable Western and Eastern Arabic numerals.
- **Country Profile Engine:** Starts with **Algeria** (`DZD`, `Africa/Algiers`, Arabic/French/Tamazight preferences, regional resources) and extends to Morocco, Tunisia, Mauritania, Egypt, Saudi Arabia, Qatar, UAE, and other countries using Unicode CLDR and IANA time zones. All defaults remain user-overridable.

---

## 7. Target Audiences & Editions

Start with **Desktop**; editions should initially be package profiles rather than separate forks:

- **Desktop** — General users; office, multimedia, web
- **Education** — Schools and universities
- **Science** — Research, GIS, CAD, simulation (Python, NumPy, SciPy, Jupyter, QGIS, Blender, OpenFOAM, FreeCAD, KiCad, GNU Fortran, Octave, ROS 2)
- **Developer** — Rust, Python, C++, containers
- **Government** — Administration, centralized management
- **Server** — Hosting, databases, infrastructure
- **Lite** — Older hardware
- **Edge** — Robotics, IoT, ARM64, MQTT
- **AI** — Local models, GPU computing, vision

---

## 8. Roadmap & Acceptance Gates

| Phase | Estimate | Deliverable |
| --- | --- | --- |
| 0 Design | 2 weeks | Architecture and specifications |
| 1 Kernel/base | 3–4 weeks | Bootable minimal system |
| 2 Graphics | 3–4 weeks | Arabic desktop |
| 3 Localization | 4 weeks | Multilingual system |
| 4 Installer/ISO | 3–4 weeks | Installable live image |
| 5 Applications | 8–12 weeks | Rust application prototypes |
| 6 ANIF | 12–20 weeks | Arabic intelligence prototype |
| 7 Security | 6–8 weeks | Signed repositories and updates |
| 8 Pilot | 4–8 weeks | University testing |
| 9 Release | After validation | NAWAT OS 1.0 |

**Acceptance gates:**
- **G1:** Kernel boots in QEMU.
- **G2:** Live ISO starts with Arabic desktop.
- **G3:** Installer succeeds on clean virtual disks.
- **G4:** RTL, mixed text, fonts, and accessibility pass tests.
- **G5:** Signed updates and recovery work.
- **G6:** Pilot feedback and hardware compatibility reviewed before public release.

---

## 9. Long-Term Ecosystem & Open Decisions

**Three-part ecosystem vision:**
1. **NAWAT OS** — Desktop, server, education, science, robotics
2. **NAWAT AI** — Arabic models, speech, vision, knowledge
3. **NAWAT Cloud** — Hosting, storage, computing, collaboration

**Pending approval:**
- Final working name (`NAWAT OS` trademark/project checks)
- Debian foundation confirmation
- KDE Plasma desktop confirmation
- Rust application strategy
- Release cadence and team resources
- Kernel version recheck before each release
