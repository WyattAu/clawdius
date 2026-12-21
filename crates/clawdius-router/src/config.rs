//! Router roster: providers, keys, models, and quality — parsed from a
//! TOML file. The roster is the router's whole configuration.

use serde::Deserialize;

/// The full router configuration.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct RouterConfig {
    /// Listen address for the OpenAI-compatible relay server.
    #[serde(default = "default_listen")]
    pub listen: String,
    /// One entry per free-tier provider.
    #[serde(default)]
    pub provider: Vec<ProviderConfig>,
    /// Routing strategy: "quality" (default), "round-robin".
    #[serde(default)]
    pub strategy: Strategy,
}

fn default_listen() -> String {
    "0.0.0.0:8990".into()
}

/// Per-provider key pool and model list.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ProviderConfig {
    /// Short name used in logs and quality attribution.
    pub name: String,
    /// OpenAI-compatible base URL (no trailing slash).
    pub base_url: String,
    /// Inline API key. Prefer `api_key_file` for anything persistent.
    #[serde(default)]
    pub api_key: Option<String>,
    /// File containing the key (0600), read at startup.
    #[serde(default)]
    pub api_key_file: Option<String>,
    /// Models the provider serves on the free tier.
    #[serde(default)]
    pub models: Vec<String>,
    /// Requests per minute cap (used for cooldown duration hints).
    #[serde(default)]
    pub rpm: Option<u32>,
}

/// Routing strategy.
#[derive(Debug, Clone, Default, serde::Deserialize, PartialEq, Eq)]
pub enum Strategy {
    /// Prefer models with clean gate-verified outcomes; quarantine models
    /// after repeated defective cycles. The default.
    #[default]
    Quality,
    /// Round-robin across providers without quality weighting.
    RoundRobin,
}

impl RouterConfig {
    /// Load from a TOML file.
    ///
    /// # Errors
    ///
    /// TOML parse failure or missing file.
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        toml::from_str(&raw).map_err(|e| format!("invalid roster: {e}"))
    }

    /// The provider serving `model`, if any.
    #[must_use]
    pub fn provider_for_model(&self, model: &str) -> Option<&ProviderConfig> {
        self.provider.iter().find(|p| p.models.iter().any(|m| m == model))
    }
}

use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_roster() {
        let raw = r#"
listen = "127.0.0.1:8990"
strategy = "quality"

[[provider]]
name = "groq"
base_url = "https://api.groq.com/openai/v1"
api_key_env = "GROQ_API_KEY"
models = ["openai/gpt-oss-120b", "qwen/qwen3.8-27b"]
rpm = 30

[[provider]]
name = "kilo"
base_url = "https://ai-gateway.kilo.ai/api/v1"
models = ["nvidia/nemotron-3.5-lightning:free"]
rpm = 200
"#;
        let cfg: RouterConfig = toml::from_str(raw).expect("parse");
        assert_eq!(cfg.listen, "127.0.0.1:8990");
        assert_eq!(cfg.provider.len(), 2);
        assert_eq!(cfg.provider[0].name, "groq");
        assert_eq!(cfg.provider[0].models.len(), 2);
        assert_eq!(cfg.strategy, Strategy::Quality);
    }

    #[test]
    fn finds_provider_for_model() {
        let raw = r#"
[[provider]]
name = "groq"
base_url = "https://api.groq.com/openai/v1"
models = ["openai/gpt-oss-120b"]

[[provider]]
name = "kilo"
base_url = "https://ai-gateway.kilo.ai/api/v1"
models = ["nvidia/nemotron-3.5-lightning:free"]
"#;
        let cfg: RouterConfig = toml::from_str(raw).expect("parse");
        assert!(cfg.provider_for_model("openai/gpt-oss-120b").is_some());
        assert!(cfg.provider_for_model("unknown-model").is_none());
    }
}
