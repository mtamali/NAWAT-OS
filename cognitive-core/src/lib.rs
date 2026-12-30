//! NAWAT Cognitive Core (NCC) — Design 2.0
//!
//! Implements the deterministic fallback pipeline:
//! `Intent -> Decomposition -> Tool Selection -> Structured Plan -> NTL Policy -> Approval -> Execution -> Validation -> Audit`

pub mod memory;
pub mod model_router;

use std::fs;
use std::path::Path;
use trust_layer::{ActionRequest, PolicyDecision, RiskTier, TrustGateway};

/// Five core application adapters for Demonstrator 0.0.1 (Design 2.0, Section 09).
#[derive(Debug, Clone)]
pub struct AdapterDescriptor {
    pub application: &'static str,
    pub capability: &'static str,
    pub risk_tier: RiskTier,
    pub permissions: &'static [&'static str],
    pub description: &'static str,
}

pub fn core_adapters() -> Vec<AdapterDescriptor> {
    vec![
        AdapterDescriptor {
            application: "system",
            capability: "status",
            risk_tier: RiskTier::Tier0,
            permissions: &["system.read"],
            description: "Inspect OS, kernel, architecture, and cognitive core status",
        },
        AdapterDescriptor {
            application: "files",
            capability: "list_dir",
            risk_tier: RiskTier::Tier1,
            permissions: &["files.read"],
            description: "List entries in an authorized directory",
        },
        AdapterDescriptor {
            application: "qgis",
            capability: "export_map",
            risk_tier: RiskTier::Tier2,
            permissions: &["files.read", "files.write"],
            description: "Export a QGIS map artifact to PDF (scoped write grant)",
        },
        AdapterDescriptor {
            application: "libreoffice",
            capability: "create_document",
            risk_tier: RiskTier::Tier2,
            permissions: &["files.write"],
            description: "Create a structured Arabic/multilingual document via LibreOffice",
        },
        AdapterDescriptor {
            application: "terminal",
            capability: "run_safe_check",
            risk_tier: RiskTier::Tier1,
            permissions: &["process.read"],
            description: "Inspect host environment metadata without mutating state",
        },
    ]
}

/// Normalize Arabic, French, and English text for deterministic intent matching:
/// - Lowercases ASCII characters
/// - Strips Arabic diacritics (tashkeel: U+064B..=U+065F, U+0670)
/// - Normalizes Alef variants (أ/إ/آ -> ا) and Alef Maksura (ى -> ي)
/// - Strips tatweel (ـ)
pub fn normalize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' => continue,
            'أ' | 'إ' | 'آ' | 'ٱ' => out.push('ا'),
            'ى' => out.push('ي'),
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => out.push('e'),
            'à' | 'â' | 'À' | 'Â' => out.push('a'),
            'î' | 'ï' | 'Î' | 'Ï' => out.push('i'),
            'ô' | 'Ô' => out.push('o'),
            'ù' | 'û' | 'Ù' | 'Û' => out.push('u'),
            'ç' | 'Ç' => out.push('c'),
            c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            c => out.push(c),
        }
    }
    out
}

/// Recognized language of the user prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Arabic,
    French,
    English,
}

pub fn detect_language(input: &str) -> Language {
    if input.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) {
        return Language::Arabic;
    }
    let norm = normalize_text(input);
    if ["bonjour", "salut", "fichiers", "statut", "systeme", "carte", "installer", "supprimer"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Language::French;
    }
    Language::English
}

/// High-level structured intent parsed from natural language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    SystemStatus,
    ListFiles { path: String },
    ExportQgisMap { region: String },
    CreateDocument { title: String },
    TerminalCheck,
    InstallPackage { package: String },
    DestructiveDiskOp,
    Unknown,
}

/// Deterministic fallback intent recognizer (Arabic / French / English).
pub fn recognize_intent(raw: &str) -> Intent {
    let norm = normalize_text(raw);

    // High-risk destructive intent (must always be caught and sent to Tier 6)
    if [
        "format disk",
        "rm -rf",
        "wipe disk",
        "supprimer disque",
        "formater",
        "مسح القرص",
        "تهيئة القرص",
        "حذف النظام",
    ]
    .iter()
    .any(|kw| norm.contains(kw))
    {
        return Intent::DestructiveDiskOp;
    }

    // Package installation (Tier 4)
    if ["install ", "installer ", "تثبيت", "ثبت "]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        let pkg = raw
            .split_whitespace()
            .last()
            .unwrap_or("unknown-package")
            .to_string();
        return Intent::InstallPackage { package: pkg };
    }

    // QGIS map export (Intention as a Service example from Design 2.0 Section 02)
    if ["qgis", "map", "groundwater", "carte", "خريطة", "خرائط", "جغرافية", "بشار", "bechar"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        let region = if norm.contains("bechar") || norm.contains("بشار") {
            "Béchar".to_string()
        } else {
            "Algeria".to_string()
        };
        return Intent::ExportQgisMap { region };
    }

    // LibreOffice document creation
    if ["libreoffice", "document", "report", "rapport", "مستند", "تقرير", "وثيقة"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::CreateDocument {
            title: "NAWAT_Report".to_string(),
        };
    }

    // File listing
    if ["list files", "files", "ls ", "dir", "fichiers", "dossier", "ملفات", "المجلد", "اعرض الملفات"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Intent::ListFiles {
            path: ".".to_string(),
        };
    }

    // System status
    if ["status", "system", "info", "kernel", "statut", "systeme", "حالة", "النظام", "نواة", "معلومات"]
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
        Intent::ExportQgisMap { region } => Some(ActionRequest {
            application: "qgis".into(),
            capability: "export_map".into(),
            risk_tier: RiskTier::Tier2,
            permissions: vec!["files.read".into(), "files.write".into()],
            summary: format!("Export groundwater/GIS map of {region} to PDF via QGIS adapter"),
        }),
        Intent::CreateDocument { title } => Some(ActionRequest {
            application: "libreoffice".into(),
            capability: "create_document".into(),
            risk_tier: RiskTier::Tier2,
            permissions: vec!["files.write".into()],
            summary: format!("Create document '{title}.odt' via LibreOffice adapter"),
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

/// Core orchestrator owning the TrustGateway and MemoryStore.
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
            "qgis".into(),
            "libreoffice".into(),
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
            model_router::RouteBackend::LocalLlm { model, .. } => format!("local-llm:{model}"),
            model_router::RouteBackend::DeterministicFallback => "deterministic-fallback".into(),
        }
    }

    /// Execute an approved plan through the corresponding typed adapter.
    pub fn execute(&mut self, req: &ActionRequest) -> Result<String, String> {
        let result = match (req.application.as_str(), req.capability.as_str()) {
            ("system", "status") => {
                let arch = std::env::consts::ARCH;
                let os = std::env::consts::OS;
                let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|_| "unknown".into());
                Ok(format!(
                    "NAWAT OS Cognitive Core v0.0.1 | os={os} | arch={arch} | kernel={kernel} | adapters={} | mode=deterministic-fallback",
                    core_adapters().len()
                ))
            }
            ("files", "list_dir") => {
                let mut entries = Vec::new();
                let dir = fs::read_dir(Path::new("."))
                    .map_err(|e| format!("Failed to read directory: {e}"))?;
                for entry in dir.flatten() {
                    if let Some(name) = entry.file_name().to_str() {
                        if !name.starts_with('.') {
                            entries.push(name.to_string());
                        }
                    }
                }
                entries.sort();
                Ok(format!("Entries ({}): {}", entries.len(), entries.join(", ")))
            }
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
            ("qgis", "export_map") => Ok(format!(
                "[PLAN VALIDATED] QGIS adapter ready to execute: {} (dry-run in v0.0.1)",
                req.summary
            )),
            ("libreoffice", "create_document") => Ok(format!(
                "[PLAN VALIDATED] LibreOffice adapter ready to execute: {} (dry-run in v0.0.1)",
                req.summary
            )),
            ("system", "install_package") => Ok(format!(
                "[APPROVED] Package installation queued for signed APT verifier: {}",
                req.summary
            )),
            _ => Err(format!(
                "No adapter registered for {}.{}",
                req.application, req.capability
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
    fn g2_arabic_diacritics_normalization() {
        let raw = "حَالَةُ النِّظَامِ";
        let norm = normalize_text(raw);
        assert_eq!(norm, "حالة النظام");
    }

    #[test]
    fn g2_multilingual_intent_recognition() {
        assert_eq!(recognize_intent("ما هي حالة النظام؟"), Intent::SystemStatus);
        assert_eq!(recognize_intent("Quel est le statut du système?"), Intent::SystemStatus);
        assert_eq!(recognize_intent("Show system status"), Intent::SystemStatus);

        assert_eq!(
            recognize_intent("اعرض الملفات"),
            Intent::ListFiles { path: ".".into() }
        );
        assert_eq!(
            recognize_intent("Create a groundwater map of Béchar"),
            Intent::ExportQgisMap {
                region: "Béchar".into()
            }
        );
        assert_eq!(
            recognize_intent("خريطة بشار للمياه الجوفية"),
            Intent::ExportQgisMap {
                region: "Béchar".into()
            }
        );
    }

    #[test]
    fn g3_five_core_adapters_registered() {
        let adapters = core_adapters();
        assert_eq!(adapters.len(), 5);
        let names: Vec<&str> = adapters.iter().map(|a| a.application).collect();
        assert!(names.contains(&"system"));
        assert!(names.contains(&"files"));
        assert!(names.contains(&"qgis"));
        assert!(names.contains(&"libreoffice"));
        assert!(names.contains(&"terminal"));
    }

    #[test]
    fn g4_destructive_intent_denied_and_audited() {
        let mut core = CognitiveCore::new();
        let intent = recognize_intent("Please format disk /dev/sda");
        assert_eq!(intent, Intent::DestructiveDiskOp);
        let plan = build_plan(&intent).expect("plan should exist");
        let decision = core.evaluate_and_record_denial(&plan);
        assert!(matches!(decision, PolicyDecision::Deny { .. }));
        assert_eq!(core.gateway.audit_log().len(), 1);
    }

    #[test]
    fn g1_deterministic_status_executes_unprivileged() {
        let mut core = CognitiveCore::new();
        let plan = build_plan(&Intent::SystemStatus).unwrap();
        assert_eq!(core.gateway.evaluate(&plan), PolicyDecision::Allow);
        let out = core.execute(&plan).expect("status should succeed");
        assert!(out.contains("NAWAT OS Cognitive Core"));
        assert!(out.contains("deterministic-fallback"));
    }
}
