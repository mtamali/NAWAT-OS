//! NAWAT Memory — Design 2.0, Section 04.
//!
//! Provides local, inspectable, exportable, and deletable memory records
//! scoped across working, episodic, procedural, and preference categories.
//! Sensitive folders (e.g., `.ssh`, `.gnupg`, `.env`) are excluded by default.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const SENSITIVE_PATH_MARKERS: &[&str] = &[".ssh", ".gnupg", ".env", "id_rsa", "id_ed25519", "shadow"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryKind {
    Working,
    Episodic,
    Procedural,
    Preference,
}

impl MemoryKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            MemoryKind::Working => "working",
            MemoryKind::Episodic => "episodic",
            MemoryKind::Procedural => "procedural",
            MemoryKind::Preference => "preference",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryEntry {
    pub timestamp_epoch_s: u64,
    pub kind: MemoryKind,
    pub content: String,
}

/// Returns true if a path matches sensitive directories or files excluded by default.
pub fn is_sensitive_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    SENSITIVE_PATH_MARKERS.iter().any(|m| lower.contains(m))
}

#[derive(Debug)]
pub struct MemoryStore {
    entries: Vec<MemoryEntry>,
    file_path: Option<PathBuf>,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::in_memory()
    }
}

impl MemoryStore {
    pub fn in_memory() -> Self {
        Self {
            entries: Vec::new(),
            file_path: None,
        }
    }

    pub fn with_file(path: PathBuf) -> Self {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        Self {
            entries: Vec::new(),
            file_path: Some(path),
        }
    }

    pub fn record(&mut self, kind: MemoryKind, content: impl Into<String>) {
        let content = content.into();
        if is_sensitive_path(&content) {
            return;
        }
        let timestamp_epoch_s = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let entry = MemoryEntry {
            timestamp_epoch_s,
            kind,
            content,
        };
        if let Some(path) = &self.file_path {
            let _ = append_jsonl(path, &entry);
        }
        self.entries.push(entry);
    }

    pub fn entries(&self) -> &[MemoryEntry] {
        &self.entries
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        if let Some(path) = &self.file_path {
            let _ = fs::remove_file(path);
        }
    }

    pub fn export_json(&self) -> String {
        let items: Vec<String> = self
            .entries
            .iter()
            .map(|e| {
                format!(
                    r#"{{"ts":{},"kind":"{}","content":"{}"}}"#,
                    e.timestamp_epoch_s,
                    e.kind.as_str(),
                    escape_json(&e.content)
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }
}

fn append_jsonl(path: &Path, entry: &MemoryEntry) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(
        file,
        r#"{{"ts":{},"kind":"{}","content":"{}"}}"#,
        entry.timestamp_epoch_s,
        entry.kind.as_str(),
        escape_json(&entry.content)
    )
}

pub fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_paths_are_excluded_from_memory() {
        let mut store = MemoryStore::in_memory();
        store.record(MemoryKind::Episodic, "read /home/user/.ssh/id_rsa");
        store.record(MemoryKind::Episodic, "opened project README.md");
        assert_eq!(store.entries().len(), 1);
        assert!(store.entries()[0].content.contains("README.md"));
    }

    #[test]
    fn export_and_clear_work() {
        let mut store = MemoryStore::in_memory();
        store.record(MemoryKind::Preference, "language=ar_DZ");
        let exported = store.export_json();
        assert!(exported.contains("language=ar_DZ"));
        assert!(exported.contains("preference"));
        store.clear();
        assert!(store.entries().is_empty());
    }
}
