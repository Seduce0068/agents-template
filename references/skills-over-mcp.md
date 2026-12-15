---
type: Reference
title: "Skills over MCP のこの環境への適用可否"
description: "作業手順を SKILL.md へ分離し、MCP はツールに限定する構成を、共通 AGENTS.md と ~/.agents/skills の現状に照らして評価する"
tags:
  - skills
  - mcp
  - agents-md
  - harness
generated:
  by: opencode
  at: "2026-12-05T00:50:00+09:00"
status: draft
---

## 出典

- スナガク (@suna_gaku) の投稿
  （<https://x.com/suna_gaku/status/2128779859375915127>）
- Tom「Skills over MCP で作業手順をスキル化し、共通の AGENTS.md を約1/3にした」
  （<https://zenn.dev/marvelousu/articles/skills-over-mcp-practice>、2026-12-02）

## 記事の構成

- 作業ごとの手順を `SKILL.md` に書き、必要なときだけ読む。
- `SKILL.md` を MCP の Resource として返し、Codex / Claude Code など複数クライアントで共有する。
- 手順は Skill、ファイル読み書き・状態確認・検証は MCP の Tool に分ける。
- 結果、共通 `AGENTS.md` を約 1/3 に削減した。

## この環境への適用

| 論点 | 記事 | この環境 | 判断 |
| --- | --- | --- | --- |
| 手順の置き場 | `SKILL.md` | `~/.agents/skills/<name>/SKILL.md`（71 件） | 既に分離済み |
| 共通指示 | `AGENTS.md` | `~/.agents/AGENTS.md`（208 行 / 約 16KB） | 既に簡潔。肥大化していない |
| 複数クライアント共有 | MCP Resource | 同じファイルシステムを opencode / DSH / agy が読む | MCP 不要 |
| ツール | MCP Tool | `jarvis-gateway`、`memory`、`lsp` など | 既に分離済み |
| トリガー | 各 Skill の description | `Use when ...` を維持 | 既に運用済み |

**結論: 原則は既に実践している。MCP Resource サーバーは、この環境では追加しない。**

理由:

- opencode、DSH、Antigravity CLI は同じ `~/.agents/skills` を読む。
  ファイルを 1 箇所直せば全ハーネスへ反映される。
- MCP Resource を挟むと、サーバーの起動・stdio 接続・リソース URI の管理が増える。
  共有ファイルシステムで足りる用途に、moving part を増やさない。
- 手順を MCP に置くと、オフライン時やサーバー障害時に読めなくなる。
- この環境の MCP は「ツール」に限定する方が、権限と監査の境界が明確になる。

## ただし、次の原則は取り込む

1. **`AGENTS.md` には常時必要な不変条件だけを置く**。
   手順・判断基準・チェックリストは Skill へ置く。
2. **`AGENTS.md` にはトリガーを残す**。
   「いつ、どの Skill / reference を読むか」を書かないと、必要なときに読まれない。
3. **手順とツールを混ぜない**。
   Skill は「どう進めるか」、MCP は「何を読み書きするか」。
4. **Skill の description を起動条件にする**。
   `Use when ...` が曖昧だと、自動選択されない。

## 監査チェックリスト

- [ ] `AGENTS.md` の各節が「常時必要」か「特定作業の手順」かに分類されている。
- [ ] 特定作業の手順は Skill へ移せるか確認した。
- [ ] 移した場合も、`AGENTS.md` にトリガーが残っている。
- [ ] Skill の description に起動条件がある。
- [ ] Skill と MCP Tool の責務が重複していない。
- [ ] 同じ手順が `AGENTS.md`、Skill、reference に重複していない。

## リスク

- `AGENTS.md` を削りすぎると、Skill の自動選択が外れたときに手順が読まれない。
- Skill を増やしすぎると、description の競合で選択精度が落ちる。
- MCP Resource を追加すると、認証・起動・障害時のフォールバックが増える。
- 手順を MCP サーバー側に置くと、リポジトリの差分レビューから外れる。

## この環境での推奨

- `AGENTS.md` は現状維持。無理に 1/3 にしない。
- 手順の追加は、まず Skill か reference へ置く。
- MCP はツールに限定し、Resource サーバーは必要になった時点で検討する。
- 年 1 回、`AGENTS.md` と Skill の重複を監査する。
