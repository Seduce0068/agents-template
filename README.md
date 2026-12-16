# agents-template

複数ハーネス（DSH / OpenCode / Claude Code / Gemini CLI / Codex 等）で共有するエージェント設定・スキル・規約の汎用テンプレートです。

本リポジトリはサニタイズ済みの配布用テンプレート（Tier 0 SSOT）です。秘密情報は含まれていませんが、作者環境の例示（パス・ツール名・モデル名等）は含まれます。

## アーキテクチャ概要

共通規約（`AGENTS.md`）・スキル（`skills/`）・リファレンス（`references/`）・MCP 定義例（`mcp.example.json`）を単一正本として管理し、`bin/` 配下の同期・検証スクリプト経由で各ハーネスへ展開します。

```mermaid
flowchart LR
  SSOT["Tier 0 SSOT\nAGENTS.md / skills / references / mcp.example.json"]
  SYNC["同期・検証スクリプト (bin/)\nagents-sync.rs / mcp-sync.rs / check-routes.rs / gen-arch.rs"]
  HARNESS["各 AI ハーネス\nDSH / OpenCode / Claude Code / Gemini CLI / Codex"]
  ARCH["決定論的構成図\ndocs/architecture/ (D2 / JSON / HTML)"]

  SSOT --> SYNC
  SYNC --> HARNESS
  SSOT --> ARCH
```

詳細な 5 層構成図・フロー図・依存グラフは [`docs/architecture/README.md`](./docs/architecture/README.md)（`01-architecture.d2` / `02-flows.d2` / `03-dependencies.d2`）を参照してください。

## クイックスタート

```bash
git clone https://github.com/Seduce0068/agents-template ~/.agents
```

既存の `~/.agents` がある場合は、スターター（`examples/starter/bootstrap-minimal.sh`）で安全に導入できます（既存ファイルは自動退避されます）。

- 3 段階導入ガイド（Track A: 最小 / Track B: 標準 / Track C: フル）: [`docs/SHARING-QUICKSTART.md`](./docs/SHARING-QUICKSTART.md)
- AI に構成を読み込ませるオンボーディング用プロンプト: [`docs/ai-onboarding-prompt.md`](./docs/ai-onboarding-prompt.md)

## 主要コマンド

`rust-script` 導入環境では、同期・整合性検証を以下のコマンドで実行できます。

| 用途 | コマンド |
| --- | --- |
| ルーティング・リンク・文字数予算の検証 | `rust-script bin/check-routes.rs` |
| アーキテクチャ図（`docs/architecture/`）の鮮度確認 | `rust-script bin/gen-arch.rs --agents-home . --check` |
| エージェント設定の同期確認（dry-run） | `rust-script bin/agents-sync.rs --check` |
| MCP 設定の同期確認（dry-run） | `rust-script bin/mcp-sync.rs --check` |
| 環境・依存の一括ヘルスチェック | `rust-script bin/check.rs` |

## 構成

| パス | 内容 |
| --- | --- |
| `AGENTS.md` | 全ハーネス共通の指示・ルーティング表 |
| `skills/` | Agent Skills 形式のスキル群 |
| `references/` | 設計・セキュリティ・運用リファレンス |
| `examples/starter/` | 個人依存ゼロの最小スターター群 |
| `docs/SHARING-QUICKSTART.md` | 3 段階導入ガイド（Track A / B / C） |
| `docs/architecture/` | `bin/gen-arch.rs` が生成する構成図群（D2 / JSON / HTML） |
| `bin/` | 同期・検証・構成図生成スクリプト群 |
| `mcp.example.json` | MCP サーバ定義のテンプレート例 |
| `git-hooks/` | 秘密漏洩防止等のローカルフック |

## ライセンス

- 本リポジトリのコード・設定ファイルは [AGPL-3.0-or-later](./LICENSE) で提供しています。
- 同梱する外部スキル・サードパーティ資産のライセンス表記は [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md) を参照してください。
- ディレクトリ構成や運用ルールなどの一般的な設計アイデアを参考に独自に再構成する利用は、AGPL-3.0 の派生物に該当しない範囲で自由に行えます。
