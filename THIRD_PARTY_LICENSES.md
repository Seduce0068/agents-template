# Third-Party Licenses（外部導入スキルのライセンス一覧）

本リポジトリ本体は [AGPL-3.0](LICENSE) で公開しています。`skills/` 配下には、再現性とオフライン検証のため外部リポジトリ由来のスキル実ファイルを同梱しています（出典とコミットハッシュは `.skill-lock.json` に記録）。

2026-12-14 時点で GitHub API により確認した出典リポジトリ別ライセンスは以下のとおりです。すべて **MIT** または **Apache-2.0** であり、AGPL-3.0 と両立します。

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

## 確認・運用ルール

- 新規に外部スキルを取り込む際は、出典リポジトリのライセンスを確認し、本一覧および `.skill-lock.json` を更新します。
- 各スキルの著作権はそれぞれの出典元著作者に帰属します。
