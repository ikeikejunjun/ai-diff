use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::api::AiClient;

#[derive(Debug, Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Content {
    parts: Vec<Part>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Part {
    text: String,
}

#[derive(Debug, Deserialize)]
pub struct GeminiResponse {
    pub candidates: Vec<Candidate>,
}

#[derive(Debug, Deserialize)]
pub struct Candidate {
    pub content: Content,
}

pub struct GeminiClient {
    api_key: String,
    model: String,
    timeout: Duration,
}

impl GeminiClient {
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
impl AiClient for GeminiClient {
    async fn call(&self, prompt: &str) -> Result<String> {
        let client = Client::builder()
            .timeout(self.timeout)
            .build()
            .context("HTTPクライアントの構築に失敗")?;

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let request = GeminiRequest {
            contents: vec![Content {
                parts: vec![Part {
                    text: prompt.to_string(),
                }],
            }],
        };

        let response = client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Gemini API へのリクエスト送信に失敗")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!(
                "Gemini API エラー: {} - {}",
                status,
                error_text
            );
        }

        let response_json = response
            .json::<GeminiResponse>()
            .await
            .context("Gemini APIレスポンスのパースに失敗")?;

        response_json
            .candidates
            .first()
            .map(|c| c.content.parts.first().map(|p| p.text.clone()))
            .flatten()
            .ok_or_else(|| anyhow::anyhow!("Gemini APIから有効なレスポンスが得られません"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = GeminiClient::new(
            "test_key".to_string(),
            "gemini-2.5-flash".to_string(),
            30,
        );
        assert_eq!(client.api_key, "test_key");
        assert_eq!(client.model, "gemini-2.5-flash");
    }

    #[test]
    fn test_validate_prompt() {
        assert!(GeminiClient::validate_prompt("some prompt"));
        assert!(!GeminiClient::validate_prompt(""));
    }
}
