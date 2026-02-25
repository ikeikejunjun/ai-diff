use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ApiProvider {
    Gemini,
    Claude,
}

impl std::fmt::Display for ApiProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiProvider::Gemini => write!(f, "Gemini"),
            ApiProvider::Claude => write!(f, "Claude"),
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "ai-diff")]
#[command(about = "Git diff の出力を AI API で解説するCLIツール", long_about = None)]
pub struct Cli {
    /// 出力言語
    #[arg(short, long, default_value = "ja")]
    pub lang: String,

    /// AI プロバイダー (claude/gemini)
    #[arg(short, long, value_enum, default_value = "gemini")]
    pub provider: ApiProvider,

    /// モデル名（未指定時はプロバイダーのデフォルトを使用）
    #[arg(short, long)]
    pub model: Option<String>,

    /// 出力形式
    #[arg(short, long, value_enum, default_value = "markdown")]
    pub format: OutputFormat,

    /// 注意深さ
    #[arg(short, long, value_enum, default_value = "medium")]
    pub risk_level: RiskLevel,

    /// 1リクエストの最大行数
    #[arg(long, default_value_t = 300)]
    pub max_chunk: usize,

    /// 色なし出力
    #[arg(long)]
    pub no_color: bool,

    /// APIを呼ばずプロンプトを表示
    #[arg(long)]
    pub dry_run: bool,
}

impl Cli {
    /// プロバイダーに応じたデフォルトモデル名を返す
    pub fn effective_model(&self) -> String {
        self.model.clone().unwrap_or_else(|| match self.provider {
            ApiProvider::Gemini => "gemini-2.5-flash".to_string(),
            ApiProvider::Claude => "claude-sonnet-4-20250514".to_string(),
        })
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Markdown,
    Plain,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}