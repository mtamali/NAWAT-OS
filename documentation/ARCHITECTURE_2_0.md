# NAWAT OS (نظام نواة) — Design 2.0 Architecture

> **Tagline:** *An AI-native operating system — From Intention to Action | من الفكرة إلى التنفيذ*
>
> **Version:** Master System Design 2.0 (30 December 2026) — supersedes the earlier application-first roadmap while retaining the verified Linux `7.4` QEMU boot (`scripts/run-qemu.sh`) and Debian `live-build` ISO config (`iso-builder/`).

---

## 1. Shift from Traditional OS to AI-Native OS

| Traditional OS | NAWAT OS (Design 2.0) |
| --- | --- |
| Applications and menus | Intentions and conversational workspaces |
| Manual configuration | Assisted, permission-controlled configuration |
| Filename search | Authorized semantic retrieval |
| Isolated applications | Coordinated capabilities |
| Optional AI assistant | Persistent cognitive userspace service |

The user describes a **goal** rather than selecting an application. The system discovers capabilities, proposes a structured plan, obtains permission via the Trust Layer, executes validated operations, and presents results. Traditional windows, terminal, and settings remain available offline and during AI failure.

---

## 2. Layered Architecture

```text
USER: Arabic / French / English / voice
  ↓
COGNITIVE SHELL: chat / desktop / GenUI
  ↓
COGNITIVE CORE (NCC): intent / planning / memory / models
  ↓
TRUST GATEWAY (NTL): policy / approval / audit / sandbox
  ↓
SYSTEM BUS: D-Bus / MCP / IPC / adapters
  ↓
APPLICATIONS / AGENTS / SYSTEM SERVICES
  ↓
GNU USERSPACE / WAYLAND / SYSTEMD
  ↓
UPSTREAM LINUX KERNEL / HARDWARE
```

AI is logically central in userspace, **never** embedded in kernel privilege. No model receives unrestricted root access.

---

## 3. Execution Lifecycle & Intention as a Service

```text
Intent → context → task decomposition → tool selection → structured plan
       → policy verification (NTL) → approval → execution → result validation
       → presentation and audit
```

Applications advertise versioned capabilities with typed inputs, outputs, permissions, and side-effect descriptions.

---

## 4. Trust Layer Risk Tiers (0–6)

| Tier | Example and Control |
| --- | --- |
| **0–1** | Read authorized data or open apps: normal permissions |
| **2** | Create files: scoped write grant |
| **3** | Modify existing data: preview and confirmation per policy |
| **4** | Install packages: explicit approval and package verification |
| **5** | Change system services: Polkit authentication |
| **6** | Destructive disk or security operations: strong confirmation; deny unsupported operations |

---

## 5. Demonstrator 0.0.1 Status (Implemented in Rust)

- **`trust-layer/`** — Deterministic `TrustGateway`, `RiskTier` (`0..=6`), allowlist enforcement, and structured `AuditEntry` log.
- **`cognitive-core/`** — Arabic/French/English text normalization, deterministic intent recognizer, 5 typed adapters (`system`, `files`, `qgis`, `libreoffice`, `terminal`), and interactive conversational shell CLI.
- **Validation:** `cargo test --workspace` passes 10/10 unit tests covering Gates **G1–G4** (deterministic fallback, multilingual intent, 5 typed adapters, Tier 6 denial & audit).
