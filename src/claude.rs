use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::api::AiClient;

// API バージョン定数
const ANTHROPIC_API_VERSION: &str = "2023-06-01";

#[derive(Debug, Serialize)]
struct ClaudeRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<Message>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<ContentBlock>,
}

#[derive(Debug, Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    content_type: String,
    text: Option<String>,
}

pub struct ClaudeClient {
    api_key: String,
    model: String,
    timeout: Duration,
}

impl ClaudeClient {
    pub fn new(api_key: String, model: String, timeout_seconds: u64) -> Self {
        Self {
            api_key,
            model,
            timeout: Duration::from_secs(timeout_seconds),
        }
    }

    /// プロンプトが正常か確認（テスト用）
    #[allow(dead_code)]
    pub fn validate_prompt(prompt: &str) -> bool {
        !prompt.is_empty()
    }
}

#[async_trait]
impl AiClient for ClaudeClient {
    async fn call(&self, prompt: &str) -> Result<String> {
        let client = Client::builder()
            .timeout(self.timeout)
            .build()
            .context("HTTPクライアントの構築に失敗")?;

        let url = "https://api.anthropic.com/v1/messages";

        let request = ClaudeRequest {
            model: self.model.clone(),
            max_tokens: 4096,
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
        };

        let response = client
            .post(url)
            .header("Content-Type", "application/json")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", ANTHROPIC_API_VERSION)
            .json(&request)
            .send()
            .await
            .context("Claude API へのリクエスト送信に失敗")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Claude API エラー: {} - {}", status, error_text);
        }

        let response_json = response
            .json::<ClaudeResponse>()
            .await
            .context("Claude API レスポンスのパースに失敗")?;

        response_json
            .content
            .iter()
            .find(|block| block.content_type == "text")
            .and_then(|block| block.text.clone())
            .ok_or_else(|| anyhow::anyhow!("Claude API から有効なレスポンスが得られません"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = ClaudeClient::new(
            "test_key".to_string(),
            "claude-sonnet-4-20250514".to_string(),
            30,
        );
        assert_eq!(client.api_key, "test_key");
        assert_eq!(client.model, "claude-sonnet-4-20250514");
    }

    #[test]
    fn test_validate_prompt() {
        assert!(ClaudeClient::validate_prompt("some prompt"));
        assert!(!ClaudeClient::validate_prompt(""));
    }
}
