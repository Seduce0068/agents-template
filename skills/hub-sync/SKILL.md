---
name: hub-sync
description: PC Hub（pc-bridge-gw / agent-hub / memory MCP）の起動時状態取得と完了時記録を全ハーネス共通手順で行う。Use when セッション開始時に現在の作業状態・未完了タスク・共有メモリを確認したいとき、または作業完了時に Tier 1 実行履歴・共有メモリを更新したいとき。
---
# hub-sync（PC Hub 共通同期フロー）

DSH / OpenCode / T3 Code / Gemini Task / Muse / Antigravity 間で、Tier 1 の状態・実行履歴・共有メモリを同じ手順で読み書きするための標準スキル。

## 機密境界（厳守）

- **Tier 0（Public）**: `<owner>/agents-template`（共通指示・スキル・MCP テンプレート）
- **Tier 1（Private Hub）**: `<owner>/agent-hub`（`state/current.json`・`state/context.md`・
  `ledger/YYYY-MM.jsonl`・`memory/`）、`pc-bridge-mcp` / `pc-bridge-gw`、`memory` MCP
- **Tier 2（Restricted）**: 個人情報・生活ログ・秘密値・トークン・`~/.agents/profile/`。Hub・Git・`memory` MCP へは一切書き込まない。

## 1. 起動時フロー（読み取り専用・全ハーネス共通）

タスク着手前に現在の最新状態と関連決定事項を取得する。

- **ローカル MCP（DSH / OpenCode / Antigravity）**:
  - `pc-bridge` MCP の `hub.get_state` で最新スナップショットと直近 ledger を確認する。
  - 過去の設計判断・運用規約を引く場合は `hub.memory_search`（または `memory` MCP）を参照する。
- **CLI（Gemini Task VM / ローカル端末）**:
  ```bash
  pc-cli hub-state 5
  pc-cli hub-search "<キーワード>" 5
  ```
- **Muse（クラウド）**:
  - `Pc Gw` コネクタ経由で `hub.get_state` / `hub.memory_search` を呼び出す。

## 2. 完了時フロー（書き込み・ゲート付き）

作業完了後、他ハーネスへ引き継ぐべき Tier 1 事実のみを記録する。

- **ローカル実行ログ / 共有メモリ（ローカル限定）**:
  - `PC_BRIDGE_ALLOW_ACTIONS=true` が有効なローカル環境でのみ `hub.log_event` / `hub.memory_upsert` を実行する。
  - リモート（`pc-bridge-gw` 経由）では書き込み系は仕様上 `HTTP 403` で拒否されるため、リトライせず設計ノートや PR 本文へ記録する。
- **`memory` MCP の鮮度維持**:
  - `memory` MCP のエンティティ・リレーションを更新したら、同じ作業内で `memory-mcp-meta` の
    `last_updated`（RFC 3339 形式、例 `2026-12-13T00:15:00+09:00`）も必ず同時更新する。
  - 日次タイマー `hub-collect` が `memory-mcp-meta` を読み取り `state/current.json` に鮮度を記録する。

## 3. 異常時の確認

- `HTTP 401`: 認証トークン（`PC_CLI_TOKEN` または `~/.config/cloudflare/pc-bridge-cli.env`）を確認する（値は表示しない）。
- `HTTP 403`: 書き込みツールのゲート拒否、または `pc-bridge-gw` の `ALLOWED_TOOLS` 未登録。
- `state/current.json` の更新が古い場合: ローカル PC 側で `hub-collect` タイマーの稼働状況を確認する。
