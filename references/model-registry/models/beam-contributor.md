---
type: Reference
title: "beam-contributor"
description: "beam-free の後継としてプロバイダが案内した opencodeGO のモデル。登録のみで疎通未実施"
tags:
  - model
  - opencode-go
generated:
  by: dsh-agent
  at: "2026-12-06T19:52:00+09:00"
verified:
  at: "2026-12-16T12:10:59+09:00"
status: candidate
---

## 登録情報

| 項目 | 値 |
| --- | --- |
| モデル ID | `opencode-go/beam-contributor` |
| 表示名 | Beam Contributor（推定） |
| プロバイダ | opencode-go |
| 状態 | candidate |
| 初回確認 | 2026-12-06 |
| 由来 | `beam-free` の 410 応答が後継として明示 |

ユーザー情報（2026-12-06）では、opencode-go の無料モデルは `subq-savant-1.4-free`、
`iceman-contributor-free`、`beam-contributor` の 3 つである。

ただし実行中セッションの pi-ai カタログは起動時スナップショットであり、次のエラーで
選択できない。カタログは DSH の再起動で更新される。

```text
pi-ai provider "opencode-go" has no configured model "beam-contributor"
```

## 特性

| 観点 | 値 | 出典 | 信頼度 |
| --- | --- | --- | --- |
| 応答速度 | 未確認 | - | 未確認 |
| 能力・特徴 | 未確認 | - | 未確認 |
| コンテキスト長 | 未確認 | - | 未確認 |
| 学習利用 / ZDR | 未確認 | - | 未確認 |
| 安定性 | 未確認（疎通未実施） | - | 未確認 |

`allowedModels` には 2026-12-06 に追加した。ただし疎通は未実施であり、
既定モデルには指定していない。利用する前に 1 回 probe して結果を本ファイルへ追記する。

## コスト / クオータ

未確認。`beam-free` は 0 USD だったが、後継が同一条件とは限らない。

## 調査 TODO

- [x] 1 回呼び出して疎通を実測する（2026-12-16、probe成功。コスト・速度は未計測）。
- [ ] 学習利用・ZDR の条件を models API で確認する。

## 更新履歴

- 2026-12-06 19:52: 410 `ModelDeprecated` の後継案内を根拠に candidate として作成。
  `allowedModels` へ追加（疎通未実施）。
- 2026-12-16 12:10: DSH subagent（`opencode-go/beam-contributor`）probe成功
  （読み取り専用タスクで正しいJSONを返却）。`list_subagent_models` でも選択可能として表示。
  コスト（cost_usd）は未計測のため status は candidate のまま。本キャンペーンでは
  ユーザー情報（2026-12-06）で無料3種の1つとされた根拠と probe 成功により運用上は使用する。
