//! Local AI Model Router — Design 2.0, Section 04.
//!
//! Routes requests to a local Ollama / llama.cpp endpoint when available,
//! and cleanly falls back to deterministic rules when offline or unreachable.
//! Model outputs are always treated as untrusted inputs and verified by NTL.

use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ModelRouterConfig {
    pub endpoint: String,
    pub model: String,
    pub connect_timeout_ms: u64,
}

impl Default for ModelRouterConfig {
    fn default() -> Self {
        Self {
            endpoint: std::env::var("NAWAT_LLM_URL")
                .unwrap_or_else(|_| "127.0.0.1:11434".to_string()),
            model: std::env::var("NAWAT_LLM_MODEL")
                .unwrap_or_else(|_| "qwen2.5:7b".to_string()),
            connect_timeout_ms: 200,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteBackend {
    LocalLlm { endpoint: String, model: String },
    DeterministicFallback,
}

/// Checks if the configured local LLM socket is reachable within a short timeout.
pub fn probe_backend(config: &ModelRouterConfig) -> RouteBackend {
    let addr = config
        .endpoint
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("127.0.0.1:11434");

    if let Ok(sock_addr) = addr.parse::<SocketAddr>() {
        let timeout = Duration::from_millis(config.connect_timeout_ms);
        if TcpStream::connect_timeout(&sock_addr, timeout).is_ok() {
            return RouteBackend::LocalLlm {
                endpoint: addr.to_string(),
                model: config.model.clone(),
            };
        }
    }

    RouteBackend::DeterministicFallback
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreachable_endpoint_falls_back_deterministically() {
        let cfg = ModelRouterConfig {
            endpoint: "127.0.0.1:1".to_string(),
            model: "test".to_string(),
            connect_timeout_ms: 50,
        };
        assert_eq!(probe_backend(&cfg), RouteBackend::DeterministicFallback);
    }
}
