# 容量節約のルーティング

ホスト（OpenCode Go）のクォータを守るため、読み取り・要約・第二意見を
無料ワーカーへ逃がす。書き込み・統合・最終判断は親が持つ。

## オーケストレーター

設計・分解は Gemini（Task + Gemini 4 Neon / Antigravity Neon）を第一候補にする。
`gemini-proxy.py relay --surface task --profile orchestrator` で、作業 package と
担当 worker を出させる。親（Go）は実行・統合・最終検証を担う。
Claude の役割と GPT の採否は未定。

## ワーカー

| エージェント | モデル | 実測 | 用途 |
| --- | --- | --- | --- |
| `free-explore` | `opencode/deepseek-v4.1-flash-free` | 5〜7 秒 | 広い探索、要約。第一候補 |
| `nvidia-fast` | `nvidia/z-ai/glm-5.3-flash` | 3.6 秒 | 素早い第二意見、差分の読み |
| `amd-long-context` | `amd/deepseek-v4.1-flash` | 変動（capacity 時あり） | 1M context。巨大ログ・複数文書 |
| `logfare-fallback` | `logfare/auto` | 29 秒 | 予備。**ツールを使わない**ので本文を渡す要約だけ |
| `gemini-researcher` | Gemini API | 2〜3 秒 | Web 調査。出典が必要なとき |
| `nvidia-reviewer` | `nvidia/moonshotai/kimi-k3.1-pro` | 30 秒超 | 深い独立レビュー。混雑時は待たない |
| DSH headless | `opencode-go/deepseek-v4.1-flash` | 10〜12 秒 | DSH のセッション・スキル・権限が要るとき。**Go 枠を消費** |

## 順番

1. `free-explore`（Zen）。探索・要約の既定。
2. `nvidia-fast`（NVIDIA GLM 5.3 Flash）。Zen が落ちたとき、または別視点。
3. `amd-long-context`（AMD）。入力が 20 万トークンを超えるとき。
4. `logfare-fallback`（Logfare）。本文をプロンプトに含めた要約のみ。
5. 親（Go）。3 回失敗したとき、書き込み、統合、最終判断。

- 同じタスクで 3 回失敗したら待たずに親へ戻す。
- 無料ワーカーの報告は仮説。ファイル内容は親が Runtime Proof で確認する。
- 秘密情報はどの無料ワーカーにも渡さない。
- `logfare-fallback` は read ツールを呼ばないことがある。ファイルを読ませず、
  本文をプロンプトへ貼る。
- `~/.local/bin/worker-dispatch`（既定 `--profile auto`）は `--inline-only` で `summarize`、100KB 超で
  `long`、先頭 2,000B のレビュー/監査語で `review`、既定 `explore` は 4 スロットラウンドロビン
  （`explore` / `dsh-free:subq` / `fast` / `dsh-free:iceman`）で OpenCode 無料系と `dsh-free` へ
  負荷分散し、最大 3 回フォールバックする（`--no-dsh-auto` または `WORKER_DISPATCH_AUTO_DSH=0` で
  無効化可。Go 枠 `dsh` と `dsh-free:nvidia` は `auto` 探索先に入れない）。
- `logfare/auto` は `--inline-only` / `--profile summarize` / `--profile logfare` 指定時のみ選択され、
  `auto` 探索や通常フォールバック先には入らない。
- Go 枠を消費せずに DSH headless だけを強制するときは `worker-dispatch --profile dsh-free`
  （`subq` → `iceman` → `nvidia` の順で自動フォールバック）または
  `DSH_PATCH=subq|iceman|nvidia dsh-task.rs` を使う。
- Go 枠消費モデルを使う場合の使い分け: 短〜中期の探索・コード読解・文書処理・平日日中
  （JST 10–13 / 15–19 時）は低単価かつピーク倍率なしの `opencode-go/hy4-flash`（`DSH_PATCH=hy4`）、
  本格的なコード実装や 10 ターン超の長尺エージェント作業は `opencode-go/deepseek-v4.1-flash` を使う。

## 窓口の逃がし先

| 作業 | 逃がし先 |
| --- | --- |
| 調査・下書き | Gemini アプリの **Task + Gemini 4 Neon**（`gemini-proxy.py relay --surface task`） |
| ローカルコード | Antigravity CLI（`gemini-proxy.py run --route antigravity --cwd ...`） |
| GPU・ノートブック | Colab の `agy`（AI Pro の compute units） |
| 画像・GUI 無料枠 | DeepAI Code（`deepai-relay.py`、人手リレー） |
| 短いテキスト処理 | Gemini API（`gemini-proxy.py run --route api` / `worker-dispatch --profile gemini-api`、Tier 1 GCP クレジット） |
| Colab GPU ローカル LLM | `colab-llm start` + `worker-dispatch --profile colab-llm`（使用後は `colab-llm stop`） |

## 実測メモ

- Zen free は read / write ツールを呼べた（5〜7 秒）。
- NVIDIA GLM 5.3 Flash は read ツールを呼べた（3.6 秒）。
- Logfare auto は read を呼ばず、内容を捏造した。本文渡し専用にする。
- AMD は `DeepSeek-V4.1-Flash` が capacity で retry になることがあった。
- `agy -p` は 1 回で約 22k トークン入力を使う。短文の連発に使わない。
- DSH headless は `~/.config/opencode/scripts/dsh-task.rs` で呼ぶ。
  `DSH_PROFILE` / `DSH_JSON` / `DSH_TIMEOUT` を取る。headless の agent preset は
  未活性なので、レビューは opencode の無料ワーカーへ。
- DSH の `trial` は 2026-12-05 時点で 120 秒応答なし。`agentrouter` は
  headless アプリではない。無料の DSH 経路は未確立。

## Gemini Task 補完と `agy` 枠監視メモ（2026-12-09 追記）

- **Gemini Task（Neon）の役割**: `agy` や Gemini API と別枠かつ緩いクオータを活かし、
  重い最適化案出し・横断レビュー・大量トリアージ・Cold Catalog（外部スキル索引）の司書照合を優先委譲する。
  なお **Neon 原則** とし、意図しない Hydrogen 自動切替に注意する。
- **`agy` 認証・残量・安定化**: ヘッドレス環境のログインはタイムアウトしない `agy acp --login` を使う。
  `agy usage` はタブ区切り（残量%・UTC 時刻）のため、使用率表示時は `100 - 残量%` へ反転・JST 変換し、
  リセットが `1970-01-01` の未設定行は除外する。プロキシ環境で `agy -p` が HTTP/2 `EOF` で落ちる場合は
  `GODEBUG=http2client=0` を付与する。長期認証維持には Personal Mode OAuth
  （`authProviderType: "google_credentials"`）や Colab 標準組込み `agy` も併用候補とする。
- **Antigravity 2026-12-01 規約境界**: 無改変 `agy` の外部ハーネス起動・`agy -p`・ACP ラップは明示許可。
  生 OAuth トークン抽出・生モデル代理プロキシ・アカウント共有は禁止。

## クオータ枯渇時のセッション引き継ぎ（2026-12-15 実測）

外部ハーネス（agy 等）実行中に利用上限（429 `RESOURCE_EXHAUSTED`）で停止した場合、画面出力（最終テキスト）だけでは途中までの成果が見えない。内部記録はセッションごとにローカルへ保存されるため、
別モデル／別ハーネスへ引き継ぐ前に必ず確認する。

1. **記録の特定**: agy は `~/.gemini/antigravity-cli/brain/<uuid>/.system_generated/logs/chunks/transcript/*.jsonl`
   へセッション履歴を保存する。対象セッションは更新時刻が直近のもの（会話DBは同階層の `conversations/<uuid>.db`）。
2. **構造の把握**: transcript の各行はステップ（`step_index` / `type` / `thinking` / `tool_calls` / `model` / トークン数）。
   `thinking` と `tool_calls` が内部思考とツール実行の履歴であり、画面出力は最終テキストの一部に過ぎない。
3. **引き継ぎ前の集計**: `type` 別件数、`tool_calls` の要旨（コマンド種別と対象パスのみ。本文・値は出さない）、停止位置（最後のステップと種別）を確認する。
4. **引き継ぎ**: 元プロンプト＋確認済み成果（ツール実行要旨と検証済み事項）＋未完了事項（停止位置と残タスク）を別モデル／別ハーネスへ渡す。元プロンプトの制約（読み取り専用等）は維持する。
5. **検証**: 引き継ぎ先の報告は仮説扱いとし Runtime Proof で確認する（既存原則をそのまま適用）。
6. **枠の確認**: `agy usage` で系統別（Gemini系／Claude・GPT系）×期間別（週間／5時間）の残量を確認する。週間枠が残っていても5時間枠が先に枯渇し得るため、エラー時はどちらの枠が原因かを特定してから切替先を選ぶ（別系統への切替が即効する）。
