# Multi-Harness Architecture (Deterministic Tier 0 SSOT)

`bin/gen-arch.rs` が本リポジトリ（`AGENTS.md`・`skills/`・`harness/`・`bin/`・`mcp.example.json`）から決定論的に生成する Tier 0（Public）構成図群です。

## 生成物

- `architecture.json`: 正規化・ソート済みの中間グラフ
- `01-architecture.d2`: 5 層マルチハーネス全体構成図（D2）
- `02-flows.d2`: 実行・クロスハーネス PR・Fail-Closed フロー図（D2）
- `03-dependencies.d2`: リポジトリ・オーバーレイ・MCP 依存グラフ（D2）
- `index.html`: 依存ゼロでオフライン動作する単一ファイル HTML ビューア

## 再生成と鮮度チェック

```bash
# 再生成
rust-script bin/gen-arch.rs --agents-home .

# 鮮度チェック（CI でも自動実行）
rust-script bin/gen-arch.rs --agents-home . --check

# D2 から SVG レンダリング（d2 導入環境）
d2 --layout=elk --theme=200 docs/architecture/01-architecture.d2 docs/architecture/01-architecture.svg
```

## 機密境界

本ディレクトリは Tier 0（Public）の抽象構成と公開テンプレート情報のみを出力します。実機ツール一覧や Private 状態を含む完全版は Tier 1（`agent-hub`）側で生成する設計です。
