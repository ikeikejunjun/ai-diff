use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    /// Gemini API キー
    #[serde(default)]
    pub gemini_api_key: Option<String>,
    /// Claude API キー
    #[serde(default)]
    pub claude_api_key: Option<String>,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

fn default_timeout() -> u64 {
    30
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)
                .context("設定ファイルの読み込みに失敗")?;
            let mut config: Config = toml::from_str(&content)
                .context("設定ファイルのパースに失敗")?;

            // 設定ファイルに値がなければ環境変数からフォールバック
            if config.gemini_api_key.is_none() {
                config.gemini_api_key = std::env::var("GEMINI_API_KEY").ok();
            }
            if config.claude_api_key.is_none() {
                config.claude_api_key = std::env::var("ANTHROPIC_API_KEY").ok();
            }
            Ok(config)
        } else {
            // 環境変数から取得
            let gemini_api_key = std::env::var("GEMINI_API_KEY").ok();
            let claude_api_key = std::env::var("ANTHROPIC_API_KEY").ok();

            Ok(Config {
                gemini_api_key,
                claude_api_key,
                timeout_seconds: 30,
            })
        }
    }

    fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("設定ディレクトリが見つかりません")?
            .join("ai-diff");

        Ok(config_dir.join("config.toml"))
    }

    pub fn get_gemini_api_key() -> Result<String> {
        Self::load()?
            .gemini_api_key
            .filter(|k| !k.is_empty())
            .ok_or_else(|| anyhow::anyhow!("GEMINI_API_KEY が設定されていません。環境変数または設定ファイルの gemini_api_key を確認してください"))
    }

    pub fn get_claude_api_key() -> Result<String> {
        Self::load()?
            .claude_api_key
            .filter(|k| !k.is_empty())
            .ok_or_else(|| anyhow::anyhow!("ANTHROPIC_API_KEY が設定されていません。環境変数または設定ファイルの claude_api_key を確認してください"))
    }

    pub fn get_timeout_seconds() -> Result<u64> {
        Self::load().map(|config| config.timeout_seconds)
    }
}
