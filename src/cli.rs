use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "ai-diff")]
#[command(about = "Git diff の出力を Gemini API で解説するCLIツール", long_about = None)]
pub struct Cli {
    /// 出力言語
    #[arg(short, long, default_value = "ja")]
    pub lang: String,

    /// Gemini モデル名
    #[arg(short, long, default_value = "gemini-2.5-flash")]
    pub model: String,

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