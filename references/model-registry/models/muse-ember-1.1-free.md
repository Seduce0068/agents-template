---
type: Reference
title: "muse-ember-1.1-free"
description: "opencodeGO 上流カタログに追加された Meta Muse Ember 1.1 Free。DSH 登録・probe 済み"
tags:
  - model
  - opencode-go
  - openai-responses
  - free
generated:
  by: dsh-agent
  at: "2026-12-10T00:35:00+09:00"
verified:
  at: "2026-12-10T01:23:32+09:00"
status: active
---

## 登録情報

| 項目 | 値 |
| --- | --- |
| モデル ID | `opencode-go-responses/muse-ember-1.1-free` |
| Canonical ID | `meta/muse-ember-1.1` |
| 表示名 | Muse Ember 1.1 Free |
| プロバイダ | `opencode-go-responses`（`api: openai-responses`） |
| 状態 | active（DSH `allowedModels` と `agent-default-model` に設定済み。明示指定・既定の双方で probe 成功） |
| 初回確認 | 2026-12-10 |
| 最終検証 | 2026-12-10T01:23:32+09:00 |

## 特性

| 観点 | 値 | 出典 | 信頼度 |
| --- | --- | --- | --- |
| 公開日 | 2026-12-09 | models API | 公式 |
| 説明 | Meta のエージェント作業向け軽量 reasoning モデル。期間限定で無料 | models API | 公式 |
| 推論 | 対応（`effort: minimal / low / medium / high / xhigh / max`） | models API | 公式 |
| コンテキスト長 | 1,048,576 tokens | models API | 公式 |
| 出力上限 | 270,000 tokens | models API | 公式 |
| マルチモーダル入力 | text / image / video / PDF | models API | 公式 |
| ツール / 制御 | `tools: true`、`structured_output: true`、`temperature: true`、`top_p: true`、`system_updates: false` | models API | 公式 |
| 推奨 API | `responses` | models API | 公式 |
| 学習利用 / ZDR | `training: false` / `zdr: false` / `limited_regions: true` | models API | 公式 |
| 応答速度 | 未計測 | - | 未確認 |
| Go サブスク枠 | Console の Go タブに `Muse Ember 1.1 Free` が `New` / `Limited time` 付きで表示。usage / cost は `∞` 表示 | Console 画面（ユーザー提示画像） | 確認済み |
| DSH 疎通 | `list_subagent_models` に表示。明示指定 probe で `MUSE_EMBER_PROBE_OK`、モデル未指定（既定モデル）probe で `DEFAULT_MODEL_PROBE_OK` を確認 | DSH 実測（2026-12-10） | 実測 |

## コスト / クオータ（スナップショット）

| 項目 | 値 | 取得時刻 | 出典 |
| --- | --- | --- | --- |
| 公式価格（input / output） | 0 / 0 USD per 1M tokens（期間限定） | 2026-12-10T00:35:00+09:00 | models API |
| キャッシュ読み取り | 0 USD per 1M tokens | 2026-12-10T00:35:00+09:00 | models API |
| Go 月間上限 | `null`（モデル別固定枠の記載なし） | 2026-12-10T00:35:00+09:00 | models API |
| cost_usd（実測） | 未計測 | - | `get_usage` 未確認 |
| 429 / レート制限 | 未検証 | - | 未確認 |

## 利用可否

- **上流 OpenCode Go**: `muse-ember-1.1-free` が models API に存在する。
- **Console Go 画面**: Go タブに `Muse Ember 1.1 Free` が表示され、
  `New` / `Limited time` バッジ、usage / cost `∞` を確認。
- **DSH このセッション**: `list_subagent_models` の `opencode-go-responses` に
  `muse-ember-1.1-free` が表示される。
- **DSH 設定**: `~/.dsh/cordis.patch.yml` の `opencode-go-responses.models` に登録し、
  `~/.dsh/profiles/web/cordis.patch.yml` の `allowedModels` に追加済み。
- **既定モデル**: 同 profile の `agent-default-model` が
  `opencode-go-responses/muse-ember-1.1-free` になっている。
- **初期登録エラー**: 初期値は `input: ["text", "image/jpeg", ...]` で、
  DSH schema の `"text" | "image"` に反して 01:10:53 に `ValidationError` が出た。
  `input: ["text", "image"]` に修正後、01:17 の再起動でエラーは解消した。
- **モデルレジストリ**: 2026-12-10 に candidate として登録し、probe 成功後に active へ昇格。

## 調査 TODO

- [ ] 実リクエストの `cost_usd`、429 有無、期間限定終了日を記録する。
- [ ] 長時間・大量の subagent 実行で 429 や品質低下がないか確認する。

## 更新履歴

- 2026-12-10 00:35: 上流 models API のメタデータと、DSH 側の未登録事実を記録し candidate として作成。
- 2026-12-10 00:56: ユーザー提示の Console Go 画面で `New` / `Limited time` / usage・cost `∞` を確認し、
  Go サブスク枠で提供されている事実を追記。DSH 側未登録のため status は candidate を維持。
- 2026-12-10 01:10:53: 登録直後の `input` 値が DSH schema に反し `ValidationError`。
- 2026-12-10 01:16–01:17: `input` を `["text", "image"]` へ修正し、DSH web service を再起動。
  以後、同一の validation error は発生していない。
- 2026-12-10 01:23: 明示指定 probe と既定モデル probe の成功を確認し、active へ昇格。
