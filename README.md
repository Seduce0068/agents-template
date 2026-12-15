# agents-template

複数ハーネス（DSH / OpenCode / Claude Code / Gemini CLI / Codex 等）で共有するエージェント設定・スキル・規約の汎用テンプレートです。

本リポジトリはサニタイズ済みの配布用テンプレートです。秘密情報は含まれていませんが、作者環境の例示（パス・ツール名・モデル名等）は含まれます。

## 使い方

```bash
git clone https://github.com/Seduce0068/agents-template ~/.agents
```

既存の `~/.agents` がある場合は、スターター（`examples/starter/bootstrap-minimal.sh`）による安全な導入も可能です（既存ファイルは自動退避されます）。

## 構成

| パス | 内容 |
| --- | --- |
| `AGENTS.md` | 全ハーネス共通の指示 |
| `skills/` | Agent Skills 形式のスキル群 |
| `references/` | 設計・運用リファレンス |
| `examples/starter/` | 個人依存ゼロのスターター群 |
| `docs/SHARING-QUICKSTART.md` | 3段階導入ガイド（Track A/B/C） |
| `bin/` | 同期・検証スクリプト群 |
| `mcp.example.json` | MCP サーバ定義の例 |

詳細は `docs/SHARING-QUICKSTART.md` を参照してください。

## ライセンス

[AGPL-3.0-or-later](./LICENSE)
