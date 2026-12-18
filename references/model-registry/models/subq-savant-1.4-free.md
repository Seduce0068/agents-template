---
type: Reference
title: "subq-savant-1.4-free"
description: "opencodeGO の無料モデル。Responses API 専用ルート（opencode-go-responses）経由で疎通済み"
tags:
  - model
  - opencode-go
  - openai-responses
generated:
  by: dsh-agent
  at: "2026-12-06T20:20:00+09:00"
verified:
  at: "2026-12-06T20:35:01+09:00"
status: active
---

## 登録情報

| 項目 | 値 |
| --- | --- |
| モデル ID | `opencode-go-responses/subq-savant-1.4-free` |
| 表示名 | SubQ Savant 1.4 Free |
| プロバイダ | `opencode-go-responses`（`api: openai-responses`） |
| 状態 | active（`allowedModels` に設定済み。既定モデルは `muse-ember-1.1-free`） |
| 初回確認 | 2026-12-06（ユーザー情報） |
| 最終検証 | 2026-12-06T20:35:01+09:00 |

## 特性

| 観点 | 値 | 出典 | 信頼度 |
| --- | --- | --- | --- |
| 応答速度 | 疎通応答は数秒以内（ベンチ未実施） | 実測 probe / DSH E2E | 一部実測 |
| 能力・特徴 | ツール呼び出し・Prompt Cache（`cacheReadTokens` 計上）対応 | DSH headless E2E 実測 | 実測 |
| コンテキスト長 | 未確認（`cordis.patch.yml` はルート既定値を使用） | - | 未確認 |
| 学習利用 / ZDR | 未確認（models API 未照合） | - | 未確認 |
| 安定性 | `/chat/completions` 不可、`/responses` は 200 正常動作 | 実測（2026-12-06） | 実測 |

## プロトコル制約と分離経緯（2026-12-06）

`opencode-go`（`api: openai-completions` / `/chat/completions`）経由では、ツール呼び出しなし
の単発会話は HTTP 200 を返す一方、ツール結果（`role: "tool"`）を含むターンを送ると
OpenCode Go ゲートウェイ側の変換不備により次の 400 エラーで失敗する。

```text
400 Upstream request failed: [validation_error] Validation failed:
input/.../output: must be string; input/.../output: must be array;
input/.../output: must match a schema in anyOf
```

一方、同エンドポイント（`https://opencode.ai/inference/go/openai/v1`）の `/responses`
（`api: openai-responses`）に対して `function_call` / `function_call_output` を送った場合は、
非ストリーム・`stream: true` の双方で HTTP 200 を返し正常完了する。

`dsh-llm-pi-ai` では `api` がプロバイダルート単位であり、同居する `beam-contributor` や
`iceman-contributor-free` は逆に `/responses` で 400 / 422 になるため、専用の
`opencode-go-responses` ルートへ分離した。

## 検証証跡（2026-12-06）

- 直接 probe（`/chat/completions`、tool あり）: HTTP 400 `validation_error` 再現
- 直接 probe（`/responses`、tool あり、非ストリームおよび `stream: true`）: HTTP 200 完了
- DSH headless E2E（`opencode-go-responses/subq-savant-1.4-free`、`bash` ツール実行 →
  次ステップ応答）: `turn/end` `completed`（400 エラーなし）

## 調査 TODO

- [ ] models API でコンテキスト長と学習利用 / ZDR 条件を確認する。
- [ ] 実リクエストの `cost_usd` とレート制限（429 有無）を 24h 運用後に記録する。

## 更新履歴

- 2026-12-06 20:20: ユーザー情報（無料モデル 3 種の 1 つ）を根拠に candidate として作成。
  `allowedModels` へ追加したが、起動時カタログ未収録のため選択不可を実測。
- 2026-12-06 20:35: `/chat/completions` での tool 結果 400 再現と `/responses` での 200 成功、
  および新設ルート `opencode-go-responses` 経由の DSH E2E 成功を反映し `active` へ昇格。
