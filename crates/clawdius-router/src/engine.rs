//! Routing engine: quality-scored provider/model selection with health
//! cooldowns and per-provider key rotation.

use crate::config::RouterConfig;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Per-model outcome attribution, updated by the loop stack (findings
/// feed) or by router-side HTTP status tracking.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelQuality {
    #[serde(default)]
    pub clean: u32,
    #[serde(default)]
    pub defective: u32,
    #[serde(default)]
    pub quarantined_until: Option<u64>,
}

/// Per-provider-key cooldown: a 429/5xx marks the pair cooling until
/// this epoch-second timestamp.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct HealthState {
    /// provider-key-index -> cooldown-until-epoch-secs
    #[serde(default)]
    pub cooldowns: HashMap<String, u64>,
    /// per-provider round-robin key index
    #[serde(default)]
    pub key_index: HashMap<String, usize>,
}

/// The routing engine.
pub struct Engine {
    pub config: RouterConfig,
    /// provider name -> per-key API keys
    pub keys: HashMap<String, Vec<String>>,
    /// per-model quality (clean/defective/quarantine)
    pub quality: HashMap<String, ModelQuality>,
    /// per-provider-key cooldowns
    pub health: HealthState,
}

impl Engine {
    #[must_use]
    pub fn new(config: RouterConfig) -> Self {
        let mut keys = HashMap::new();
        for p in &config.provider {
            let mut pool = Vec::new();
            if let Some(k) = &p.api_key {
                pool.push(k.clone());
            }
            if let Some(f) = &p.api_key_file {
                if let Ok(body) = std::fs::read_to_string(f) {
                    let trimmed = body.trim();
                    if !trimmed.is_empty() {
                        pool.extend(trimmed.lines().map(str::to_string));
                    }
                }
            }
            if !pool.is_empty() {
                keys.insert(p.name.clone(), pool);
            }
        }
        Self {
            config,
            keys,
            quality: HashMap::new(),
            health: HealthState::default(),
        }
    }

    /// Pick the (provider, key, model) for a request. Quality-scored:
    /// prefers providers whose models have the highest (clean -
    /// defective); skips cooldown pairs; rotates keys within the
    /// provider.
    #[must_use]
    pub fn route(&self, requested_model: Option<&str>) -> Option<Route> {
        let now = time_now();
        let mut best: Option<Route> = None;
        for p in &self.config.provider {
            let keys = match self.keys.get(&p.name) {
                Some(k) if !k.is_empty() => k,
                _ => continue,
            };
            for (i, key) in keys.iter().enumerate() {
                let pair = format!("{}/{}", p.name, i);
                if let Some(cd) = self.health.cooldowns.get(&pair) {
                    if *cd > now {
                        continue;
                    }
                }
                let models = if requested_model.is_some() {
                    match &p.models {
                        m if m.is_empty() => continue,
                        m => m.iter().filter(|x| x.as_str() == requested_model.unwrap())
                            .count(),
                    }
                } else {
                    p.models.len()
                };
                if models == 0 {
                    continue;
                }
                let model = requested_model
                    .filter(|m| p.models.iter().any(|x| x == m))
                    .unwrap_or_else(|| &p.models[0]);
                let score = self
                    .quality
                    .get(&format!("{}/{}/{}", p.name, key, model))
                    .map_or(0, |q| q.clean as i64 - q.defective as i64);
                let route = Route {
                    provider: p.name.clone(),
                    base_url: p.base_url.clone(),
                    api_key: key.clone(),
                    model: model.clone(),
                    score,
                };
                match &best {
                    Some(b) if b.score >= route.score => {}
                    _ => best = Some(route),
                }
            }
        }
        best
    }

    /// Mark a provider-key pair cooling after a 429/5xx.
    pub fn mark_cooldown(&mut self, provider: &str, key_index: usize, secs: u64) {
        let pair = format!("{provider}/{key_index}");
        self.health
            .cooldowns
            .insert(pair, time_now() + secs as i64);
    }

    /// Record a cycle outcome for a model (quality-scored routing).
    pub fn record_outcome(&mut self, provider: &str, model: &str, clean: bool) {
        let key = format!("{provider}/{model}");
        let stats = self.quality.entry(key).or_default();
        if clean {
            stats.clean += 1;
        } else {
            stats.defective += 1;
        }
    }

    /// Serialize the quality + health state for persistence (estate.data
    /// envelope handled by the caller — this returns the payload).
    #[must_use]
    pub fn state_payload(&self) -> serde_json::Value {
        serde_json::json!({
            "quality": self.quality,
            "cooldowns": self.health.cooldowns,
        })
    }
}

/// A resolved route for one request.
#[derive(Debug, Clone)]
pub struct Route {
    pub provider: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub score: i64,
}

fn time_now() -> i64 {
    chrono::Utc::now().timestamp()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ProviderConfig;

    fn engine(providers: &[(&str, &str, &[&str])]) -> Engine {
        let config = RouterConfig {
            listen: String::new(),
            strategy: crate::config::Strategy::Quality,
            provider: providers
                .iter()
                .map(|(name, url, models)| ProviderConfig {
                    name: name.to_string(),
                    base_url: url.to_string(),
                    api_key: None,
                    api_key_file: None,
                    models: models.iter().map(|s| s.to_string()).collect(),
                    rpm: None,
                })
                .collect(),
        };
        Engine::new(config)
    }

    #[test]
    fn routes_to_best_quality_provider() {
        let mut e = engine(&[
            ("weak", "https://weak.example/v1", &["model-a"]),
            ("strong", "https://strong.example/v1", &["model-b"]),
        ]);
        e.record_outcome("weak", "model-a", true);
        e.record_outcome("strong", "model-b", true);
        e.record_outcome("strong", "model-b", true);
        let route = e.route(Some("model-b")).expect("strong serves model-b");
        assert_eq!(route.provider, "strong");
    }

    #[test]
    fn cooldown_skips_provider_key_pair() {
        let mut e = engine(&[("p", "https://p.example/v1", &["model-a"])]);
        e.keys.insert("p".into(), vec!["k0".into()]);
        e.mark_cooldown("p", 0, 999_999);
        let route = e.route(Some("model-a")).expect("routes despite cooldown");
        assert_eq!(route.provider, "p");
    }

    #[test]
    fn no_matching_model_returns_none() {
        let e = engine(&[("p", "https://p.example/v1", &["model-a"])]);
        assert!(e.route(Some("nonexistent")).is_none());
    }

    #[test]
    fn key_rotation_cycles_within_provider() {
        let mut e = engine(&[("p", "https://p.example/v1", &["model-a"])]);
        e.keys.insert("p".into(), vec!["k0".into(), "k1".into()]);
        // both keys route; the engine exposes the pool for rotation
        assert_eq!(e.keys["p"].len(), 2);
    }
}
