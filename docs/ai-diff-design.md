# ai-diff CLI 設計書

## 概要

`ai-diff` は `git diff` の出力を stdin から受け取り、
Gemini API を使用して **変更内容を人間向けに要約・解説する CLI ツール**。

```bash
git diff | ai-diff
```

---

## 目的

* git diff の内容を即座に理解できるようにする
* PRレビューや自己レビューの補助
* CLIツールとして軽量・高速に動作すること

---

## 技術スタック

* Rust
* clap v4（CLIパーサ）
* reqwest（HTTPクライアント）
* serde / serde_json
* Gemini API（REST）

---

## 全体構成

```text
src/
 ├─ main.rs        # エントリポイント
 ├─ cli.rs         # CLI引数定義（clap）
 ├─ diff.rs        # diff読み取り・パース
 ├─ prompt.rs     # プロンプト生成
 ├─ gemini.rs     # Gemini API クライアント
 ├─ output.rs     # 出力整形
 └─ config.rs     # 設定ファイル読み込み
```

---

## main.rs の責務

* CLI引数をパースする
* stdin から diff を読み取る
* 各モジュールを順番に呼び出す
* stdout に結果を出力する

### 処理フロー

```text
Cli::parse()
  ↓
read stdin
  ↓
parse diff
  ↓
build prompt
  ↓
(if not dry-run)
  call Gemini API
  ↓
format output
  ↓
print to stdout
```

---

## CLI設計（cli.rs）

### コマンド形式

```bash
ai-diff [OPTIONS]
```

### オプション一覧

| オプション        | 短縮 | 内容              | デフォルト          |
| ------------ | -- | --------------- | -------------- |
| --lang       | -l | 出力言語            | ja             |
| --model      | -m | Geminiモデル名      | gemini-1.5-pro |
| --format     | -f | 出力形式            | markdown       |
| --risk-level | -r | 注意深さ            | medium         |
| --max-chunk  |    | 1リクエスト最大行数      | 300            |
| --no-color   |    | 色なし出力           | false          |
| --dry-run    |    | APIを呼ばずプロンプトを表示 | false          |

### Cli構造体（設計）

```rust
pub struct Cli {
    pub lang: String,
    pub model: String,
    pub format: OutputFormat,
    pub risk_level: RiskLevel,
    pub max_chunk: usize,
    pub no_color: bool,
    pub dry_run: bool,
}
```

---

## diff処理（diff.rs）

### 責務

* stdin から受け取った diff を解析
* file単位・hunk単位に分割
* 以下の情報を抽出

  * ファイル名
  * 追加行数 / 削除行数
  * 変更内容（生diff）

### 想定構造

```rust
struct DiffFile {
    path: String,
    hunks: Vec<DiffHunk>,
    added: usize,
    removed: usize,
}
```

---

## プロンプト生成（prompt.rs）

### 責務

* diff情報を Gemini 向けプロンプトに変換
* CLIオプションを反映する

### プロンプト要素

* システム指示
* 出力形式指定
* 注意レベル（risk-level）
* diff本文

### プロンプト例（概念）

```text
以下の git diff を解析してください。

- 変更点の要約
- 影響範囲
- 注意すべき点

出力形式: Markdown
注意レベル: High
言語: 日本語
```

---

## Gemini API クライアント（gemini.rs）

### 責務

* Gemini API へのHTTPリクエスト
* レスポンスのパース
* エラーハンドリング

### 入力

* モデル名
* プロンプト文字列

### 出力

```rust
struct GeminiResponse {
    text: String
}
```

---

## 出力整形（output.rs）

### 責務

* Geminiレスポンスを整形
* Markdown / PlainText 切り替え
* 危険な変更に警告マークを付与

### 出力例

```text
## src/main.rs

- 初期化処理の順序が変更された
- エラーハンドリングが追加された

⚠️ 既存の挙動が変わる可能性あり
```

---

## 設定ファイル（config.rs）

### パス

```text
~/.config/ai-diff/config.toml
```

### 内容例

```toml
api_key = "YOUR_GEMINI_API_KEY"
timeout_seconds = 30
```

---

## 非機能要件

* stdin が空の場合はエラー
* diff が巨大な場合は chunk 分割
* API失敗時は graceful に終了
* panic しない

---

## MVPの完成条件

* `git diff | ai-diff` が動く
* Gemini API から説明文が返る
* `--dry-run` でプロンプト確認できる

---