---
post_title: "ai-diff CLI"
author1: "Your Name"
post_slug: "ai-diff-cli"
microsoft_alias: "alias"
featured_image: "https://example.com/ai-diff.png"
categories:
  - "ai"
tags:
  - "cli"
  - "git"
  - "gemini"
  - "claude"
  - "rust"
ai_note: "This document was assisted by AI."
summary: "Git diff を AI API（Gemini / Claude）で要約・解説する CLI ツールの使い方と設定手順。"
post_date: "2026-01-25"
---

## 概要
- Git の diff を AI API（Gemini / Claude）で要約し、変更意図や影響範囲を解説する CLI ツール。
- デフォルトは Gemini を使用。`--provider claude` で Claude に切り替え可能。
- コマンド例: `git diff | ai-diff`
- Rust 製。clap v4、reqwest、serde を使用。

## 特徴
- 言語切り替え (`--lang`)、出力形式 (`--format`)、注意深さ (`--risk-level`) を指定可能。
- 大きな diff は `--max-chunk` 行単位でチャンク分割して順次送信。
- `--dry-run` で API を呼ばずプロンプトを確認。
- 色付き/なし出力を選択可能。

## 必要環境
- Rust 1.75+（Edition 2021）
- Gemini API キー（デフォルト）または Claude API キー

## インストール
- 1. ソースからビルド
```
cargo build --release
```
- 2. ローカルインストール
```
cargo install --path .
```

## 設定

### 方法 1: 環境変数を使用（推奨）

**Gemini（デフォルト）:**
```bash
export GEMINI_API_KEY="YOUR_GEMINI_API_KEY"  # macOS/Linux
set GEMINI_API_KEY=YOUR_GEMINI_API_KEY       # Windows (cmd)
$env:GEMINI_API_KEY="YOUR_GEMINI_API_KEY"    # Windows (PowerShell)
```

**Claude（`--provider claude` 使用時）:**
```bash
export ANTHROPIC_API_KEY="YOUR_ANTHROPIC_API_KEY"  # macOS/Linux
set ANTHROPIC_API_KEY=YOUR_ANTHROPIC_API_KEY       # Windows (cmd)
$env:ANTHROPIC_API_KEY="YOUR_ANTHROPIC_API_KEY"    # Windows (PowerShell)
```

### 方法 2: 設定ファイルを使用
設定ファイルを以下のパスに配置します：

**macOS/Linux:**
```
~/.config/ai-diff/config.toml
```

**Windows:**
```
%APPDATA%\ai-diff\config.toml
（例: C:\Users\YourName\AppData\Roaming\ai-diff\config.toml）
```

**設定ファイルの内容:**
```toml
claude_api_key = "YOUR_ANTHROPIC_API_KEY"
gemini_api_key = "YOUR_GEMINI_API_KEY"
timeout_seconds = 30
```

テンプレート: [config.example.toml](config.example.toml)

### API キーの取得
- **Gemini**: [Google AI Studio](https://aistudio.google.com/app/apikey) から API キーを生成してください。
- **Claude**: [Anthropic Console](https://console.anthropic.com/) から API キーを生成してください。

### 実装詳細
[src/config.rs](src/config.rs)

## 使い方
- 基本（Gemini を使用）
```
git diff | ai-diff
```
- Claude を使用
```
git diff | ai-diff --provider claude
```
- モデルを指定
```
git diff | ai-diff --model claude-sonnet-4-20250514
```
- ドライラン（API 呼び出しなしでプロンプト確認）
```
git diff | ai-diff --dry-run
```
- 英語でプレーンテキスト出力
```
git diff | ai-diff --lang en --format plain
```

## オプション一覧
| オプション | 省略 | 説明 | デフォルト |
| --- | --- | --- | --- |
| --provider | -p | AI プロバイダー (claude/gemini) | gemini |
| --lang | -l | 出力言語 | ja |
| --model | -m | モデル名 | プロバイダーによる |
| --format | -f | 出力形式 (markdown/plain) | markdown |
| --risk-level | -r | 注意深さ (low/medium/high) | medium |
| --max-chunk |  | 1リクエストの最大行数 | 300 |
| --no-color |  | 色なし出力 | false |
| --dry-run |  | API を呼ばずプロンプトを表示 | false |

## 内部フロー
1. CLI 引数をパース（[src/cli.rs](src/cli.rs)）
2. stdin から diff を読み込みパース（[src/diff.rs](src/diff.rs)）
3. プロンプト生成（[src/prompt.rs](src/prompt.rs)）
4. AI API 呼び出し（[src/gemini.rs](src/gemini.rs) / [src/claude.rs](src/claude.rs)）
5. 出力整形（[src/output.rs](src/output.rs)）

## 開発・テスト
- テスト実行
```
cargo test
```
- ビルド（デバッグ）
```
cargo build
```

## トラブルシュート
- `stdin が空です` と表示される: `git diff | ai-diff` のようにパイプで diff を渡してください。
- `GEMINI_API_KEY が設定されていません`: 環境変数または設定ファイルの `gemini_api_key` を確認してください。
- `ANTHROPIC_API_KEY が設定されていません`: `--provider claude` 使用時に環境変数または設定ファイルの `claude_api_key` を確認してください。
  - **Windows ユーザー向け**: 設定ファイルのパスを確認してください。`~/.config` では機能しません。正しいパスは `%APPDATA%\ai-diff\config.toml` です。
- 設定ファイルが見つからない場合: ディレクトリが存在することを確認してください。存在しない場合は手動で作成してください。
- 大きな diff で遅い場合: `--max-chunk` を小さくしてチャンクを増やすと応答が安定することがあります。
