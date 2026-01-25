use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub api_key: String,
    pub timeout_seconds: u64,
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;
        
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)
                .context("設定ファイルの読み込みに失敗")?;
            toml::from_str(&content)
                .context("設定ファイルのパースに失敗")
        } else {
            // 環境変数から取得
            let api_key = std::env::var("GEMINI_API_KEY")
                .context("GEMINI_API_KEY環境変数が設定されていません")?;
            
            Ok(Config {
                api_key,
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

    pub fn get_api_key() -> Result<String> {
        Self::load().map(|config| config.api_key)
    }

    pub fn get_timeout_seconds() -> Result<u64> {
        Self::load().map(|config| config.timeout_seconds)
    }
}
