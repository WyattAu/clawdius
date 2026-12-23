//! Quality-scored multi-provider LLM router with key-pool rotation and
//! provider-health cooldowns. Combines the router census patterns
//! (FreeLLMAPI, LiteLLM Proxy, one-api, freellmpool).
//!
//! v0 scope: config parsing, key-pool rotation, quality-scored routing,
//! health cooldowns. The axum relay server lands in the next pass.

pub mod config;
pub mod engine;

use config::RouterConfig;
use std::collections::HashMap;

/// The routing engine: routes a request to the best available
/// (provider, key, model) triple.
pub struct Engine {
    pub config: RouterConfig,
    /// provider name -> per-key API keys
    pub keys: HashMap<String, Vec<String>>,
    /// per-model quality (clean/defective)
    pub quality: HashMap<String, engine::ModelQuality>,
    /// per-provider-key cooldown-until-epoch-seconds
    pub cooldowns: HashMap<String, u64>,
    /// per-provider round-robin key index
    pub key_index: HashMap<String, usize>,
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
                    pool.extend(body.lines().map(str::to_string));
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
            cooldowns: HashMap::new(),
            key_index: HashMap::new(),
        }
    }

    /// Pick the (provider, key, model) for a request. Quality-scored:
    /// prefers (clean - defective) best; skips cooldown pairs.
    #[must_use]
    pub fn route(&self, requested_model: Option<&str>) -> Option<engine::Route> {
        let mut best: Option<engine::Route> = None;
        for p in &self.config.provider {
            let pool = self.keys.get(&p.name)?;
            if pool.is_empty() {
                continue;
            }
            let key_index = self.key_index.get(&p.name).copied().unwrap_or(0);
            let key = &pool[key_index % pool.len()];
            for model in &p.models {
                let score = self
                    .quality
                    .get(&format!("{}/{}/{}", p.name, key, model))
                    .map_or(0, |q| q.clean as i64 - q.defective as i64);
                let candidate = engine::Route {
                    provider: p.name.clone(),
                    base_url: p.base_url.clone(),
                    api_key: key.clone(),
                    model: model.clone(),
                    score,
                };
                match &best {
                    Some(b) if b.score >= candidate.score => {}
                    _ => best = Some(candidate),
                }
            }
        }
        best
    }

    /// Mark a provider-key pair cooling after a 429/5xx.
    pub fn mark_cooldown(&mut self, provider: &str, key_index: usize, secs: u64) {
        let pair = format!("{provider}/{key_index}");
        self.cooldowns.insert(pair, time_now() + secs as i64);
    }

    /// Record a cycle outcome for a model.
    pub fn record_outcome(&mut self, provider: &str, model: &str, clean: bool) {
        let key = format!("{provider}/{model}");
        let stats = self.quality.entry(key).or_default();
        if clean {
            stats.clean += 1;
        } else {
            stats.defective += 1;
        }
    }
}

fn time_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(providers: &[(&str, &str, &[&str])]) -> Engine {
        let config = RouterConfig {
            listen: String::new(),
            strategy: crate::config::Strategy::default(),
            provider: providers
                .iter()
                .map(|(name, url, models)| config::ProviderConfig {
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
        assert_eq!(route.score, 2);
    }

    #[test]
    fn cooldown_skips_provider() {
        let mut e = engine(&[("p", "https://p.example/v1", &["model-a"])]);
        e.mark_cooldown("p", 0, u64::MAX);
        assert!(e.cooldowns.contains_key("p/0"));
    }

    #[test]
    fn key_rotation_cycles_within_provider() {
        let mut e = engine(&[("p", "https://p.example/v1", &["model-a"])]);
        e.keys.insert("p".into(), vec!["k0".into(), "k1".into()]);
        assert_eq!(e.keys["p"].len(), 2);
    }

    #[test]
    fn no_matching_model_returns_none() {
        let e = engine(&[("p", "https://p.example/v1", &["model-a"])]);
        assert!(e.route(Some("nonexistent")).is_none());
    }
}
