use crate::cli::OutputFormat;

pub struct OutputFormatter {
    format: OutputFormat,
    use_color: bool,
}

impl OutputFormatter {
    pub fn new(format: OutputFormat, use_color: bool) -> Self {
        Self { format, use_color }
    }

    /// Gemini の応答を整形して出力
    pub fn format(&self, response: &str) -> String {
        match self.format {
            OutputFormat::Markdown => self.format_markdown(response),
            OutputFormat::Plain => self.format_plain(response),
        }
    }

    fn format_markdown(&self, response: &str) -> String {
        let mut formatted = String::new();

        for line in response.lines() {
            if self.use_color {
                // セクションヘッダーをハイライト
                if line.starts_with("##") {
                    formatted.push_str(&format!("\x1b[1;36m{}\x1b[0m\n", line));
                } else if line.starts_with("###") {
                    formatted.push_str(&format!("\x1b[1;33m{}\x1b[0m\n", line));
                } else if line.starts_with("⚠️") || line.contains("警告") {
                    formatted.push_str(&format!("\x1b[1;31m{}\x1b[0m\n", line));
                } else if line.starts_with("-") && !line.contains("---") {
                    formatted.push_str(&format!("  {}\n", line));
                } else {
                    formatted.push_str(&format!("{}\n", line));
                }
            } else {
                formatted.push_str(&format!("{}\n", line));
            }
        }

        formatted
    }

    fn format_plain(&self, response: &str) -> String {
        if self.use_color {
            response
                .lines()
                .map(|line| {
                    if line.starts_with("⚠️") {
                        format!("\x1b[1;31m{}\x1b[0m", line)
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            response.to_string()
        }
    }

    /// 危険な変更に警告を付与（簡易版）
    pub fn add_warning_if_risky(text: &str) -> String {
        let risky_keywords = [
            "削除",
            "データベース",
            "権限",
            "認証",
            "セキュリティ",
            "エラー処理",
        ];

        if risky_keywords.iter().any(|kw| text.contains(kw)) {
            format!("⚠️ 注意が必要な変更が検出されました\n\n{}", text)
        } else {
            text.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_markdown() {
        let formatter = OutputFormatter::new(OutputFormat::Markdown, false);
        let response = "## 変更概要\n- ファイル1を編集\n- テスト追加";
        let formatted = formatter.format(response);
        assert!(formatted.contains("## 変更概要"));
        assert!(formatted.contains("ファイル1を編集"));
    }

    #[test]
    fn test_add_warning_if_risky() {
        let text = "データベースのスキーマを変更しました";
        let with_warning = OutputFormatter::add_warning_if_risky(text);
        assert!(with_warning.contains("⚠️"));
    }

    #[test]
    fn test_no_warning_for_safe_change() {
        let text = "ドキュメントを更新しました";
        let result = OutputFormatter::add_warning_if_risky(text);
        assert!(!result.contains("⚠️"));
    }
}
