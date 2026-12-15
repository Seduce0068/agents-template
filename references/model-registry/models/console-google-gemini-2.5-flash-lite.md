---
type: Reference
title: "console-google/console-google/gemini-2.5-flash-lite"
description: "Google Gemini 2.5 Flash-Lite。サブエージェント許可済み。無料性は未検証"
tags:
  - model
  - google
  - gemini
generated:
  by: dsh-agent
  at: "2026-11-30T13:05:00+09:00"
verified:
  at: "2026-11-30T13:05:00+09:00"
status: active
---

## 登録情報

| 項目 | 値 |
| --- | --- |
| モデル ID | `console-google/console-google/gemini-2.5-flash-lite` |
| 表示名 | Gemini 2.5 Flash-Lite |
| プロバイダ | console-google（Personal / Google） |
| 状態 | active（2026-11-30 GUI で許可） |

## 特性・コスト

- 応答速度・実品質: 未計測。
- 公式価格 / 無料ティア / クオータ: 未検証。Flash-Lite 系は無料枠の候補だが、当該 DSH 経路の条件は未確認。
- `list_subagent_models("console-google")` で许可を確認済み。

## 調査 TODO

- [ ] 1 回だけ実リクエストを行い cost_usd / 429 を記録する。
- [ ] 日本語推論・構造化出力・ツール使用をベンチマークする。
