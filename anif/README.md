# ANIF — Arabic Native Intelligence Framework

ANIF is the shared, **offline-capable userspace service and library ecosystem** of NAWAT OS. It exposes Arabic linguistic and AI capabilities through versioned local APIs so desktop and third-party applications can use Arabic intelligence without cloud dependencies.

## Design Principles

- **Userspace only** — Arabic shaping, bidirectional text, morphology, and AI inference live outside the kernel.
- **Offline-first** — Core capabilities run locally (`ONNX Runtime`, `llama.cpp`, `Ollama` as backends).
- **Optional & independently updatable models** — Separate OS system packages from AI model packages.
- **Explicit, versioned APIs** — Small privileged surface; applications connect via unprivileged local IPC / versioned API endpoints.
- **Separate MSA and dialect evaluation** — Modern Standard Arabic and regional dialects are evaluated independently.

## Planned Modules (v0.1 Spec)

| Module | Function | Primary Evaluation Metric |
| --- | --- | --- |
| `text` | Normalization, morphology, bidirectional text support | Test suite accuracy |
| `grammar` | Spelling and grammar correction | Precision / Recall / F1 |
| `tashkeel` | Automatic diacritization | Diacritization accuracy |
| `speech` | Arabic STT, TTS, and voice control | Word Error Rate (WER) |
| `vision` | OCR, document, and handwriting recognition | Character Error Rate (CER) |
| `search` | Arabic indexing and semantic retrieval | Retrieval recall@k |
| `translate` | Arabic, French, and English translation | BLEU / chrF / human review |
| `assistant` | Local AI assistant | Task accuracy & latency |
| `knowledge` | Offline educational resources | Coverage & provenance |
| `input` | Predictive and phonetic Arabic keyboard | Keystroke savings / latency |
| `accessibility` | Screen reader and voice navigation | Accessibility gate (G4) |
