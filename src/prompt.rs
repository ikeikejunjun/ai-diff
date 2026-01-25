use crate::cli::{OutputFormat, RiskLevel};
use crate::diff::DiffContent;

pub struct PromptBuilder {
    pub lang: String,
    pub format: OutputFormat,
    pub risk_level: RiskLevel,
}

impl PromptBuilder {
    pub fn new(lang: String, format: OutputFormat, risk_level: RiskLevel) -> Self {
        Self {
            lang,
            format,
            risk_level,
        }
    }

    /// diff コンテンツからプロンプトを生成
    pub fn build(&self, diff_content: &DiffContent) -> String {
        let risk_desc = self.risk_level_description();
        let format_desc = self.format_description();
        let (file_count, added, removed) = diff_content.stats();

        let mut prompt = String::new();
        prompt.push_str(&format!("以下は git diff の出力です。言語: {}\n\n", self.lang));
        prompt.push_str(&format!(
            "ファイル変更数: {}件、追加行数: {}行、削除行数: {}行\n\n",
            file_count, added, removed
        ));
        
        prompt.push_str("## diff内容\n");
        prompt.push_str("```\n");
        prompt.push_str(&diff_content.raw);
        prompt.push_str("\n```\n\n");

        prompt.push_str("## 要求する分析内容\n");
        prompt.push_str("以下の点について分析してください:\n\n");
        prompt.push_str("1. **変更点の要約**: 各ファイルで何が変わったかの簡潔な説明\n");
        prompt.push_str("2. **影響範囲**: この変更がシステムのどの部分に影響するか\n");
        prompt.push_str(&format!("3. **注意点**: 注意深さレベル「{}」で、注意すべき点\n", risk_desc));
        prompt.push_str("4. **リスク評価**: 変更のリスクレベル（低/中/高）\n\n");

        prompt.push_str(&format!("## 出力形式\n{}\n\n", format_desc));

        prompt.push_str("## 注意深さレベル\n");
        prompt.push_str(&format!("{}\n\n", risk_desc));

        prompt
    }

    fn risk_level_description(&self) -> String {
        match self.risk_level {
            RiskLevel::Low => "低 - 一般的な変更のポイントのみを指摘".to_string(),
            RiskLevel::Medium => "中 - パフォーマンス、セキュリティ、保守性を考慮".to_string(),
            RiskLevel::High => "高 - 潜在的なバグ、エッジケース、技術的負債を詳細に分析".to_string(),
        }
    }

    fn format_description(&self) -> String {
        match self.format {
            OutputFormat::Markdown => {
                "Markdown形式で、見出し、箇条書き、コードブロックを使用".to_string()
            }
            OutputFormat::Plain => "プレーンテキスト形式".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_builder() {
        let builder = PromptBuilder::new(
            "ja".to_string(),
            OutputFormat::Markdown,
            RiskLevel::Medium,
        );
        let diff = crate::diff::DiffContent::parse(
            r#"diff --git a/src/main.rs b/src/main.rs
index 1234567..abcdefg 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1 +1 @@
-fn main() {}
+fn main() { println!("Hello"); }
"#,
        );
        let prompt = builder.build(&diff);
        assert!(prompt.contains("git diff"));
        assert!(prompt.contains("言語: ja"));
        assert!(prompt.contains("変更点の要約"));
    }
}
