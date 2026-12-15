---
type: Reference
title: "beam-free"
description: "opencodeGO の無料モデル。公式メタデータとコスト・クオータのスナップショット付き"
tags:
  - model
  - opencode-go
generated:
  by: dsh-agent
  at: "2026-11-28T15:38:27+09:00"
verified:
  at: "2026-12-06T19:52:00+09:00"
status: deprecated
---

## 登録情報

| 項目 | 値 |
| --- | --- |
| モデル ID | `opencode-go/beam-free` |
| 表示名 | Beam Free |
| プロバイダ | opencode-go |
| 状態 | deprecated（2026-12-06 廃止） |
| 後継 | [beam-contributor](beam-contributor.md) |
| 初回確認 | 2026-11-28 |

## 廃止の記録

2026-12-06 19:43、サブエージェントの既定モデルとして起動した子 6 件が
すべて応答なしで即終了した。子セッションの `assistant/attempt` には次の応答が残っている。

```text
410: {"type":"ModelDeprecated","message":"Model beam-free has been deprecated.
Use beam-contributor instead."}
```

同日、`opencode-go/beam-contributor` は `allowedModels` 未登録のため選択できず
（設定エラーで拒否）、`opencode-go/iceman-contributor-free` と
`opencode-go/deepseek-v4.1-flash` は疎通に成功した。既定モデルは
`iceman-contributor-free` へ付け替えた。

## 特性

| 観点 | 値 | 出典 | 信頼度 |
| --- | --- | --- | --- |
| 応答速度 | 未確認（ベンチ未実施） | - | 未確認 |
| 能力・特徴 | Sparse MoE、23B active params、コード／エージェント向け | models API | 公式 |
| 推論 | 対応（effort: low / medium / high / xhigh / max） | models API | 公式 |
| コンテキスト長 | 1,048,576 tokens | models API | 公式 |
| 出力上限 | 131,072 tokens | models API | 公式 |
| 構造化出力 | 対応 | models API | 公式 |
| 学習利用 / ZDR | training: false / zdr: false / limited_regions: true | models API | 公式 |
| 安定性 | 未確認（失敗の有無は未計測） | - | 未確認 |

## コスト / クオータ（スナップショット）

| 項目 | 値 | 取得時刻 | 出典 |
| --- | --- | --- | --- |
| 公式価格（input / output） | 0 / 0 USD per 1M tokens | 2026-11-28T15:49+09:00 | models API |
| cost_usd（24h） | 0 | 2026-11-28T15:29+09:00 | `get_usage` 実測 |
| requests（24h） | 25 | 2026-11-28T15:29+09:00 | `get_usage` 実測 |
| Go 月間上限 | なし（monthly_usage: null） | 2026-11-28T15:49+09:00 | models API |
| 残クオータ | モデル別なし。workspace 全体は README の Go usage を参照 | 2026-11-28T15:49+09:00 | usage API |

## 調査 TODO

- [ ] 応答速度と実品質をベンチまたは実測で埋める。
- [ ] 429 が出た時点の無料リクエスト上限を記録する。

## 更新履歴

- 2026-11-28 15:38: 初期レコード作成。
- 2026-11-28 15:50: 認証済み models API / usage API の値を追記。
