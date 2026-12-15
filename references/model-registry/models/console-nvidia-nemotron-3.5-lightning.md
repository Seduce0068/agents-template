---
type: Reference
title: "console-nvidia/nvidia/nemotron-3.5-lightning-30b-a3b"
description: "NVIDIA NIM の Lightning 系モデル。サブエージェント許可済み。無料性は未検証"
tags:
  - model
  - nvidia
  - nemotron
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
| モデル ID | `console-nvidia/nvidia/nemotron-3.5-lightning-30b-a3b` |
| 表示名 | Nemotron 3.5 Lightning 30B A3B |
| プロバイダ | console-nvidia（Personal / NVIDIA） |
| 状態 | active（2026-11-30 GUI で許可） |

## 特性・コスト

- contextWindow 262144 / maxTokens 262144 / 入力 text（DSH 設定値、公式未照合）。
- NIM の無料クレジット・価格・クオータ: 未検証。lightning 系であることは無料の根拠にしない。
- `list_subagent_models("console-nvidia")` で许可を確認済み。

## 調査 TODO

- [ ] 1 回だけ実リクエストを行い cost_usd / 429 を記録する。
- [ ] 日本語性能をベンチマークする。
