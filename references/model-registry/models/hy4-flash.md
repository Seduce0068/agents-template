---
type: Reference
title: "hy4-flash"
description: "opencodeGO の低単価モデル（Tencent Hy4 flash）。ピーク倍率なし・短中期の探索/読解向け"
tags:
  - model
  - opencode-go
  - paid
generated:
  by: agy
  at: "2026-12-07T09:45:51+09:00"
verified:
  at: "2026-12-07T09:45:51+09:00"
status: candidate
---

## 登録情報

| 項目 | 値 |
| --- | --- |
| モデル ID | `opencode-go/hy4-flash` |
| Canonical ID | `tencent/hy4-flash` |
| 表示名 | Hy4 flash |
| プロバイダ | opencode-go |
| 状態 | candidate（DSH headless 疎通済み、DSH web `allowedModels` 未登録） |
| 初回確認 | 2026-12-01 |
| 最終検証 | 2026-12-07 |

## 特性

| 観点 | 値 | 出典 | 信頼度 |
| --- | --- | --- | --- |
| 公開日 | 2026-11-30 | models API | 公式 |
| 能力・特徴 | Tencent の低コスト Hy4 層（220B total / 12B active、Engram 64B）。画像理解、日常エージェント・探索・文書処理向け | models API / [tencent/Hy4-flash](https://huggingface.co/tencent/Hy4-flash) | 公式 |
| 推論 | 対応（`effort: none / high`、`none` で思考 OFF 可） | models API | 公式 |
| コンテキスト長 | 1,048,576 tokens（入力上限 983,040） | models API | 公式 |
| 出力上限 | 65,536 tokens | models API | 公式 |
| ツール / 制御 | `tools: true`、`cache.implicit: true`、`structured_output: true`、`system_updates: false` | models API | 公式 |
| 学習利用 / ZDR | `training: false` / `zdr: true` | models API | 公式 |
| 応答速度・疎通 | DSH headless 単発応答 14.33 秒（`HY4_OK`、2026-12-07） | `worker-dispatch --profile dsh --dsh-patch hy4` | 実測 |

## コスト / クオータ（スナップショット）

| 項目 | 値 | 取得時刻 | 出典 |
| --- | --- | --- | --- |
| 公式価格（input / output） | 0.07 / 0.281 USD per 1M tokens | 2026-12-07T09:38+09:00 | models API |
| キャッシュ読み取り | 0.003 USD per 1M tokens | 2026-12-07T09:38+09:00 | models API |
| ピーク倍率 | なし（常時 1 倍。`deepseek-v4.1-flash` の平日 2 倍対象外） | 2026-12-07T09:38+09:00 | models API |
| Go 月間上限 | go: 100 / go-plus: 200 / go-teams: 105 USD | 2026-12-07T09:38+09:00 | models API |
| cost_usd（実測） | 未計測 | - | `get_usage` 未確認 |
| 残クオータ | モデル別なし。workspace 全体は README の Go usage を参照 | 2026-12-07T09:38+09:00 | usage API |

## 適性と使い分け（`deepseek-v4.1-flash` との比較）

- **向く用途**: 単発〜5 ターン程度のコード読解・影響調査・静的確認・文書処理・平日日中（JST 10–13 / 15–19 時）の量産。
  [Bito 2026-12-03 実測](https://bito.ai/blog/tencent-hy4-flash-vs-deepseek-v4-1-flash/)では 1-shot **81.1%**、5-step **65.7%**
  （セッション費用 0.09 USD vs DeepSeek 0.44 USD）。
- **不向き**: 実装ターンや 10〜20 ターン超の長尺 SWE 作業（Bito 20-step **60.2%** vs DeepSeek **76.4%**、
  [Tencent 公式カード](https://huggingface.co/tencent/Hy4-flash)でも long-horizon SWE には非推奨）、65k 超の大量出力。

## 利用可否

- **opencode**: `opencode-go/hy4-flash` として選択可。
- **DSH headless**: `~/.dsh/cordis.patch.yml` 登録および `~/.dsh/patches/model-hy4.yml` 作成済み。
  `DSH_PATCH=hy4`（`dsh-task.rs`）および `worker-dispatch --profile dsh --dsh-patch hy4` で疎通確認済み。
- **DSH web**: `~/.dsh/cordis.patch.yml` に定義済み。次回 `dsh web` 再起動後に GUI から `allowedModels` へ追加すると選択可能になる。

## 調査 TODO

- [ ] 実運用の `get_usage` で `cost_usd` と 429 有無を記録する。
- [ ] `dsh web` 再起動後に GUI から `allowedModels` へ登録して `active` 昇格を判断する。

## 更新履歴

- 2026-12-07 09:45: 初期レコード作成（models API メタデータ・一次ベンチ比較・DSH headless 疎通 14.33s を反映、`candidate`）。
