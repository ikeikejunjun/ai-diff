use regex::Regex;

#[derive(Debug, Clone)]
pub struct DiffHunk {
    pub header: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DiffFile {
    pub path: String,
    pub hunks: Vec<DiffHunk>,
    pub added: usize,
    pub removed: usize,
}

#[derive(Debug)]
pub struct DiffContent {
    pub files: Vec<DiffFile>,
    pub raw: String,
}

impl DiffContent {
    /// stdin から diff を読み込みパースする
    pub fn from_stdin() -> anyhow::Result<Self> {
        use std::io::Read;
        
        let mut buffer = String::new();
        std::io::stdin().read_to_string(&mut buffer)?;
        
        if buffer.is_empty() {
            anyhow::bail!("stdin が空です。git diff の出力をパイプしてください");
        }
        
        Ok(Self::parse(&buffer))
    }

    /// diff テキストをパースする
    pub fn parse(content: &str) -> Self {
        let files = Self::parse_files(content);
        
        DiffContent {
            files,
            raw: content.to_string(),
        }
    }

    fn parse_files(content: &str) -> Vec<DiffFile> {
        let mut files = Vec::new();
        let mut current_file: Option<DiffFile> = None;
        let mut current_hunk: Option<DiffHunk> = None;

        let file_header_re = Regex::new(r"^diff --git a/(.*) b/(.*)$").unwrap();
        let hunk_header_re = Regex::new(r"^@@ -\d+(?:,\d+)? \+\d+(?:,\d+)? @@").unwrap();

        for line in content.lines() {
            if let Some(caps) = file_header_re.captures(line) {
                // 前のファイルを保存
                if let Some(mut file) = current_file.take() {
                    if let Some(hunk) = current_hunk.take() {
                        file.hunks.push(hunk);
                    }
                    files.push(file);
                }

                let path = caps.get(2).map(|m| m.as_str()).unwrap_or("");
                current_file = Some(DiffFile {
                    path: path.to_string(),
                    hunks: Vec::new(),
                    added: 0,
                    removed: 0,
                });
            } else if hunk_header_re.is_match(line) {
                // 前の hunk を保存
                if let Some(file) = current_file.as_mut() {
                    if let Some(hunk) = current_hunk.take() {
                        file.hunks.push(hunk);
                    }
                }
                current_hunk = Some(DiffHunk {
                    header: line.to_string(),
                    lines: Vec::new(),
                });
            } else if let Some(hunk) = current_hunk.as_mut() {
                if line.starts_with('+') && !line.starts_with("+++") {
                    if let Some(file) = current_file.as_mut() {
                        file.added += 1;
                    }
                    hunk.lines.push(line.to_string());
                } else if line.starts_with('-') && !line.starts_with("---") {
                    if let Some(file) = current_file.as_mut() {
                        file.removed += 1;
                    }
                    hunk.lines.push(line.to_string());
                } else if line.starts_with(' ') {
                    hunk.lines.push(line.to_string());
                } else if !line.starts_with("diff") && !line.starts_with("index")
                    && !line.starts_with("---") && !line.starts_with("+++")
                {
                    hunk.lines.push(line.to_string());
                }
            }
        }

        // 最後のファイルを保存
        if let Some(mut file) = current_file.take() {
            if let Some(hunk) = current_hunk.take() {
                file.hunks.push(hunk);
            }
            files.push(file);
        }

        files
    }

    /// ファイルを maxlines ごとにチャンク化する
    pub fn chunk(&self, max_lines: usize) -> Vec<String> {
        let mut chunks = Vec::new();
        let mut current_chunk = String::new();
        let mut line_count = 0;

        for line in self.raw.lines() {
            if line_count >= max_lines && !current_chunk.is_empty() {
                chunks.push(current_chunk.clone());
                current_chunk.clear();
                line_count = 0;
            }
            current_chunk.push_str(line);
            current_chunk.push('\n');
            line_count += 1;
        }

        if !current_chunk.is_empty() {
            chunks.push(current_chunk);
        }

        chunks
    }

    /// 統計情報を取得
    pub fn stats(&self) -> (usize, usize, usize) {
        let file_count = self.files.len();
        let total_added: usize = self.files.iter().map(|f| f.added).sum();
        let total_removed: usize = self.files.iter().map(|f| f.removed).sum();
        (file_count, total_added, total_removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_diff() {
        let diff = r#"diff --git a/src/main.rs b/src/main.rs
index 1234567..abcdefg 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
 fn main() {
-    println!("old");
+    println!("new");
+    println!("added");
 }
"#;
        let content = DiffContent::parse(diff);
        assert_eq!(content.files.len(), 1);
        assert_eq!(content.files[0].path, "src/main.rs");
        assert_eq!(content.files[0].added, 2);
        assert_eq!(content.files[0].removed, 1);
    }
}
