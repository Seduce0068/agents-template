# Third-Party Licenses（外部導入スキルのライセンス一覧）

本リポジトリ本体は [MIT](LICENSE) で公開しています。`skills/`（および退避済みの `skills-archive/`）配下には、再現性とオフライン検証のため外部リポジトリ由来のスキル実ファイルを同梱しています（`.skill-lock.json` 管理下のスキルは出典とハッシュを記録し、個別導入スキルは各スキル配下の `LICENSE` ファイルに著作権表示・ライセンス条文を同梱しています）。

## 1. `.skill-lock.json` 管理下の外部スキル

2026-12-14 時点で GitHub API により確認した出典リポジトリ別ライセンスは以下のとおりです。すべて **MIT** または **Apache-2.0** であり、本リポジトリの MIT ライセンスと両立します。

| 出典リポジトリ | 導入スキル数 | SPDX ライセンス |
| :--- | ---: | :--- |
| `microsoft/azure-skills` | 29 | MIT |
| `tavily-ai/official-workflows` | 6 | MIT |
| `tavily-ai/skills` | 6 | MIT |
| `GoogleChrome/modern-web-guidance` | 1 | Apache-2.0 |
| `microsoft/playwright-cli` | 1 | Apache-2.0 |
| `exa-labs/agent-skills` | 1 | MIT |
| `mattpocock/skills` | 1 | MIT |
| `vercel-labs/skills` | 1 | MIT |

## 2. 個別導入の外部スキル（`skills/*/LICENSE*` 同梱）

| スキル | 著作権表示 | SPDX ライセンス | ライセンスファイル |
| :--- | :--- | :--- | :--- |
| `blast-radius` | Copyright (c) 2026 Lauren Tan (`cursor/plugins` `pstack` `v0.15.51` / `3f7f415`) | MIT | `skills/blast-radius/LICENSE` |
| `cross-review`（Section 3 実行証明ゲート） | Copyright (c) 2026 Lauren Tan (`cursor/plugins` `pstack` `interrogate` `v0.15.51` / `3f7f415`) | MIT | `skills/cross-review/LICENSE-MIT-INTERROGATE` |
| `gemini-api-dev` | Copyright Google LLC (`google-gemini/gemini-skills` `f4f25e3`) | Apache-2.0 | `skills/gemini-api-dev/LICENSE` |
| `graphify` | Copyright 2026 Safi Shamsi and the Graphify contributors (`Graphify-Labs/graphify` `v0.9.132`) | Apache-2.0 (MIT portions retained) | `skills/graphify/LICENSE`, `skills/graphify/NOTICE`, `skills/graphify/LICENSE-MIT` |
| `imogui` | Copyright (c) 2026 MaryCache | MIT | `skills/imogui/LICENSE` |
| `imozuru` | Copyright (c) 2026 MaryCache | MIT | `skills/imozuru/LICENSE` |
| `tear` | Copyright (c) 2026 Anomaly | MIT | `skills/tear/LICENSE` |
| `yomiyasu` | Copyright (c) 2026 nanaism | MIT | `skills/yomiyasu/LICENSE` |
| `yomiyasu`（Unicode データ） | Copyright © 1991-2026 Unicode, Inc. | Unicode-3.0 | `skills/yomiyasu/UNICODE-LICENSE.txt` |

## 3. リファレンス配下のサードパーティ通知

- [`references/anthropics-skills/THIRD_PARTY_NOTICES.md`](references/anthropics-skills/THIRD_PARTY_NOTICES.md)：Anthropic 由来リファレンスに関するサードパーティ通知一覧。
- [`references/verification.md`](references/verification.md)（性能・ベンチマーク測定チェックリスト）：`cursor/plugins` `pstack` `skills/benchmark-checklist/SKILL.md`（`v0.15.51` / `3f7f415`, MIT, Copyright (c) 2026 Lauren Tan、MIT ライセンス全文は [`skills/blast-radius/LICENSE`](skills/blast-radius/LICENSE) を参照）。

## 確認・運用ルール

- 新規に外部スキルを取り込む際は、出典リポジトリのライセンスを確認し、本一覧および `.skill-lock.json`（または個別 `LICENSE` ファイル）を更新します。
- 各スキルの著作権はそれぞれの出典元著作者に帰属します。
