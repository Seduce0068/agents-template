---
type: Reference
title: "エージェント記憶は raw log + 検索を主にする"
description: "圧縮したメモリより、不変のイベントログを SQL/FTS で検索する方が精度・コストで優れるという調査を、この環境の L0/L1/L2 設計へ落とす"
tags:
  - memory
  - agents
  - sqlite
  - harness
generated:
  by: opencode
  at: "2026-12-04T22:40:00+09:00"
status: draft
---

## 出典

- Arjun Kumar「The bitter lesson for agent memory」
  （<https://hatchery.build/blog/the-bitter-lesson-for-agent-memory>、2026-12-02）
- たいしょー (@N_Taisho) の紹介投稿
  （<https://x.com/N_Taisho/status/2128615761447207143>）

## 主張

- 記憶を事前に圧縮・整理するより、**過去のイベントログをそのまま保存し、
  必要時にエージェント自身に SQL / 全文検索させる**方が、精度とコストで優れる。
- 圧縮は将来のクエリを当てにいく行為で、タスクに必要な情報を落とす。
  検索時まで圧縮を遅らせると、強いモデルほど必要情報を見つけられる。
- 高性能モデルでは、睡眠時 consolidation（Dreaming）の効果はほぼ消える。

## 結果

| ベンチマーク | raw log | 比較 |
| --- | --- | --- |
| DolphinBench | 85.7%（$4.73） | Mem0 70.7%（$96.21）、Graphon 84.0%（$11.84） |
| LongMemEval V1 | 94.6%（S）、92.2%（M） | 専用メモリを上回る |
| BEAM 100K〜10M | 全サイズで首位 | 文脈が長いほど差が開く |
| CL-Bench | Opus 5.5 0.422 → 0.768 | wiki 追加は -0.011（効果なし） |

モデルが強いほど、生ログからの検索精度が上がる。
Dreaming は Haiku / Sonnet / GPT-6 Luna には効くが、Opus 5.5 / GPT-6.1 Terra では効かない。

## 3層設計

| 層 | 役割 | この環境 |
| --- | --- | --- |
| L0 Hot cache | 頻繁に使う値を0ホップで | memory MCP、`AGENTS.md`、`todo.md` |
| L1 Index | ログへの高匂いポインタ | `session-index.db` の FTS5 |
| L2 Event log | 不変の正本 | `opencode.db` の `session_*` |

原則:

- **L2 を正とする**。L0/L1 は派生物であり、消しても再構築できる。
- L0 には安定した判断・環境・手順だけを置く。進捗・出来事・TODO は置かない。
- 新しいイベントが L0 と矛盾したら、L0 を無効化して L2 の該当イベントへリンクする。
- consolidation は弱いモデル向けの足場。強いモデルでは raw log 検索を優先する。

## この環境の実装

### L2: 生ログ

`~/.local/share/opencode/opencode.db`（読み取り専用で使う）

- `session_message`: `user` / `system` / `synthetic` などの発話
- `session_part`: `text`（アシスタント出力）、`tool`、`reasoning`
- `session_v2`: セッションのタイトル・ディレクトリ・モデル

### L1: 検索インデックス

`~/.config/opencode/scripts/session-search.py` が
`~/.local/share/opencode/session-index.db` に FTS5（trigram）を構築する。

```bash
# 再構築
~/.config/opencode/scripts/session-search.py --rebuild --stats

# 検索
~/.config/opencode/scripts/session-search.py "bitter lesson" -n 5
~/.config/opencode/scripts/session-search.py "SQiP" --json

# 3文字未満は LIKE にフォールバック
~/.config/opencode/scripts/session-search.py "法"
```

- ソース DB は変更しない。インデックスは別ファイル。
- trigram のため 3 文字以上のクエリが速い。日本語も部分一致できる。
- ツール出力は既定で索引しない（ノイズと容量のため）。必要なら拡張する。

### L0: キャッシュ

- `memory` MCP: 安定した「判断」「環境」「手順」「却下理由」
- `AGENTS.md`: 恒久的な規範
- `todo.md`: 現在の作業状態（記憶ではなく作業台）

## 運用ルール

- 過去の出来事を思い出すときは、memory MCP ではなく `session-search.py` を使う。
- memory MCP に会話ログや進捗を複製しない。
- 同じ結論を何度も検索しているなら、L0 へキャッシュし、根拠のセッション ID を添える。
- キャッシュが古くなったら、L2 の新しいイベントを確認して無効化する。
- 索引の再構築は安全。元 DB を書き換えない。

## 注意

- ログには秘密情報が含まれ得る。検索結果を外部へ送らない。
- インデックスは暗号化しない。必要ならディスク暗号化に依存する。
- セッション DB のスキーマは変わり得る。壊れたら `--rebuild` の前にスキーマを確認する。
- この設計は「検索が強いモデル」を前提にする。弱いモデルでは要約・索引の追加を検討する。

## 複数ハーネス横断ハブ（PC Hub / Tier 1、2026-12-12）

DSH / OpenCode / T3 Code / Gemini Task / Muse / Antigravity 間で共有する状態・履歴・メモリは
3 段階の機密区分で管理する。

- **Tier 0（Public）**: `<owner>/agents-template`（共通指示・スキル・MCP テンプレート）
- **Tier 1（Private Hub）**: `<owner>/agent-hub`（`state/current.json`・`state/context.md`・
  `ledger/YYYY-MM.jsonl`・`memory/`）＋ `pc-bridge-mcp` / `pc-bridge-gw` ＋ `memory` MCP
- **Tier 2（Restricted）**: 個人情報・生活ログ・秘密値・`~/.agents/profile/`。
  Git・Hub・`memory` MCP には一切書き込まない。

### Hub ツールと `memory-mcp-meta` 更新規約

- **読み取り（全ハーネス共通）**: `hub.get_state`（現在状態・コンテキスト・直近 ledger）と
  `hub.memory_search`（Tier 1 共有メモリ検索）。ローカル MCP、`pc-cli`、Muse `Pc Gw` から参照可。
- **書き込み（ゲート必須）**: `hub.log_event` / `hub.memory_upsert` はローカル側で
  `PC_BRIDGE_ALLOW_ACTIONS=true` のときのみ公開。外部ゲートウェイ経由は既定 403 で拒否する。
- **`memory` MCP の鮮度維持**: `memory` MCP のエンティティ・リレーションを更新したら、
  同じ作業内で `memory-mcp-meta` の `last_updated`（RFC 3339、例 `2026-12-12T12:24:45+09:00`）も更新する。
  `hub-collect` が日次で `memory` MCP の件数と `last_updated` を `state/current.json` へ記録する。
