---
type: Reference
title: "step-5"
description: "hungerg-free の後継としてプロバイダが指示する有料モデル。公式カタログ値のみで、実リクエストは未計測"
tags:
  - model
  - opencode-go
  - paid
generated:
  by: opencode-agent
  at: "2026-12-01T16:22:00+09:00"
verified:
  at: "2026-12-01T16:22:00+09:00"
status: candidate
---

## 登録情報

| 項目 | 値 |
| --- | --- |
| モデル ID | `opencode-go/step-5` |
| 表示名 | Step 5 |
| プロバイダ | opencode-go（OpenCode Go） |
| 状態 | candidate（カタログ active、DSH のサブエージェント設定には未登録） |
| 初回確認 | 2026-12-01 |

## 特性

| 観点 | 値 | 出典 | 信頼度 |
| --- | --- | --- | --- |
| 公開日 | 2026-12-01 | models API（released 1795996800000） | 公式 |
| 能力・特徴 | 後継指定。hungerg-free の 410 応答が「Use step-5 instead」と明示 | プロバイダ応答 | 公式 |
| 推論 | バリアント公開なし（`variants: []`） | models API | 公式 |
| コンテキスト長 | 未確認（カタログに値なし） | - | 未確認 |
| 出力上限 | 未確認 | - | 未確認 |
| 学習利用 / ZDR | 未確認 | - | 未確認 |
| 安定性 | 未確認（失敗の有無は未計測） | - | 未確認 |

## コスト / クオータ（スナップショット）

| 項目 | 値 | 取得時刻 | 出典 |
| --- | --- | --- | --- |
| 公式価格（input / output） | 1 / 2.7 USD per 1M tokens | 2026-12-01T16:22+09:00 | models API |
| キャッシュ読み | 0.1 USD per 1M tokens | 2026-12-01T16:22+09:00 | models API |
| cost_usd（実測） | 未計測 | - | - |
| 残クオータ | 未計測。workspace 全体は README の Go usage を参照 | - | - |

**無料ではない。** hungerg-free の代替として無料枠を維持したい場合は
`hy4-flash-free` / `beam-free` / `iceman-free` を使う。

## 利用可否（2026-12-01 時点）

| 経路 | 状態 | 根拠 |
| --- | --- | --- |
| opencode（本プロバイダ） | 選択可能（カタログ active） | `models` 検索 |
| DSH `agentrouter` プロファイル | 未登録。`opencode-go/step-5-preview` のみモデル表にある | `--dump-config` |
| DSH `web` プロファイル | 未登録 | `--dump-config` |

DSH のモデル表は 2026-11-25 生成のスナップショットなので、
`npx @opencode/console setup deepseek-harness` で再生成するまで `step-5` 本体は選べない。

## 調査 TODO

- [ ] `hy4-flash-free` と同一タスクで品質・速度を比較する（実測してから active へ）。
- [ ] 実リクエストの cost_usd と 429 の有無を記録する。
- [ ] DSH のモデル表を再生成して `step-5` を追加できるか確認する。

## 更新履歴

- 2026-12-01 16:22: hungerg-free の 410 応答を契機に初期レコード作成（candidate）。
