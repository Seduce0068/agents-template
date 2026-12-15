# モデルレジストリ

最終更新: 2026-12-13T22:15:00+09:00（`candidate` 表の状態表記を整合）

swarm 系スキルがサブエージェントのモデルを選ぶときの参照先。
運用手順は [README.md](README.md) を参照。

## active（選択可能）

DSH のサブエージェント設定に登録され、実際に選択できるモデル。
一覧の根拠は `list_subagent_models`（provider: `opencode-go`）。

| モデル | 状態 | verified.at | コスト（実測 / 出典） |
| --- | --- | --- | --- |
| [deepseek-v4.1-flash](models/deepseek-v4.1-flash.md) | active | 2026-11-28 | 0.02410233 USD |
| [iceman-contributor-free](models/iceman-contributor-free.md) | active | 2026-12-06 | 未確認（無料。使用実績は疎通 1 回のみ） |
| [muse-ember-1.1-free](models/muse-ember-1.1-free.md) | active | 2026-12-10 | 未確認（上流公式価格 0 USD。期間限定。DSH probe 成功） |
| [subq-savant-1.4-free](models/subq-savant-1.4-free.md) | active | 2026-12-06 | 疎通確認済み（`opencode-go-responses` 経由、`/responses` 必須・cost_usd 未計測） |

**エージェント既定モデル（`agent-default-model`）は
`opencode-go-responses/muse-ember-1.1-free`（`profiles/web/cordis.patch.yml` 実設定と整合。
2026-12-10 にモデル未指定の probe で成功を確認済み）。**
既定モデルが廃止されると、モデル未指定の子が
全滅する（2026-12-06 に `beam-free` で 6 子連続失敗）。子を起動する前に
本表の `verified.at` が 30 日以内であることを確認し、疑わしければ 1 回 probe する。

## deprecated（選択禁止）

2026-12-01 以降に Go プランでの利用不可を確認したモデル。選択すると
410 `ModelDeprecated` または 400 `server_error` を返す。既定モデルにも指定しない。

| モデル | 廃止日 | 後継 | 根拠 |
| --- | --- | --- | --- |
| [hy4-flash-free](models/hy4-flash-free.md) | 2026-12-01 | [hy4-flash](models/hy4-flash.md)（`-free` 無し） | 400 `server_error`（Go 非収録）と Go `/models` |
| [hungerg-free](models/hungerg-free.md) | 2026-12-01 | [step-5](models/step-5.md)（有料） | ターン失敗 410 とプロバイダ応答 |
| [beam-free](models/beam-free.md) | 2026-12-06 | [beam-contributor](models/beam-contributor.md) | 子ターン 410 `ModelDeprecated`（"Use beam-contributor instead"） |

## candidate（未登録）

カタログやコミュニティ情報で見つかった未登録モデル、または GUI 許可済みだが実測未検証のモデル。
ここからはモデルを選ばない。`swarm-research` で調査してレコードを作成してから評価する。

| モデル | 状態 | verified.at | コスト（実測 / 出典） |
| --- | --- | --- | --- |
| [beam-contributor](models/beam-contributor.md) | candidate | 2026-12-06 | 未確認（登録のみ。疎通未実施） |
| [console-google/gemini-2.5-flash-lite](models/console-google-gemini-2.5-flash-lite.md) | candidate | 2026-11-30 | 未確認（GUI 許可済み・無料枠の候補、実測なし） |
| [console-nvidia/nemotron-3-nano-omni-30b-a3b-reasoning](models/console-nvidia-nemotron-3-nano.md) | candidate | 2026-11-30 | 未確認（GUI 許可済み・NIM 無料条件は未検証） |
| [console-nvidia/nemotron-3.5-lightning-30b-a3b](models/console-nvidia-nemotron-3.5-lightning.md) | candidate | 2026-11-30 | 未確認（GUI 許可済み・NIM 無料条件は未検証） |
| [opencode-go/step-5](models/step-5.md) | candidate | 2026-12-01 | 1 / 2.7 USD per 1M（公式カタログ値、実測なし） |
| [opencode-go/hy4-flash](models/hy4-flash.md) | candidate | 2026-12-07 | 0.07 / 0.281 USD per 1M（公式・ピーク倍率なし・DSH headless 疎通済み 14.33s） |

`list_subagent_models` の provider は `console-google` / `console-nvidia` で、
DSH の GUI（プラグイン → サブエージェント → エージェントが選択可能なモデル）から
追加すると即時に全セッションへ反映される。`cordis.patch.yml` を直接書いても
実行中プロセスには反映されないため、GUI 編集を主手段とすること。

無料ティア・クオータはいずれも未検証。実リクエストの cost_usd と 429 を記録してから
「0 USD」と断定する。

## archived（非参照）

アーカイブ一覧は未作成です（退役モデルは上記 deprecated 表に記録しています）。
アーカイブ済みのモデルは選択してはならない。
