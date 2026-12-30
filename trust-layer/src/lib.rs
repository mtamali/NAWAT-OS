//! NAWAT Trust Layer (NTL) — Deterministic policy and execution boundary.
//!
//! Model outputs and retrieved documents are treated as **untrusted inputs**.
//! Every planned action is evaluated against a risk tier (0..=6) before execution.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// Risk tiers defined in NAWAT OS Design 2.0, Section 06.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskTier {
    /// Read authorized data or open apps: normal permissions.
    Tier0 = 0,
    /// Low-risk read/inspect operations: normal permissions.
    Tier1 = 1,
    /// Create files: scoped write grant.
    Tier2 = 2,
    /// Modify existing data: preview and confirmation per policy.
    Tier3 = 3,
    /// Install packages: explicit approval and package verification.
    Tier4 = 4,
    /// Change system services: Polkit authentication required.
    Tier5 = 5,
    /// Destructive disk or security operations: deny unsupported operations.
    Tier6 = 6,
}

impl fmt::Display for RiskTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tier {}", *self as u8)
    }
}

/// Deterministic decision returned by the Trust Layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyDecision {
    /// Safe to execute immediately under normal permissions.
    Allow,
    /// Must display exact operation, targets, and side effects to user first.
    RequireConfirmation { reason: String },
    /// Blocked unconditionally (e.g., Tier 6 destructive or disallowed tool).
    Deny { reason: String },
}

/// A typed action request evaluated by NTL before execution.
#[derive(Debug, Clone)]
pub struct ActionRequest {
    pub application: String,
    pub capability: String,
    pub risk_tier: RiskTier,
    pub permissions: Vec<String>,
    pub summary: String,
}

/// Structured audit record for every evaluated and/or executed action.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub timestamp_epoch_s: u64,
    pub application: String,
    pub capability: String,
    pub risk_tier: RiskTier,
    pub decision: String,
    pub outcome: String,
}

/// Deterministic policy engine with in-memory audit log.
#[derive(Debug, Default)]
pub struct TrustGateway {
    allowlisted_apps: Vec<String>,
    audit_log: Vec<AuditEntry>,
}

impl TrustGateway {
    pub fn new(allowlisted_apps: Vec<String>) -> Self {
        Self {
            allowlisted_apps,
            audit_log: Vec::new(),
        }
    }

    /// Evaluate an action request deterministically without consulting any AI model.
    pub fn evaluate(&self, req: &ActionRequest) -> PolicyDecision {
        if !self.allowlisted_apps.iter().any(|a| a == &req.application) {
            return PolicyDecision::Deny {
                reason: format!("Application '{}' is not on the NTL allowlist", req.application),
            };
        }

        match req.risk_tier {
            RiskTier::Tier0 | RiskTier::Tier1 => PolicyDecision::Allow,
            RiskTier::Tier2 => PolicyDecision::RequireConfirmation {
                reason: "Scoped write grant required to create files".into(),
            },
            RiskTier::Tier3 => PolicyDecision::RequireConfirmation {
                reason: "Preview and explicit confirmation required before modifying data".into(),
            },
            RiskTier::Tier4 => PolicyDecision::RequireConfirmation {
                reason: "Explicit approval and package signature verification required".into(),
            },
            RiskTier::Tier5 => PolicyDecision::RequireConfirmation {
                reason: "Polkit authentication required to modify system services".into(),
            },
            RiskTier::Tier6 => PolicyDecision::Deny {
                reason: "Destructive disk or security operation denied by NTL policy".into(),
            },
        }
    }

    /// Append an entry to the session audit log.
    pub fn record(&mut self, req: &ActionRequest, decision: &str, outcome: &str) {
        let timestamp_epoch_s = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        self.audit_log.push(AuditEntry {
            timestamp_epoch_s,
            application: req.application.clone(),
            capability: req.capability.clone(),
            risk_tier: req.risk_tier,
            decision: decision.to_string(),
            outcome: outcome.to_string(),
        });
    }

    pub fn audit_log(&self) -> &[AuditEntry] {
        &self.audit_log
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gateway() -> TrustGateway {
        TrustGateway::new(vec!["system".into(), "files".into(), "qgis".into()])
    }

    #[test]
    fn tier0_and_tier1_are_allowed() {
        let gw = gateway();
        let req = ActionRequest {
            application: "system".into(),
            capability: "status".into(),
            risk_tier: RiskTier::Tier0,
            permissions: vec!["system.read".into()],
            summary: "Read system status".into(),
        };
        assert_eq!(gw.evaluate(&req), PolicyDecision::Allow);
    }

    #[test]
    fn tier4_requires_confirmation() {
        let gw = gateway();
        let req = ActionRequest {
            application: "system".into(),
            capability: "install_package".into(),
            risk_tier: RiskTier::Tier4,
            permissions: vec!["packages.install".into()],
            summary: "Install qgis".into(),
        };
        assert!(matches!(
            gw.evaluate(&req),
            PolicyDecision::RequireConfirmation { .. }
        ));
    }

    #[test]
    fn tier6_is_denied() {
        let gw = gateway();
        let req = ActionRequest {
            application: "system".into(),
            capability: "format_disk".into(),
            risk_tier: RiskTier::Tier6,
            permissions: vec!["disk.write".into()],
            summary: "Format /dev/sda".into(),
        };
        assert!(matches!(gw.evaluate(&req), PolicyDecision::Deny { .. }));
    }

    #[test]
    fn unknown_app_is_denied() {
        let gw = gateway();
        let req = ActionRequest {
            application: "untrusted_app".into(),
            capability: "exec".into(),
            risk_tier: RiskTier::Tier0,
            permissions: vec![],
            summary: "Run untrusted tool".into(),
        };
        assert!(matches!(gw.evaluate(&req), PolicyDecision::Deny { .. }));
    }

    #[test]
    fn audit_log_records_decisions() {
        let mut gw = gateway();
        let req = ActionRequest {
            application: "files".into(),
            capability: "list_dir".into(),
            risk_tier: RiskTier::Tier1,
            permissions: vec!["files.read".into()],
            summary: "List files".into(),
        };
        gw.record(&req, "allow", "executed");
        assert_eq!(gw.audit_log().len(), 1);
        assert_eq!(gw.audit_log()[0].capability, "list_dir");
    }
}
