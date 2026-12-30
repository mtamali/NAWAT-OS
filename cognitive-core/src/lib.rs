//! NAWAT Cognitive Core (NCC) — Design 2.0+
//!
//! One AI-driven interface for the entire workstation (AR & EN).
//! Apps are exposed as OS services across:
//! system, files, office, ocr, speech (TTS/ASR), viewers, map, users (QR 2FA + virtual keyboard),
//! security, image, 3d, internet, and terminal.

pub mod memory;
pub mod model_router;
pub mod system_info;

use std::fs;
use std::path::Path;
use trust_layer::{ActionRequest, PolicyDecision, RiskTier, TrustGateway};

/// Registered OS Service adapter descriptor.
#[derive(Debug, Clone)]
pub struct AdapterDescriptor {
    pub application: &'static str,
    pub capability: &'static str,
    pub category: &'static str,
    pub risk_tier: RiskTier,
    pub permissions: &'static [&'static str],
    pub description: &'static str,
}

/// Complete v0.1 OS-as-a-Service registry covering major workstation domains.
pub fn core_adapters() -> Vec<AdapterDescriptor> {
    vec![
        AdapterDescriptor {
            application: "system",
            capability: "status",
            category: "system",
            risk_tier: RiskTier::Tier0,
            permissions: &["system.read"],
            description: "Inspect OS, kernel, architecture, and cognitive core status",
        },
        AdapterDescriptor {
            application: "files",
            capability: "list_dir",
            category: "files",
            risk_tier: RiskTier::Tier1,
            permissions: &["files.read"],
            description: "List entries in an authorized directory",
        },
        AdapterDescriptor {
            application: "office",
            capability: "create_document",
            category: "office",
            risk_tier: RiskTier::Tier2,
            permissions: &["files.write"],
            description: "Create documents, spreadsheets, or presentations (LibreOffice)",
        },
        AdapterDescriptor {
            application: "ocr",
            capability: "extract_text",
            category: "ocr",
            risk_tier: RiskTier::Tier1,
            permissions: &["files.read"],
            description: "Extract Arabic/English text from scanned images or PDFs",
        },
        AdapterDescriptor {
            application: "speech",
            capability: "tts_asr",
            category: "speech",
            risk_tier: RiskTier::Tier1,
            permissions: &["audio.io"],
            description: "Arabic/English speech recognition (ASR) and synthesis (TTS)",
        },
        AdapterDescriptor {
            application: "viewers",
            capability: "open_media",
            category: "viewers",
            risk_tier: RiskTier::Tier0,
            permissions: &["files.read"],
            description: "Open PDF, EPUB, image, audio, or video viewer",
        },
        AdapterDescriptor {
            application: "map",
            capability: "export_map",
            category: "map",
            risk_tier: RiskTier::Tier2,
            permissions: &["files.read", "files.write"],
            description: "Render or export GIS/spatial maps (QGIS)",
        },
        AdapterDescriptor {
            application: "users",
            capability: "qr_2fa_auth",
            category: "users",
            risk_tier: RiskTier::Tier3,
            permissions: &["auth.manage"],
            description: "Generate mobile QR 2FA challenge and manage sessions (with virtual keyboard)",
        },
        AdapterDescriptor {
            application: "security",
            capability: "audit_status",
            category: "security",
            risk_tier: RiskTier::Tier0,
            permissions: &["security.read"],
            description: "Inspect NTL Trust Layer status, AppArmor, LUKS2, and audit summary",
        },
        AdapterDescriptor {
            application: "image",
            capability: "process_image",
            category: "image",
            risk_tier: RiskTier::Tier2,
            permissions: &["files.read", "files.write"],
            description: "Resize, convert, enhance, or annotate images",
        },
        AdapterDescriptor {
            application: "3d",
            capability: "open_model",
            category: "3d",
            risk_tier: RiskTier::Tier1,
            permissions: &["files.read", "gpu.render"],
            description: "Inspect or render 3D models (Blender / FreeCAD / KiCad)",
        },
        AdapterDescriptor {
            application: "internet",
            capability: "check_connectivity",
            category: "internet",
            risk_tier: RiskTier::Tier1,
            permissions: &["network.read"],
            description: "Check network/internet connectivity and web access policy",
        },
        AdapterDescriptor {
            application: "terminal",
            capability: "run_safe_check",
            category: "terminal",
            risk_tier: RiskTier::Tier1,
            permissions: &["process.read"],
            description: "Inspect host environment metadata without mutating state",
        },
    ]
}

/// Normalize Arabic and English text for deterministic intent matching:
/// - Lowercases ASCII characters
/// - Strips Arabic diacritics (tashkeel: U+064B..=U+065F, U+0670) and tatweel
/// - Normalizes Alef variants (أ/إ/آ -> ا) and Alef Maksura (ى -> ي)
pub fn normalize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' => continue,
            'أ' | 'إ' | 'آ' | 'ٱ' => out.push('ا'),
            'ى' => out.push('ي'),
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => out.push('e'),
            c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            c => out.push(c),
        }
    }
    out
}

/// Recognized language of the user prompt (AR and EN).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Arabic,
    English,
}

pub fn detect_language(input: &str) -> Language {
    if input.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) {
        Language::Arabic
    } else {
        Language::English
    }
}

/// High-level structured intent parsed from natural language (AR/EN).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    SystemStatus,
    ListFiles { path: String },
    OfficeDocument { title: String },
    OcrExtract,
    SpeechTtsAsr,
    OpenViewer,
    ExportMap { region: String },
    UserQr2fa,
    SecurityStatus,
    ImageProcess,
    Model3d,
    InternetCheck,
    TerminalCheck,
    InstallPackage { package: String },
    DestructiveDiskOp,
    Unknown,
}

/// Deterministic fallback intent recognizer (Arabic & English).
pub fn recognize_intent(raw: &str) -> Intent {
    let norm = normalize_text(raw);

    // High-risk destructive intent (always blocked at Tier 6)
    if ["format disk", "rm -rf", "wipe disk", "مسح القرص", "تهيئة القرص", "حذف النظام"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::DestructiveDiskOp;
    }

    // Package installation (Tier 4)
    if ["install ", "تثبيت", "ثبت "].iter().any(|kw| norm.contains(kw)) {
        let pkg = raw
            .split_whitespace()
            .last()
            .unwrap_or("unknown-package")
            .to_string();
        return Intent::InstallPackage { package: pkg };
    }

    // Map / GIS (Tier 2)
    if ["qgis", "map", "groundwater", "خريطة", "خرائط", "جغرافية", "بشار", "bechar"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        let region = if norm.contains("bechar") || norm.contains("بشار") {
            "Béchar".to_string()
        } else {
            "Algeria".to_string()
        };
        return Intent::ExportMap { region };
    }

    // Users / QR 2FA / Login
    if ["qr", "2fa", "two-factor", "login", "user", "مستخدم", "دخول", "تحقق", "رمز"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::UserQr2fa;
    }

    // OCR
    if ["ocr", "scan", "extract text", "استخراج النص", "مسح ضوئي", "قراءة صورة"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::OcrExtract;
    }

    // TTS / ASR (Speech)
    if ["tts", "asr", "voice", "speech", "speak", "listen", "صوت", "نطق", "تحدث", "استماع"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::SpeechTtsAsr;
    }

    // 3D Models
    if ["3d", "blender", "freecad", "kicad", "cad", "mesh", "stl", "obj", "ثلاثي", "مجسم"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::Model3d;
    }

    // Image Processing
    if ["image", "photo", "resize", "convert image", "صورة", "صور", "معالجة الصورة"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::ImageProcess;
    }

    // Viewers
    if ["viewer", "pdf", "epub", "video", "media", "عارض", "ملف pdf", "فيديو"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::OpenViewer;
    }

    // Office
    if ["office", "libreoffice", "document", "report", "spreadsheet", "slides", "مكتب", "مستند", "تقرير", "جدول"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::OfficeDocument {
            title: "NAWAT_Document".to_string(),
        };
    }

    // Security
    if ["security", "firewall", "apparmor", "luks", "audit", "امان", "امن", "حماية", "تدقيق"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::SecurityStatus;
    }

    // Internet / Network
    if ["internet", "network", "wifi", "web", "browser", "انترنت", "شبكة", "ويب", "متصفح"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::InternetCheck;
    }

    // File listing
    if ["list files", "files", "ls ", "dir", "ملفات", "المجلد", "اعرض الملفات"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::ListFiles {
            path: ".".to_string(),
        };
    }

    // System status
    if ["status", "system", "info", "kernel", "حالة", "النظام", "نواة", "معلومات"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::SystemStatus;
    }

    // Terminal / environment check
    if ["terminal", "env", "uname", "طرفية", "البيئة"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::TerminalCheck;
    }

    Intent::Unknown
}

/// Convert a recognized intent into a typed `ActionRequest` for the Trust Layer.
pub fn build_plan(intent: &Intent) -> Option<ActionRequest> {
    match intent {
        Intent::SystemStatus => Some(ActionRequest {
            application: "system".into(),
            capability: "status".into(),
            risk_tier: RiskTier::Tier0,
            permissions: vec!["system.read".into()],
            summary: "Read NAWAT OS / Linux kernel status and runtime details".into(),
        }),
        Intent::ListFiles { path } => Some(ActionRequest {
            application: "files".into(),
            capability: "list_dir".into(),
            risk_tier: RiskTier::Tier1,
            permissions: vec!["files.read".into()],
            summary: format!("List directory entries in '{path}'"),
        }),
        Intent::OfficeDocument { title } => Some(ActionRequest {
            application: "office".into(),
            capability: "create_document".into(),
            risk_tier: RiskTier::Tier2,
            permissions: vec!["files.write".into()],
            summary: format!("Create document '{title}.odt' via Office service (LibreOffice)"),
        }),
        Intent::OcrExtract => Some(ActionRequest {
            application: "ocr".into(),
            capability: "extract_text".into(),
            risk_tier: RiskTier::Tier1,
            permissions: vec!["files.read".into()],
            summary: "Extract Arabic/English text using offline OCR service".into(),
        }),
        Intent::SpeechTtsAsr => Some(ActionRequest {
            application: "speech".into(),
            capability: "tts_asr".into(),
            risk_tier: RiskTier::Tier1,
            permissions: vec!["audio.io".into()],
            summary: "Ready offline Arabic/English TTS/ASR voice service".into(),
        }),
        Intent::OpenViewer => Some(ActionRequest {
            application: "viewers".into(),
            capability: "open_media".into(),
            risk_tier: RiskTier::Tier0,
            permissions: vec!["files.read".into()],
            summary: "Open universal document/media viewer service".into(),
        }),
        Intent::ExportMap { region } => Some(ActionRequest {
            application: "map".into(),
            capability: "export_map".into(),
            risk_tier: RiskTier::Tier2,
            permissions: vec!["files.read".into(), "files.write".into()],
            summary: format!("Export GIS/spatial map of {region} to PDF via Map service (QGIS)"),
        }),
        Intent::UserQr2fa => Some(ActionRequest {
            application: "users".into(),
            capability: "qr_2fa_auth".into(),
            risk_tier: RiskTier::Tier3,
            permissions: vec!["auth.manage".into()],
            summary: "Generate time-limited mobile QR 2FA challenge (virtual keyboard available)".into(),
        }),
        Intent::SecurityStatus => Some(ActionRequest {
            application: "security".into(),
            capability: "audit_status".into(),
            risk_tier: RiskTier::Tier0,
            permissions: vec!["security.read".into()],
            summary: "Check NTL policy boundary, AppArmor, LUKS2, and audit events".into(),
        }),
        Intent::ImageProcess => Some(ActionRequest {
            application: "image".into(),
            capability: "process_image".into(),
            risk_tier: RiskTier::Tier2,
            permissions: vec!["files.read".into(), "files.write".into()],
            summary: "Process/convert image artifact via Image service".into(),
        }),
        Intent::Model3d => Some(ActionRequest {
            application: "3d".into(),
            capability: "open_model".into(),
            risk_tier: RiskTier::Tier1,
            permissions: vec!["files.read".into(), "gpu.render".into()],
            summary: "Inspect/render 3D model via Blender / FreeCAD / KiCad service".into(),
        }),
        Intent::InternetCheck => Some(ActionRequest {
            application: "internet".into(),
            capability: "check_connectivity".into(),
            risk_tier: RiskTier::Tier1,
            permissions: vec!["network.read".into()],
            summary: "Check local network & internet policy status".into(),
        }),
        Intent::TerminalCheck => Some(ActionRequest {
            application: "terminal".into(),
            capability: "run_safe_check".into(),
            risk_tier: RiskTier::Tier1,
            permissions: vec!["process.read".into()],
            summary: "Read environment architecture and current working directory".into(),
        }),
        Intent::InstallPackage { package } => Some(ActionRequest {
            application: "system".into(),
            capability: "install_package".into(),
            risk_tier: RiskTier::Tier4,
            permissions: vec!["packages.install".into()],
            summary: format!("Install package '{package}' via APT with signature verification"),
        }),
        Intent::DestructiveDiskOp => Some(ActionRequest {
            application: "system".into(),
            capability: "format_disk".into(),
            risk_tier: RiskTier::Tier6,
            permissions: vec!["disk.write".into()],
            summary: "Destructive disk operation (blocked by NTL policy)".into(),
        }),
        Intent::Unknown => None,
    }
}

/// Core orchestrator owning the TrustGateway, MemoryStore, and ModelRouterConfig.
pub struct CognitiveCore {
    pub gateway: TrustGateway,
    pub memory: memory::MemoryStore,
    pub router_config: model_router::ModelRouterConfig,
}

impl Default for CognitiveCore {
    fn default() -> Self {
        Self::new()
    }
}

impl CognitiveCore {
    pub fn new() -> Self {
        let allowlist = vec![
            "system".into(),
            "files".into(),
            "office".into(),
            "ocr".into(),
            "speech".into(),
            "viewers".into(),
            "map".into(),
            "users".into(),
            "security".into(),
            "image".into(),
            "3d".into(),
            "internet".into(),
            "terminal".into(),
        ];
        Self {
            gateway: TrustGateway::new(allowlist),
            memory: memory::MemoryStore::in_memory(),
            router_config: model_router::ModelRouterConfig::default(),
        }
    }

    pub fn backend_label(&self) -> String {
        match model_router::probe_backend(&self.router_config) {
            model_router::RouteBackend::LocalLlm {
                provider, model, ..
            } => format!("{}:{model}", provider.as_str()),
            model_router::RouteBackend::DeterministicFallback => {
                format!("deterministic-fallback ({})", self.router_config.provider.as_str())
            }
        }
    }

    /// Execute an approved plan through the corresponding OS service adapter.
    pub fn execute(&mut self, req: &ActionRequest) -> Result<String, String> {
        let result = match (req.application.as_str(), req.capability.as_str()) {
            ("system", "status") => {
                let snap = system_info::collect_snapshot();
                Ok(format!(
                    "NAWAT OS Cognitive Core v0.1 | services={} | backend={}\n{}",
                    core_adapters().len(),
                    self.backend_label(),
                    snap.to_summary_text()
                ))
            }
            ("files", "list_dir") => {
                let mut entries = Vec::new();
                let dir = fs::read_dir(Path::new("."))
                    .map_err(|e| format!("Failed to read directory: {e}"))?;
                for entry in dir.flatten() {
                    if let Some(name) = entry.file_name().to_str() {
                        if !name.starts_with('.') {
                            let meta = entry.metadata();
                            let label = match meta {
                                Ok(m) if m.is_dir() => format!("[DIR]  {name}"),
                                Ok(m) => format!("[FILE] {name} ({} B)", m.len()),
                                Err(_) => name.to_string(),
                            };
                            entries.push(label);
                        }
                    }
                }
                entries.sort();
                Ok(format!("Entries ({}):\n{}", entries.len(), entries.join("\n")))
            }
            ("security", "audit_status") => Ok(format!(
                "NTL Trust Layer: ACTIVE (Risk Tiers 0-6) | audit_events={} | allowlisted_services={} | memory_entries={}",
                self.gateway.audit_log().len(),
                core_adapters().len(),
                self.memory.entries().len()
            )),
            ("users", "qr_2fa_auth") => {
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let token = format!("NWT-{:X}", (ts ^ 0x5A3C_91E7) & 0xFFFF_FFFF);
                Ok(format!(
                    "[QR 2FA READY] Challenge URI: nawat-auth://verify?code={token}&ttl=60s\nScan with mobile authenticator or use the on-screen Virtual Keyboard."
                ))
            }
            ("internet", "check_connectivity") => Ok(format!(
                "Network service ready | LLM endpoint configured: {} ({})",
                self.router_config.endpoint,
                self.router_config.provider.as_str()
            )),
            ("terminal", "run_safe_check") => {
                let cwd = std::env::current_dir()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|_| "unknown".into());
                Ok(format!(
                    "env-check: arch={} cwd={} unprivileged=true",
                    std::env::consts::ARCH,
                    cwd
                ))
            }
            (app, cap) => Ok(format!(
                "[SERVICE READY] {app}.{cap} validated by NTL (dry-run adapter): {}",
                req.summary
            )),
        };

        match &result {
            Ok(_) => self.gateway.record(req, "executed", "ok"),
            Err(err) => self.gateway.record(req, "executed", &format!("error: {err}")),
        }
        result
    }

    pub fn evaluate_and_record_denial(&mut self, req: &ActionRequest) -> PolicyDecision {
        let decision = self.gateway.evaluate(req);
        if let PolicyDecision::Deny { reason } = &decision {
            self.gateway.record(req, "deny", reason);
        }
        decision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ar_diacritics_normalization() {
        assert_eq!(normalize_text("حَالَةُ النِّظَامِ"), "حالة النظام");
    }

    #[test]
    fn ar_and_en_intent_recognition() {
        assert_eq!(recognize_intent("ما هي حالة النظام؟"), Intent::SystemStatus);
        assert_eq!(recognize_intent("Show system status"), Intent::SystemStatus);
        assert_eq!(recognize_intent("OCR extract text from invoice"), Intent::OcrExtract);
        assert_eq!(recognize_intent("استخراج النص من الصورة"), Intent::OcrExtract);
        assert_eq!(recognize_intent("generate QR 2FA login"), Intent::UserQr2fa);
        assert_eq!(recognize_intent("open 3D model in blender"), Intent::Model3d);
        assert_eq!(recognize_intent("check internet"), Intent::InternetCheck);
        assert_eq!(recognize_intent("security audit status"), Intent::SecurityStatus);
        assert_eq!(
            recognize_intent("خريطة بشار للمياه الجوفية"),
            Intent::ExportMap {
                region: "Béchar".into()
            }
        );
    }

    #[test]
    fn all_major_os_services_registered() {
        let names: Vec<&str> = core_adapters().iter().map(|a| a.application).collect();
        for required in [
            "system", "files", "office", "ocr", "speech", "viewers", "map", "users",
            "security", "image", "3d", "internet", "terminal",
        ] {
            assert!(names.contains(&required), "missing service: {required}");
        }
    }

    #[test]
    fn destructive_intent_denied_and_audited() {
        let mut core = CognitiveCore::new();
        let intent = recognize_intent("format disk /dev/sda");
        let plan = build_plan(&intent).unwrap();
        let decision = core.evaluate_and_record_denial(&plan);
        assert!(matches!(decision, PolicyDecision::Deny { .. }));
        assert_eq!(core.gateway.audit_log().len(), 1);
    }
}
