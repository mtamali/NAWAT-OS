//! Configurable AI LLM Router — Design 2.0+
//!
//! Supports local Ollama, llama.cpp, OpenAI-compatible endpoints, and
//! deterministic fallback when offline or unconfigured.
//! Model outputs remain untrusted inputs gated by the NAWAT Trust Layer (NTL).

use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmProvider {
    Ollama,
    LlamaCpp,
    OpenAiCompatible,
    Deterministic,
}

impl LlmProvider {
    pub fn from_str_name(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "ollama" => LlmProvider::Ollama,
            "llamacpp" | "llama.cpp" | "llama_cpp" => LlmProvider::LlamaCpp,
            "openai" | "openai-compatible" | "openai_compatible" | "custom" => {
                LlmProvider::OpenAiCompatible
            }
            _ => LlmProvider::Deterministic,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            LlmProvider::Ollama => "ollama",
            LlmProvider::LlamaCpp => "llama.cpp",
            LlmProvider::OpenAiCompatible => "openai-compatible",
            LlmProvider::Deterministic => "deterministic",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ModelRouterConfig {
    pub provider: LlmProvider,
    pub endpoint: String,
    pub model: String,
    pub connect_timeout_ms: u64,
}

impl Default for ModelRouterConfig {
    fn default() -> Self {
        let provider = std::env::var("NAWAT_LLM_PROVIDER")
            .map(|v| LlmProvider::from_str_name(&v))
            .unwrap_or(LlmProvider::Ollama);
        let default_endpoint = match provider {
            LlmProvider::LlamaCpp => "127.0.0.1:8080",
            _ => "127.0.0.1:11434",
        };
        Self {
            provider,
            endpoint: std::env::var("NAWAT_LLM_URL")
                .unwrap_or_else(|_| default_endpoint.to_string()),
            model: std::env::var("NAWAT_LLM_MODEL")
                .unwrap_or_else(|_| "qwen2.5:7b".to_string()),
            connect_timeout_ms: 200,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteBackend {
    LocalLlm {
        provider: LlmProvider,
        endpoint: String,
        model: String,
    },
    DeterministicFallback,
}

/// Checks if the configured LLM endpoint is reachable within a short timeout.
pub fn probe_backend(config: &ModelRouterConfig) -> RouteBackend {
    if config.provider == LlmProvider::Deterministic {
        return RouteBackend::DeterministicFallback;
    }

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
                provider: config.provider.clone(),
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
            provider: LlmProvider::Ollama,
            endpoint: "127.0.0.1:1".to_string(),
            model: "test".to_string(),
            connect_timeout_ms: 50,
        };
        assert_eq!(probe_backend(&cfg), RouteBackend::DeterministicFallback);
    }

    #[test]
    fn provider_parsing_handles_all_supported_types() {
        assert_eq!(LlmProvider::from_str_name("ollama"), LlmProvider::Ollama);
        assert_eq!(LlmProvider::from_str_name("llama.cpp"), LlmProvider::LlamaCpp);
        assert_eq!(
            LlmProvider::from_str_name("openai-compatible"),
            LlmProvider::OpenAiCompatible
        );
        assert_eq!(
            LlmProvider::from_str_name("deterministic"),
            LlmProvider::Deterministic
        );
    }
}
