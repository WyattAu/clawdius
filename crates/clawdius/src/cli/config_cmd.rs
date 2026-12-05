use super::{ConfigAction, OutputFormat};

use anyhow::Context;
use std::path::PathBuf;

pub(super) fn handle_config(
    action: ConfigAction,
    config_path: Option<PathBuf>,
    _output_format: OutputFormat,
) -> anyhow::Result<()> {
    use clawdius_core::config::Config;

    let config_file =
        config_path.unwrap_or_else(|| std::path::PathBuf::from(".clawdius/config.toml"));

    match action {
        ConfigAction::Show => {
            let config = if config_file.exists() {
                Config::load(&config_file)?
            } else {
                Config::default()
            };
            let toml_str = toml::to_string_pretty(&config)?;
            // Mask API keys before displaying
            let masked = mask_api_keys(&toml_str);
            println!("{masked}");
        },

        ConfigAction::Get { key } => {
            let config = if config_file.exists() {
                Config::load(&config_file)?
            } else {
                Config::default()
            };
            let value = get_config_value(&config, &key)?;
            // Secret-suffixed keys never print their value.
            let redacted = ["key", "secret", "token", "password", "credential"]
                .iter()
                .any(|suffix| key.to_lowercase().ends_with(suffix));
            if redacted {
                println!("REDACTED");
            } else {
                println!("{value}");
            }
        },

        ConfigAction::Set { key, value } => {
            let mut config = if config_file.exists() {
                Config::load(&config_file)?
            } else {
                Config::default()
            };
            set_config_value(&mut config, &key, &value)?;
            // Ensure parent directory exists
            if let Some(parent) = config_file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            config.save(&config_file)?;
            println!(
                "✅ Set {} = {}",
                key,
                if key.contains("api_key") || key.contains("key") {
                    "***"
                } else {
                    &value
                }
            );
            println!("   Config saved to {}", config_file.display());
        },

        ConfigAction::Path => {
            println!("{}", config_file.display());
        },

        ConfigAction::List => {
            println!("Available config keys:");
            println!();
            println!("  llm.default_provider       Default LLM provider (anthropic, openai, openrouter, ollama)");
            println!("  llm.max_tokens            Max tokens per response (default: 4096)");
            println!("  llm.anthropic.model       Anthropic model name");
            println!("  llm.anthropic.api_key      Anthropic API key");
            println!("  llm.anthropic.api_key_env  Env var for Anthropic API key");
            println!("  llm.openai.model          OpenAI model name");
            println!("  llm.openai.api_key         OpenAI API key");
            println!("  llm.openai.api_key_env     Env var for OpenAI API key");
            println!("  llm.ollama.model          Ollama model name");
            println!("  llm.ollama.base_url        Ollama server URL");
            println!("  session.max_context        Max context window messages");
            println!("  session.max_history        Max history messages stored");
            println!("  output.format              Output format (text, json)");
            println!();
            println!("Environment variables (override config):");
            println!("  ANTHROPIC_API_KEY          Anthropic API key");
            println!("  OPENAI_API_KEY             OpenAI API key");
            println!("  OPENROUTER_API_KEY          OpenRouter API key");
            println!("  OPENROUTER_MODEL            OpenRouter model override");
        },
    }

    Ok(())
}

/// Get a config value by dot-separated key path (e.g. "`llm.default_provider`").
fn get_config_value(config: &clawdius_core::config::Config, key: &str) -> anyhow::Result<String> {
    let parts: Vec<&str> = key.split('.').collect();
    match parts.as_slice() {
        ["llm", "default_provider"] => Ok(config
            .llm
            .default_provider
            .clone()
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "max_tokens"] => Ok(config.llm.max_tokens.to_string()),
        ["llm", "anthropic", "model"] => Ok(config
            .llm
            .anthropic
            .as_ref()
            .and_then(|p| p.model.clone())
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "anthropic", "api_key"] => Ok(config
            .llm
            .anthropic
            .as_ref()
            .and_then(|p| p.api_key.clone())
            .map_or_else(|| "(not set)".to_string(), |_| "***".to_string())),
        ["llm", "anthropic", "api_key_env"] => Ok(config
            .llm
            .anthropic
            .as_ref()
            .and_then(|p| p.api_key_env.clone())
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "anthropic", "base_url"] => Ok(config
            .llm
            .anthropic
            .as_ref()
            .and_then(|p| p.base_url.clone())
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "openai", "model"] => Ok(config
            .llm
            .openai
            .as_ref()
            .and_then(|p| p.model.clone())
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "openai", "api_key"] => Ok(config
            .llm
            .openai
            .as_ref()
            .and_then(|p| p.api_key.clone())
            .map_or_else(|| "(not set)".to_string(), |_| "***".to_string())),
        ["llm", "openai", "api_key_env"] => Ok(config
            .llm
            .openai
            .as_ref()
            .and_then(|p| p.api_key_env.clone())
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "openai", "base_url"] => Ok(config
            .llm
            .openai
            .as_ref()
            .and_then(|p| p.base_url.clone())
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "ollama", "model"] => Ok(config
            .llm
            .ollama
            .as_ref()
            .and_then(|p| p.model.clone())
            .unwrap_or_else(|| "(not set)".to_string())),
        ["llm", "ollama", "base_url"] => Ok(config.llm.ollama.as_ref().map_or_else(
            || "http://localhost:11434".to_string(),
            |p| p.base_url.clone(),
        )),
        _ => anyhow::bail!(
            "Unknown config key: {key}. Run 'clawdius config list' for available keys."
        ),
    }
}

/// Set a config value by dot-separated key path.
fn set_config_value(
    config: &mut clawdius_core::config::Config,
    key: &str,
    value: &str,
) -> anyhow::Result<()> {
    use clawdius_core::config::{OllamaConfig, ProviderConfig};

    let parts: Vec<&str> = key.split('.').collect();
    match parts.as_slice() {
        ["llm", "default_provider"] => {
            config.llm.default_provider = Some(value.to_string());
        },
        ["llm", "max_tokens"] => {
            config.llm.max_tokens = value.parse().context("max_tokens must be a number")?;
        },
        ["llm", "anthropic", "model"] => {
            let provider = config.llm.anthropic.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.model = Some(value.to_string());
        },
        ["llm", "anthropic", "api_key"] => {
            let provider = config.llm.anthropic.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.api_key = Some(value.to_string());
        },
        ["llm", "anthropic", "api_key_env"] => {
            let provider = config.llm.anthropic.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.api_key_env = Some(value.to_string());
        },
        ["llm", "anthropic", "base_url"] => {
            let provider = config.llm.anthropic.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.base_url = Some(value.to_string());
        },
        ["llm", "openai", "model"] => {
            let provider = config.llm.openai.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.model = Some(value.to_string());
        },
        ["llm", "openai", "api_key"] => {
            let provider = config.llm.openai.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.api_key = Some(value.to_string());
        },
        ["llm", "openai", "api_key_env"] => {
            let provider = config.llm.openai.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.api_key_env = Some(value.to_string());
        },
        ["llm", "openai", "base_url"] => {
            let provider = config.llm.openai.get_or_insert(ProviderConfig {
                model: None,
                api_key_env: None,
                api_key: None,
                base_url: None,
            });
            provider.base_url = Some(value.to_string());
        },
        ["llm", "ollama", "model"] => {
            let ollama = config.llm.ollama.get_or_insert_with(|| OllamaConfig {
                model: None,
                base_url: "http://localhost:11434".to_string(),
            });
            ollama.model = Some(value.to_string());
        },
        ["llm", "ollama", "base_url"] => {
            let ollama = config.llm.ollama.get_or_insert_with(|| OllamaConfig {
                model: None,
                base_url: "http://localhost:11434".to_string(),
            });
            ollama.base_url = value.to_string();
        },
        _ => anyhow::bail!(
            "Unknown config key: {key}. Run 'clawdius config list' for available keys."
        ),
    }
    Ok(())
}

/// Mask API key values in TOML output for safe display.
fn mask_api_keys(toml: &str) -> String {
    let mut result = toml.to_string();
    if let Ok(re) = regex::Regex::new(r#"(\w*_?key\w*\s*=\s*)"[^"]{8,}""#) {
        result = re.replace_all(&result, r#"${1}"***""#).to_string();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_api_keys_masks_long_key() {
        let input = r#"api_key = "sk-12345678abcdef""#;
        let result = mask_api_keys(input);
        assert_eq!(result, r#"api_key = "***""#);
    }

    #[test]
    fn test_mask_api_keys_preserves_short_key() {
        let input = r#"api_key = "short""#;
        let result = mask_api_keys(input);
        assert_eq!(result, input);
    }

    #[test]
    fn test_mask_api_keys_no_match() {
        let input = r#"model = "claude-3""#;
        let result = mask_api_keys(input);
        assert_eq!(result, input);
    }

    #[test]
    fn test_mask_api_keys_multiple_keys() {
        let input = r#"api_key = "sk-12345678"
openai_key = "sk-87654321abcdef""#;
        let result = mask_api_keys(input);
        assert!(result.contains(r#"api_key = "***""#));
        assert!(result.contains(r#"openai_key = "***""#));
        assert!(!result.contains("sk-"));
    }

    #[test]
    fn test_mask_api_keys_preserves_other_fields() {
        let input = r#"provider = "anthropic"
model = "claude-3-opus"
api_key = "sk-12345678""#;
        let result = mask_api_keys(input);
        assert!(result.contains("provider = \"anthropic\""));
        assert!(result.contains("model = \"claude-3-opus\""));
        assert!(result.contains("api_key = \"***\""));
    }

    #[test]
    fn test_mask_api_keys_empty_string() {
        let result = mask_api_keys("");
        assert_eq!(result, "");
    }

    #[test]
    fn test_mask_api_keys_exactly_8_chars() {
        let input = r#"api_key = "12345678""#;
        let result = mask_api_keys(input);
        assert_eq!(result, r#"api_key = "***""#);
    }

    #[test]
    fn test_mask_api_keys_7_chars_preserved() {
        let input = r#"api_key = "1234567""#;
        assert_eq!(mask_api_keys(input), input);
    }

    #[test]
    fn test_mask_api_keys_underscore_key_name() {
        let input = r#"my_api_key = "abcdefghij""#;
        let result = mask_api_keys(input);
        assert!(result.contains("my_api_key = \"***\""));
    }

    #[test]
    fn test_mask_api_keys_key_with_prefix() {
        let input = r#"anthropic_api_key = "sk-longkey12345""#;
        let result = mask_api_keys(input);
        assert!(result.contains("anthropic_api_key = \"***\""));
    }

    // --- get_config_value / set_config_value tests ---

    fn default_config() -> clawdius_core::config::Config {
        clawdius_core::config::Config::default()
    }

    #[test]
    fn test_get_default_provider_unset() {
        let config = default_config();
        let value = get_config_value(&config, "llm.default_provider").unwrap();
        assert_eq!(value, "(not set)");
    }

    #[test]
    fn test_get_max_tokens_default() {
        let config = default_config();
        let value = get_config_value(&config, "llm.max_tokens").unwrap();
        assert_eq!(value, config.llm.max_tokens.to_string());
    }

    #[test]
    fn test_get_anthropic_model_unset() {
        let config = default_config();
        let value = get_config_value(&config, "llm.anthropic.model").unwrap();
        assert_eq!(value, "(not set)");
    }

    #[test]
    fn test_get_ollama_base_url_default() {
        let config = default_config();
        let value = get_config_value(&config, "llm.ollama.base_url").unwrap();
        assert_eq!(value, "http://localhost:11434");
    }

    #[test]
    fn test_get_unknown_key_errors() {
        let config = default_config();
        assert!(get_config_value(&config, "unknown.key").is_err());
    }

    #[test]
    fn test_set_default_provider() {
        let mut config = default_config();
        set_config_value(&mut config, "llm.default_provider", "openai").unwrap();
        assert_eq!(config.llm.default_provider.as_deref(), Some("openai"));
    }

    #[test]
    fn test_set_max_tokens() {
        let mut config = default_config();
        set_config_value(&mut config, "llm.max_tokens", "8192").unwrap();
        assert_eq!(config.llm.max_tokens, 8192);
    }

    #[test]
    fn test_set_max_tokens_invalid_errors() {
        let mut config = default_config();
        assert!(set_config_value(&mut config, "llm.max_tokens", "not_a_number").is_err());
    }

    #[test]
    fn test_set_anthropic_model() {
        let mut config = default_config();
        set_config_value(&mut config, "llm.anthropic.model", "claude-3-opus").unwrap();
        assert_eq!(
            config
                .llm
                .anthropic
                .as_ref()
                .and_then(|p| p.model.as_deref()),
            Some("claude-3-opus")
        );
    }

    #[test]
    fn test_set_anthropic_api_key() {
        let mut config = default_config();
        set_config_value(&mut config, "llm.anthropic.api_key", "sk-test123").unwrap();
        assert_eq!(
            config
                .llm
                .anthropic
                .as_ref()
                .and_then(|p| p.api_key.as_deref()),
            Some("sk-test123")
        );
    }

    #[test]
    fn test_set_ollama_base_url() {
        let mut config = default_config();
        set_config_value(&mut config, "llm.ollama.base_url", "http://custom:1234").unwrap();
        assert_eq!(
            config.llm.ollama.as_ref().map(|o| o.base_url.as_str()),
            Some("http://custom:1234")
        );
    }

    #[test]
    fn test_set_unknown_key_errors() {
        let mut config = default_config();
        assert!(set_config_value(&mut config, "nonexistent.key", "value").is_err());
    }

    #[test]
    fn test_get_set_roundtrip_anthropic_model() {
        let mut config = default_config();
        set_config_value(&mut config, "llm.anthropic.model", "claude-3").unwrap();
        let value = get_config_value(&config, "llm.anthropic.model").unwrap();
        assert_eq!(value, "claude-3");
    }

    #[test]
    fn test_get_anthropic_api_key_masked() {
        let mut config = default_config();
        set_config_value(&mut config, "llm.anthropic.api_key", "sk-longapikey123").unwrap();
        let value = get_config_value(&config, "llm.anthropic.api_key").unwrap();
        // API keys are masked on read
        assert_eq!(value, "***");
    }
}
