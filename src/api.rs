use anyhow::Result;
use async_trait::async_trait;

/// AI API クライアントの共通インターフェース
#[async_trait]
pub trait AiClient {
    /// プロンプトを送信してレスポンスを取得
    async fn call(&self, prompt: &str) -> Result<String>;
}
