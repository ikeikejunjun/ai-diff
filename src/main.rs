mod api;
mod claude;
mod cli;
mod config;
mod diff;
mod gemini;
mod output;
mod prompt;

use anyhow::Result;
use api::AiClient;
use clap::Parser;
use cli::{ApiProvider, Cli};
use log::{info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let cli = Cli::parse();
    info!("ai-diff を起動します: {:?}", cli);

    // stdin から diff を読み込む
    info!("stdin から diff を読み込み中...");
    let diff_content = diff::DiffContent::from_stdin()?;
    let (file_count, added, removed) = diff_content.stats();
    info!(
        "Diff 読み込み完了: {} ファイル、+{} -{} 行",
        file_count, added, removed
    );

    // プロンプトを生成
    let prompt_builder =
        prompt::PromptBuilder::new(cli.lang.clone(), cli.format, cli.risk_level);
    let prompt = prompt_builder.build(&diff_content);

    // diff が巨大な場合はチャンク化
    let chunks = if diff_content.raw.len() > cli.max_chunk * 100 {
        info!("diff サイズが大きいため、チャンク化します");
        diff_content.chunk(cli.max_chunk)
    } else {
        vec![prompt.clone()]
    };

    // ドライラン: プロンプトを表示して終了
    if cli.dry_run {
        println!("=== プロンプト（ドライラン） ===\n");
        println!("{}", prompt);
        println!("\n=== チャンク数 === {}", chunks.len());
        return Ok(());
    }

    // プロバイダーに応じた API クライアントを生成
    let model = cli.effective_model();
    let timeout = config::Config::get_timeout_seconds().unwrap_or(30);

    let ai_client: Box<dyn AiClient> = match cli.provider {
        ApiProvider::Gemini => {
            let api_key = config::Config::get_gemini_api_key()?;
            Box::new(gemini::GeminiClient::new(api_key, model.clone(), timeout))
        }
        ApiProvider::Claude => {
            let api_key = config::Config::get_claude_api_key()?;
            Box::new(claude::ClaudeClient::new(api_key, model.clone(), timeout))
        }
    };

    // AI API を呼び出し
    info!("{} API ({}) に {} チャンク送信", cli.provider, model, chunks.len());

    let mut all_responses = String::new();
    for (i, chunk) in chunks.iter().enumerate() {
        info!("チャンク {}/{} を処理中...", i + 1, chunks.len());
        match ai_client.call(chunk).await {
            Ok(response) => {
                all_responses.push_str(&response);
                all_responses.push_str("\n\n---\n\n");
            }
            Err(e) => {
                warn!("チャンク {} の処理に失敗: {}", i + 1, e);
                return Err(e);
            }
        }
    }

    // 出力を整形
    let formatter = output::OutputFormatter::new(cli.format, !cli.no_color);
    let formatted = formatter.format(&all_responses);
    let final_output = output::OutputFormatter::add_warning_if_risky(&formatted);

    // 結果を出力
    println!("{}", final_output);

    info!("完了");
    Ok(())
}
