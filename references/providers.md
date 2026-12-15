---
type: Reference
title: "プロバイダ・ハーネス接続の現状（2026-12-04）"
description: "opencode、DSH、Antigravity、ZCode、Qoder、DeepAI のモデル提供元・認証・指示投入方法と検証コマンド"
tags:
  - providers
  - models
  - opencode
  - dsh
  - antigravity
generated:
  by: opencode
  at: "2026-12-04T19:40:00+09:00"
status: draft
---

## 原則

- 秘密値は設定ファイルと secret ファイルにだけ置き、会話・引数・ログへ出さない。
- モデル ID は入れ替わる。使う前に `opencode models` と各 CLI の `models` で実在を確認する。
- 無料モデルはレート制限・廃止・品質変動がある。常用は有料の安定モデル、探索・要約・下書きは無料モデルへ寄せる。
- ハーネスごとに認証経路が違う。同じ API キーが全ハーネスで使えるとは限らない。

## opencode

設定: `~/.config/opencode/opencode.jsonc`
秘密: `~/.config/opencode/.env`、`~/.config/opencode/secrets/*.key`

### 使えるプロバイダ（確認済み）

| プロバイダ | 認証 | 確認 |
| --- | --- | --- |
| `opencode`（Zen） | OpenCode アカウント | `opencode models` に 10 モデル |
| `nvidia` | `NVIDIA_API_KEY`（NVIDIA NIM） | `/v1/models` 200 |
| `google` | `secrets/gemini.key`（Gemini API） | `v1beta/models` 200 |
| `amd` | `secrets/radeon.key`（設定済み） | `chat/completions` 200（`api.tokenlab.amd.com`） |
| `logfare` | `secrets/logfare.key`（設定済み） | `/models` 200、`chat/completions` 200 |
| `zai` | `ZAI_API_KEY` | 24 モデル |
| `ollama-cloud` | `OLLAMA_CLOUD_API_KEY` | `ollama-cloud/beam` |

### Jev（非エージェント / classifier）

- OpenCode Console のカタログには `jev-1.13` / `jev-1.13-free` / `jev-1.14` が
  存在し、2026-12-05 時点で enabled / available（`opencode_console.list_models` で確認）。
- ただし **エージェント／チャットモデルではない**。`opencode models` には出ず、
  `opencode run -m opencode/jev-1.14` は `Model unavailable` で失敗する。
- 正体は TypeSafe の System One（decision / classifier）モデル。呼び出しは
  `chat/completions` ではなく、判定用のエンドポイントを使う。TypeSafe 直なら
  `POST https://api.typesafe.ai/v1/systemone`（`Authorization: Bearer`）。
- DSH では `@earendil-works/pi-ai` のビルトイン classifier
  （`typesafe/jev-latest` など）として使われる。
- **OpenCode Go での呼び出し（2026-12-05 実測）**:
  `POST https://opencode.ai/inference/go/systemone/v1/systemone` に
  `Authorization: Bearer $OPENCODE_GO_API_KEY` と次の body を送る。

  ```json
  {
    "model": "jev-1.14",
    "state": "判定したい文章",
    "questions": {
      "billing": { "type": "noul", "instructions": "Is this about billing?" },
      "tone": { "type": "choice", "instructions": "Tone?", "criteria": { "angry": "...", "calm": "..." } },
      "urgency": { "type": "score", "instructions": "Urgency?", "criteria": ["Can wait", "This week", "Today"] }
    }
  }
  ```

  返り値は `answers`（noul / choice / score / box）と `usage`。実測では
  `billing.noul=0.99`、`tone.choice=calm (0.96)`、`urgency.score=1.27`、
  `usage.opencode.billing_source=go`、`list_cost=1.709e-05`、`cost=0`。
- Go が含む decision model は **`jev-1.14` のみ**。`jev-1.13-free` と
  `jev-latest` は Go エンドポイントで 400（`isn't included in OpenCode Go`）。
  `jev-1.13-free` は Zen 側の無料枠の可能性があるが、Go キーでは使えない。
- OpenAI Decisions 形式は `POST https://opencode.ai/inference/go/openai/v1/decisions`。
- 料金は入力 $0.042/1M、出力無料。Go の月次 allowance から引かれ、`usage.cost` は 0 表示。
- `opencode run -m opencode/jev-1.14` はエージェント用モデルではないため使えない。
  呼び出しは上記 systemone エンドポイントを直接叩く。
- 採点用スクリプト: `~/.config/opencode/scripts/jev-score.py <files|dirs>`。
  `keep` / `kind` / `expand` / `quality` を TSV か JSON で返し、結果を
  `~/.cache/jev-score/` にキャッシュする。PoC の実測は
  `document/deepseek-harness/default-workspace/docs/jev-scoring-poc-2026-12-05.md`。
- **UA 必須**: `Python-urllib` の既定 User-Agent は Cloudflare が 1010 で拒否する。
  `User-Agent: opencode/1.0` などを明示する（curl は既定で通る）。

### 無料モデル（opencode Zen）

`opencode models | grep '^opencode/'` で確認する。2026-12-04 時点:

- `opencode/deepseek-v4.1-flash-free`（既定の軽量処理に採用）
- `opencode/big-pickle`
- `opencode/flint-40b-free`
- `opencode/hy4-flash-free`
- `opencode/iceman-free`
- `opencode/mimo-v2.6-flash-free`
- `opencode/nemotron-3.5-lightning-free`
- `opencode/nemotron-3.5-super-vl-free`
- `opencode/seaglass-alpha-free`
- `opencode/tidepool-alpha-free`

### その他の無料枠

`opencode models | grep -i free` で確認できる。2026-12-05 時点の例:

- `aihubmix/coding-glm-5.3-flash-free`、`aihubmix/coding-minimax-m2.7-free`、
  `aihubmix/qwen3.8-flash-free`、`aihubmix/nemotron-3.5-lightning-free`
- `console-openrouter/google/gemma-4-31b-it:free`、
  `console-openrouter/nvidia/nemotron-3.5-lightning:free`
- ローカル Ollama: `qwen2.5:7b`、`qwen2.5:3b`、`kun432/cl-nagoya-ruri-base`

### 設定済みの使い分け

- `small_model`: `opencode/deepseek-v4.1-flash-free`（タイトル・要約）
- `free-explore` サブエージェント: `opencode/deepseek-v4.1-flash-free`（読み取り専用の探索）
- `gemini-researcher` サブエージェント: `google/gemini-3.6-flash`（調査・要約、Web 参照可）
- `nvidia-reviewer` サブエージェント: `nvidia/moonshotai/kimi-k3.1-pro`（独立レビュー）

`google/gemini-3.8-flash` と `google/gemini-flash-latest` は 2026-12-04 時点で高需要のため
リトライが続いた。`google/gemini-2.5-flash-lite` と `google/gemini-3.6-flash` は動作確認済み。

### ワーカーディスパッチ（worker-dispatch）

- `~/.local/bin/worker-dispatch`（実体: `~/.config/opencode/scripts/worker-dispatch.rs`）は、
  `opencode` と `dsh` の単発ワーカータスクを統一実行する CLI ラッパー（2026-12-06 追加・12-07 強化）。
- 既定の `--profile auto` では、プロンプト内容とフラグからルートを選択する（`--inline-only` → `summarize`、
  100KB 超 → `long`、先頭 2,000B 内のレビュー/監査語 → `review`、既定の `explore` は 4 スロットラウンドロビンで
  `explore` / `dsh-free:subq` / `fast` / `dsh-free:iceman` へ自動負荷分散し、最大 3 段フォールバック）。
  `auto` / `explore` / `fast` / `long` / `review` には Go 枠 `dsh`・`dsh-free:nvidia`・`logfare` を含めない。
- 明示プロファイル:
  - `explore`: `opencode/deepseek-v4.1-flash-free`（`-> fast -> long`）
  - `fast`: `nvidia/z-ai/glm-5.3-flash`（`-> explore -> long`）
  - `long`: `amd/deepseek-v4.1-flash`（`-> explore -> fast`）
  - `review`: `nvidia/moonshotai/kimi-k3.1-pro`（`-> fast -> explore`）
  - `summarize`: 本文直渡し要約専用（`explore -> fast -> logfare`）
  - `logfare`: `logfare/auto`（`-> explore -> fast`）
  - `dsh`: `~/.config/opencode/scripts/dsh-task.rs`（既定は自動フォールバック無効、`--dsh-patch` 併用可）
  - `dsh-free`: `dsh-task.rs` の無料パッチ 3 段（`subq` → `iceman` → `nvidia`）
  - `gemini-api`: `gemini-proxy.py run --route api`（Tier 1 GCP クレジット枠、`-> explore -> fast`、`--gemini-model` 指定可）
  - `gemini-pro`: `gemini-4-hydrogen` → `gemini-4-neon` → `gemini-3.6-flash`（Gemini API 経由）
  - `colab-llm`: `colab-llm chat`（Colab GPU ローカル Ollama、`-> explore -> fast`、`--colab-model` 指定可）
- 主なフラグ: `--cwd`、`--timeout`（既定 180 秒）、`--attempt-timeout`、`--max-attempts <1..=3>`、
  `--fallback` / `--no-fallback`、`--dsh-auto` / `--no-dsh-auto`（`WORKER_DISPATCH_AUTO_DSH=0` で
  `auto` 探索の `dsh-free` 負荷分散を無効化可、`WORKER_DISPATCH_STATE_DIR` でカウンタ保存先変更可）、
  `--allow-gemini-fallback`（または `WORKER_DISPATCH_GEMINI_FALLBACK=1` で 3 次先を `gemini-api` へ変更）、
  `--inline-only`、`--dsh-patch`、`--gemini-model`、`--colab-model`、`--no-archived`
  （既定で `opencode run --archived` を付与）、`--max-lines`（既定 80 行超過時は
  `~/.local/share/worker-dispatch/logs/` へ退避）、`--stdin`、`--dry-run`、`-v`/`--verbose`。
- 実行時はプロンプトを `stdin` 経由で子プロセスへ渡し、送信前に秘密値パターン
  （PEM / `sk-*` / `AIza*` / `gh*` / `AKIA*` / `xox*` / `nvapi-*` / 主要キー環境変数代入）を
  検知した場合は `exit 3` で遮断する。

### 検証

```bash
opencode models | grep -E '^(opencode|nvidia|google|amd|logfare)/'
opencode run -m opencode/deepseek-v4.1-flash-free "Reply with exactly: FREE_OK"
opencode run -m nvidia/moonshotai/kimi-k3.1-pro "Reply with exactly: NVIDIA_OK"
opencode run -m google/gemini-2.5-flash-lite "Reply with exactly: GEMINI_OK"
~/.config/opencode/scripts/check-providers.rs
```

## Gemini API のクレジット

- `google` プロバイダは `secrets/gemini.key` の API キーで動作する。
- クレジット消費は、キーに紐づく Google Cloud プロジェクトの請求設定に依存する。
  請求先が有効なら Cloud クレジット・有料枠から引かれ、未設定なら AI Studio の無料枠の範囲で動く。
- 2026-12-04 時点で、Gemini API が有効かつ請求有効なプロジェクトが 1 つある
  （`gen-lang-client-0742085763`、請求先 `011760-C91E62-13C465`）。キーがこのプロジェクト所属なら
  有料枠・クレジットから引かれる。キー単体から所属プロジェクトは判定できないため、残高は
  Cloud コンソールで確認する。
- 無料枠の上限・対象モデルは変わる。高頻度・長文は有料枠か別プロバイダへ逃がす。
- 2026-12-07: Google AI Pro 特典による GCP クレジット（約 1,500 クレジット、Tier 1）前提で運用可能。
  `~/.config/opencode/scripts/gemini-proxy.py`（`~/.local/bin/gemini-proxy`）は
  `secrets/gemini.key` を環境変数より優先（シェル上の無効な 39 文字 `GEMINI_API_KEY` 回避）、既定モデル順を
  `gemini-2.5-flash-lite` → `gemini-3.6-flash` → `gemini-4-hydrogen` → `gemini-3.8-flash` に更新し、
  `--stdin` に対応した（`GEMINI_API_OK` 1.57s 実測）。
  `worker-dispatch --profile gemini-api` / `gemini-pro` / `--allow-gemini-fallback` から自動分散へ組み込み済み。
- **Prepay の落とし穴（2026-12-08）**: 前払い残高と GCP/プロモーションクレジットは別勘定。クレジットは
  前払い残高を補充せず、利用料の計上時に**対象料金だけ**を相殺する。公式には $5 以上の前払い残高が
  クレジット引き当ての前提（[公式ブログ](https://blog.google/innovation-and-ai/technology/developers-tools/google-cloud-credits-gdp-ai-studio/)）。
  前払いが 0 以下になるとクレジットの引き当ても止まり、券が残ったまま 402 `prepayment credits are depleted` になる。
  再開にはマイナス解消後も $5 相当以上が残る額を入れる。詳細は Mnemon Document
  「Gemini API Prepay と Google Cloud クレジットの引き当て仕組み（2026-12-08）」。

## DSH（DeepSeek Harness）

設定: `~/.dsh/cordis.patch.yml`、`~/.dsh/profiles/*`
秘密: `~/.config/opencode/dsh.env`（systemd）、`~/.dsh/.env`（headless）

### 指示の出し方

```bash
# 1 回だけ実行して結果を表示
dsh --profile headless "run the tests and report failures"

# JSON イベントで受ける
dsh --profile headless --json "review the diff"

# 継続・権限指定
dsh --profile headless --session-id <id> "continue"
dsh --profile headless --permission-mode workspace-write "fix the failing test"

# ラッパー
~/.config/opencode/scripts/dsh-task.rs "run the tests"
```

opencode のスラッシュコマンド `/dsh <指示>` からも呼べる。

### 委譲先としての DSH

- `dsh-task.rs` は `DSH_PROFILE`（既定 `headless`）、
  `DSH_PATCH`（パスまたは `subq` / `iceman` / `nvidia` / `hy4` / `amd` / `logfare` 等のショートネーム）、
  `DSH_JSON=1`、`DSH_TIMEOUT`（既定 300 秒）、`DSH_CWD`、`DSH_SESSION_ID`、`DSH_PERMISSION_MODE`、
  `DSH_APPROVAL_POLICY`（`ask` / `never`）、`DSH_DRY_RUN=1` を取る。プロンプトは `dsh ... -` へ stdin で渡す。
- 認証キーはファイル全体 `source` をせず、`RADEON_API_KEY` / `LOGFARE_API_KEY` / `NVIDIA_API_KEY` / `ZAI_API_KEY` /
  `OPENCODE_CONSOLE_TOKEN` のみを `~/.dsh/.env` や `~/.config/opencode/dsh.env` 等から安全に抽出して渡す。
- headless の既定モデル自体は `opencode-go/deepseek-v4.1-flash` のため **Go 枠を消費する**（実測 10〜12 秒）。
  Go 枠を使わずに DSH headless を呼ぶ場合は、`DSH_PATCH=subq|iceman|nvidia` または
  `worker-dispatch --profile dsh-free` を使用する（`~/.dsh/patches/model-subq-free.yml` /
  `model-iceman-free.yml` / `model-nvidia.yml`）。`subq` は `opencode-go-responses/subq-savant-1.4-free` 経由で疎通済み（16 秒）。
- `trial` は `deepseek-official/deepseek-flash`。2026-12-05 は 120 秒で応答なし。
- `agentrouter` は `gpt-5.6-sol` だが headless アプリではなく、タスク引数を受けない。
- headless では agent preset（arch / ops / security / test）が `agentPresets` 待ちで
  未活性。レビューは opencode 側の `nvidia-reviewer` などに任せる。
- 使い分け: DSH のセッション・スキル・権限・監査ログが要るときだけ DSH（無料モデルで足りる場合は `--profile dsh-free`）。
  量産の要約・探索は `worker-dispatch`（`opencode run` 系無料ワーカー）へ逃がす。
- **AMD / Logfare / 無料モデル / Go 省コストパッチは登録済み**。`~/.dsh/.credentials.yaml` の `refs` に
  `RADEON_API_KEY` / `LOGFARE_API_KEY` を保存し、headless 用パッチとして `~/.dsh/patches/` に
  `model-amd.yml`、`model-logfare.yml`、`model-subq-free.yml`、`model-iceman-free.yml`、`model-nvidia.yml`、`model-hy4.yml`
  （`opencode-go/hy4-flash`、Go 枠・低単価・ピーク倍率なし・DSH headless 疎通 14.33s）を配置済み。
  （`model-amd.yml` / `model-logfare.yml` は `isolate.credentials: default` に切り替え、その他は `cordis.patch.yml` の `merged` 資格情報を維持）。
- 実測: AMD は 19〜90 秒（capacity 変動）、Logfare は 2 分 12 秒。
  Logfare はツールを呼ばずに内容を捏造することがあるので、本文渡しの要約だけ。
- DSH web の `subagent-codex` / `subagent-claude-code` は 0.2.3-alpha.2 のままで、
  0.2.3-alpha.3 と非互換のため無効化される。使う前に更新する。

### プロバイダ

`cordis.patch.yml` の `llm-pi-ai` に `opencode-go`、`opencode-go-responses`、`console-nvidia`、
`console-google`、`console-openrouter`、`ollama-cloud`、`nvidia`、`zai`、`orcarouter`、`google`、
`amd`、`logfare` が定義済み。`amd` と `logfare` は `RADEON_API_KEY` / `LOGFARE_API_KEY` の設定で有効になる。

- **資格情報の統合（2026-12-06）**: `~/.dsh/plugins/dsh-credentials-merge/index.js` を
  `isolate.credentials: merged` として組み込み、`opencode-console` 隔離スコープ（`OPENCODE_CONSOLE_TOKEN`）の
  参照解決（`resolve` / `describe`）と既定ローカルストア（`~/.dsh/.credentials.yaml` / 環境変数）を統合した。
  書き込み・record 操作はローカルストアへ委譲するため、`llm-pi-ai` で両系統のキーを併用できる。
- **Responses API 分離（2026-12-06）**: `subq-savant-1.4-free` は `/chat/completions` のツール結果変換バグを
  回避するため、`opencode-go`（`openai-completions`）から独立した `opencode-go-responses`
  （`api: openai-responses`、`https://opencode.ai/inference/go/openai/v1`）へ分離し、
  `web` プロファイルの既定モデル・subagent 許可モデルへ設定した。
- **Google の 3 経路（2026-12-08）**: `google`（直接 Gemini API、`GOOGLE_API_KEY`）と
  `console-google`（Console の管理カタログを `/inference/anthropic` 経由で利用、`OPENCODE_CONSOLE_TOKEN`）と
  `console-google-byok`（Console BYOK 接続を `/inference/custom/<conn_id>` 経由で利用、同じく Console トークン）は別物。
  BYOK 側でモデルを有効にしても管理カタログ側の有効化にはならず、`console-google` は 402/403
  （DSH では「クォータを使い切りました」と表示）になることがある。
  BYOK 接続を DSH から使う場合は `api: google-generative-ai`、`baseURL: https://opencode.ai/inference/custom/<conn_id>`、
  モデル ID は Console の表示どおりに設定する（ゲートウェイのパスは `/models/<id>:generateContent`）。
  モデル一覧の `GET .../models` はゲートウェイでサポートされないため `list_models` を使う。
  詳細は Mnemon Document「2026-12-08 Gemini Neon の経路切り分けと Console BYOK 接続」。

## Antigravity

CLI: `agy`（`/home/<user>/.local/bin/agy`）、GUI: `/opt/antigravity/antigravity`

### Antigravity への指示の出し方

```bash
agy -p "review the diff in this repo" --output-format text
agy -p "fix the failing test" --model gemini-4-neon-medium   # 既定
agy -p "design the migration" --model gemini-4-neon-high     # 深い推論のみ
agy --mode plan -p "..."
agy models
agy usage
```

- `--print` / `-p` で非対話実行。`--output-format json|stream-json` で機械可読。
- `acp` サブコマンドで Agent Client Protocol の stdio サーバになる。
- ラッパー: `~/.config/opencode/scripts/agy-task.rs "..."`（既定 `--mode plan`、
  編集許可は `AGY_MODE=accept-edits`）
- 判定ルーター（2026-12-06 追加）: `~/.local/bin/agy-judge`（実体: `~/.config/opencode/scripts/agy-judge.rs`）。
  `--profile`（`plan` / `design` → `gemini-4-neon-high`、`review` / `judge` → `claude-sonnet-5-5-high`、
  `security` → `claude-opus-5-5-high`）でモデルを切り替え、`--schema` による JSON Schema 出力強制
  （`judge` 既定の verdict スキーマあり）、`--batch`（1 行 1 プロンプトの NDJSON / `stream-json`）、
  `--effort`、`--mode`、`--timeout`、`--dry-run` に対応する。
- opencode のスラッシュコマンド `/agy <指示>` からも呼べる。

### 5 時間・週次枠を守る

- 枠は「5 時間」と「週次」の二重。`agy usage --json` で残量を取得できる。
- 週次枠の実測（2026-12-08、同一の短いプロンプト 1 回ずつ）: Neon Medium −0.06 pt、
  Neon High −0.06 pt、Orchestrator (Neon) −1.0 pt。Orchestrator は短いタスクでは
  固定オーバーヘッドが支配的で、単独 Neon の約 16 倍を消費した。
- 既定は `gemini-4-neon-medium`。深い推論が要るときだけ `-high`
  （Intelligence Index は medium 55 / high 60、出力トークンは約 1.2 倍、
  xhigh は単純タスクで過剰思考の恐れがあり Google も非推奨）。
- Orchestrator (Neon) は公式には「Neon が計画・Hydrogen が実行」でクォータが
  長持ちするとされるが、短いタスクの実測は上記のとおり不利。
  長い多段タスクで効果を測ってから使う。
- プロジェクト直下に `.antigravityignore` を置く。`agy` 1.5.24 のバイナリに
  文字列があり、機能として存在する。テンプレート:
  `~/.config/opencode/templates/antigravityignore`。
- 軽い確認・定型作業は Hydrogen / Low、通常の作業は Neon / Medium、設計・監査は Neon / High。
- 1 タスク 1 スレッド。長くても 150k トークン前で切り、別件は `/btw`。
- `agy --agent` のカスタムエージェントは消費が重いという報告がある
  （4 倍という数字は未検証）。薄い `AGENTS.md` ＋ Skills でデフォルトを使う。
- `/usage` で残量を見る。`useG1Credits` は通常オフ。
- 回復待ちは Gemini アプリの Task モードへ HANDOFF.md を渡す。
  `gemini-proxy.py relay-dir` で `HANDOFF.md` / `in` / `out` を作り、
  `gemini-proxy.py relay --surface task` でバッチ化する。
- 記事: `29meat_ai` の 2128851836249534940（引用 2128848104590020983）。
- 参考: [Gemini 4 Neon in Google Antigravity](https://antigravity.google/blog/gemini-4-neon-in-google-antigravity/)、
  [Gemini 4 Neon effort levels](https://www.orcarouter.ai/blog/gemini-4-neon-effort-levels)（2026-11 の実測）。
  `.antigravityignore` と `useG1Credits` はローカルで確認済み。

## Google Colab CLI と Colab 上の Antigravity CLI

- 2026-12-02、Google Colab 公式が **Antigravity CLI (`agy`) の全ランタイム同梱**を発表した。
  無料枠を含む全プランで使える。ノートブックのターミナルで `agy` を起動すると、
  同じランタイムのカーネルを読み、セルを追加・編集・実行する。
- モデルは Antigravity 側のアカウント／プランで決まる。無料は **Gemini 4 Hydrogen**、
  Google AI Pro / Ultra は Carbon・Neon・Orchestrator も使える。Colab Pro などの
  Colab プランや GPU の計算資源とは**別枠**。
- 初回はサインインが必要。方法は Google OAuth か「Use a Google Cloud project」（ADC）。
  OAuth はブラウザでの許可が要るため、`colab exec` からは完了できない。
- 初回の利用規約画面では **Interactions のデータ収集同意が初期オン**。業務では外す。
- `~/.gemini` 配下に置いたスキル・ルールはそのランタイム限り。設定の一部は
  アカウントに保存されるが、自作ファイルは Drive か GitHub に置く。
- 2026-12-05 に再実測: Colab ランタイムの `agy` は **1.5.5**（`/usr/local/bin/agy`）。
  未サインインだと `agy models` は
  `Error: Please sign in to view available models.` を返し、`agy -p` は進まない。
  `colab exec` は既定 30 秒無出力で切れるため、長い処理は `--timeout` を渡す。
- **Google AI Pro の特典で Colab の compute unit が付く**（無料トライアル中は対象外）。
  2026-12-05 に `colab --auth=adc usage` で **199.76 units**、usage rate 0.00/hr を確認。
  これは Colab の GPU/TPU 実行にだけ効き、Antigravity のモデル枠や Gemini API の
  クレジットとは別。残量は `colab usage` で見る。
- 無料枠の Colab は SSH シェル・リモートデスクトップ・Web UI 主体の操作を禁止する。
  `agy` は **Colab のノートブック UI のターミナル**で使う。`colab ssh` は
  有効な compute unit がある有料プラン向けで、SSH 鍵も要る。
- OAuth トークンを VM から取り出して他ツールの provider に使うのは Antigravity の
  Additional Terms 違反。Colab の外へ持ち出さない。

```bash
# ローカルから GPU を借りる（Colab CLI。agy の認証とは別）
colab run --gpu T4 train.py
colab new -s gpu --gpu T4
colab exec -s gpu -f script.py
colab stop -s gpu
```

- Colab CLI `0.8.0` は導入済み。スキル: `~/.agents/skills/colab-operator/SKILL.md`。
- 認証は初回にブラウザ OAuth（`colab sessions`）。エージェント主体なら ADC:

  ```bash
  gcloud auth application-default login \
    --scopes=openid,https://www.googleapis.com/auth/cloud-platform,https://www.googleapis.com/auth/userinfo.email,https://www.googleapis.com/auth/colaboratory
  colab --auth=adc sessions
  ```

- GPU は T4 / L4 / G4 / H100 / A100、TPU は v5e1 / v6e1。entitlement に依存する。

### Colab GPU ローカル LLM（`colab-llm`）

- `~/.local/bin/colab-llm`（実体: `~/.config/opencode/scripts/colab-llm.rs`）で、Colab GPU VM 上に Ollama（`127.0.0.1:11434`）を構築し、
  ローカル専用エンドポイント `http://127.0.0.1:11435/v1`（OpenAI 互換・外部非公開）として接続する。
- トランスポート（`--transport auto|ssh|exec`、既定 `auto`）:
  - `ssh`: `~/.ssh/colab_llm_ed25519` と公式 `colab --auth=adc ssh --proxy-mode` による OpenSSH ローカルポートフォワード（`127.0.0.1:11435`）。
    ADC に `colaboratory` スコープが無い等（`HTTP 403`）の場合は、
    上の `gcloud auth application-default login --scopes=...colaboratory` で再認証するか
    `exec` を使用する。
  - `exec`（`auto` での自動フォールバック先）: 公式 `colab --auth=adc exec` 経由でリクエストを中継するローカル専用 HTTP/1.1 ブリッジ（`_bridge`、ngrok 等の外部トンネル不使用）。
- アイドル自動停止（`--idle-stop-min 30`、最終利用から経過で自動 `colab stop`）と送信前秘密値ガード（`exit 3`）を備える。
- 2026-12-07 実測（T4 15,360 MiB / `qwen2.5-coder:7b` / `exec` ブリッジ）: `start` 時に VRAM ウォームアップ（HTTP 200）、
  `colab-llm chat` が 2.99s（`COLAB_LLM_OK`）、`worker-dispatch --profile colab-llm` が 12.33s（`WD_COLAB_OK`）で成功し、
  `colab-llm stop` 後に `Active assignments: 0` を確認済み（残量 199.76 → 199.61 units）。
- `opencode.jsonc` に `colab-llm` プロバイダ（`http://127.0.0.1:11435/v1`）を登録済み。使用後は必ず `colab-llm stop` で VM を解放する。
- 使い終わったら必ず `colab stop -s <name>`。`colab run` は自動で停止する。
- Colab 上の `agy` を CLI から使う場合、**同じランタイムで人間が一度サインインした後**に
  `agy -p "..."` を実行する。認証はランタイムが消えると失われる。
  代替として `colab exec` の IPython `!` 経由:

  ```bash
  echo '!agy --version' | colab --auth=adc exec -s <name>
  ```

- 注意: `agy` の対話 TUI は `colab exec` では動かない。1 回限りの `-p` か、
  人間が Colab のターミナルで使う。

## Gemini プロンプトプロキシ

- `~/.config/opencode/scripts/gemini-proxy.py` が、プロンプトを窓口へ振り分ける。
  `route` で判定だけ、`run` で実行、`relay` で人手リレーのバッチを作る。
- 経路は 4 つ。`api`（Gemini API）、`antigravity`（ローカル `agy -p`）、
  `colab`（Colab の `agy`）、`app`（Gemini アプリ）。
- 判定: 機密 → api、Colab/notebook/GPU → colab、repo/コード/テスト → antigravity、
  最新/調査/比較 → app、それ以外 → api。
- `--profile` は `review` / `research` / `writing` / `plan` / `extract`。
  system instruction として前置する。
- API は `secrets/gemini.key` か `GEMINI_API_KEY`。既定モデルは
  `gemini-3.6-flash` で、429/5xx は `gemini-3.7-flash` → `3.8-flash` →
  `4-hydrogen` へ落ちる。`4-hydrogen` と `3.8-flash` は 503 のことがある。
- Antigravity は `agy -p --output-format json`。実測で 34 秒、入力 22k トークン。
  短文の連発には向かない。`--cwd` で作業ディレクトリを渡せる。
- `relay` は `~/.local/share/gemini-proxy/` にバッチを書き、クリップボードへ
  コピーする。`save <batch> <file|->` で回答を戻す。
- 実行ログは `runs.jsonl` に経路・モデル・時間・トークン・文字数だけを残す。
- オーケストレーター用途は `--profile orchestrator`。Task + Gemini 4 Neon で、
  作業 package・担当 worker・入力・出力・検証方法に分解させる。
- Gemini アプリへ渡す調査・下書きは **Task モード + Gemini 4 Neon** を既定にする。
  `gemini-proxy.py relay --surface task` が、Neon を選んで Task に切り替える前提の
  バッチを作る。通常のチャットは `--surface app` のまま。
- 実測と使い方: `document/deepseek-harness/default-workspace/docs/gemini-prompt-proxy-2026-12-05.md`。

## ZCode

CLI: `zcode`（`zcode-app-cli 4.0.0-51`）

- 導入済み（`zcode-app-cli 4.0.0-51`、runtime `0.18.0`）。
- 2026-12-05: `zcode login zai` 完了。`~/.zcode/v2/credentials.json` に
  `oauth:zai:access_token` と `account-provider:...zai-individual-coding-plan` が入った。
  `~/.zcode/cli/setup-pending` は残るが、トークンが正本。
- 2026-12-05: 無料モデルは実質使えない（既定は coding plan の `GLM-5.4`）。
  無料枠が必要なら opencode の `opencode/deepseek-v4.1-flash-free` を使う。
- **注意**: `~/.zcode/v2/provider_config.json` に Z.AI の API キーが平文で入る（mode 600）。
  2026-12-05 の診断で設定ダンプに表示されたため、Z.AI コンソールでキーをローテーションし、
  設定を更新する。
- `zcode doctor` は設定を読む。モデルアクセス（`-p`）はまだ実測していない。
- `-p` は非対話。`--model` は `provider/model` 形式のみ受け付ける。
- 2026-12-04 時点では `zai/...` 形式を拒否したため、認証後のプロバイダ設定を確認する。

## Qoder

CLI: `qodercli` / `qoder`（`@qoder-ai/qodercli 1.1.105`）

- 導入済み。2026-12-05: `qodercli auth status` は認証済み。
- ただし `inference.remoteChat.stream` は 403 で `qoder.com/pricing` を返す。
  プランまたはクォータの確認が必要。認証と推論可否は別。
- 2026-12-05: **無料モデルは提供されていない**（ユーザー確認）。無料枠が必要なら
  opencode 側の無料モデル（`opencode/*-free`、`aihubmix/*-free`、
  `console-openrouter/*:free`）またはローカル Ollama を使う。
- 2026-12-05: デスクトップ版をインストール済み（`qoder 1:0.6.2`、`/opt/Qoder`、
  `chrome-sandbox` は setuid root）。`--version` は Wayland→X11 フォールバックで起動する。
  無料モデルは提供されないため、推論にはプランが必要。
- 非対話は `-p` / `--print`。

## Hugging Face

CLI: `hf`（`huggingface_hub 2.2.0`）

- 2026-12-05: `hf auth login` の OAuth 認証完了（user=`Rectify9520`、token は
  `~/.cache/huggingface/token`（600）、有効期限 2027-01-03）。
- Inference Providers の OpenAI 互換ルーターは `https://router.huggingface.co/v1`。
  `GET /v1/models` は **200** で 104 モデル（`deepseek-ai/DeepSeek-V4.1-Flash-1017`、
  `openai/gpt-oss-20b`、`Qwen/Qwen3.8-Flash-Next`、`moonshotai/Kimi-K3.1-Pro` など）。
- `POST /v1/chat/completions` は **402**:
  「Purchase pre-paid credits to continue using Inference Providers.
  Alternatively, subscribe to PRO to get monthly included credits.」
  **無料のチャット推論には使えない**。モデル探索・データセット用途に限定する。
- クレジットを購入する場合のみ、opencode の OpenAI 互換プロバイダとして登録する。

## DeepAI

- API は `api-key` ヘッダの独自形式で、OpenAI 互換の chat completions ではない。
- API 利用は DeepAI Pro 以上。画像・動画・編集などが中心。
- DeepAI Code（GUI）は GLM 5.3 Flash や GPT-6 Luna などの高速モデルを無料枠で使える。
  さらに ChatGPT / Claude / Cursor / Grok / OpenCode / Antigravity のアカウントを接続できる。
- インストール済み: `~/.deepai-code/bin/DeepAI-Code.AppImage` ->
  `~/downloads/DeepAI-Code-0.3.58-x86_64.AppImage`（2026-12-06 symlink 更新、GUI、ログイン必要）。
  バンドル CLI ラッパー `~/.deepai-code/bin/deepai` からも起動できる。
  なお `org.deepai.code.desktop` は `NoDisplay=true`（URI ハンドラ専用）のため、
  メニュー表示用に `~/.local/share/applications/deepai-code-launcher.desktop`、
  `PATH` 入口として `~/.local/bin/deepai` と `~/.local/bin/deepai-relay` を配置した（2026-12-07）。
- キー: `~/.config/opencode/deepai.key`（600）、`DEEPAI_API_KEY`。
  2026-12-05 に先頭の UTF-8 BOM を除去して正規化した。
- 2026-12-05: GUI のログイン完了をユーザー確認。無料モデル（GLM 5.3 Flash、
  GPT-6 Luna など）が使えることも確認。CLI からは検証できない。
- API は `api-key` ヘッダの独自形式。`POST https://api.deepai.org/api/text2img` を
  実行すると **402**（`APIs are only available for Pro members in good standing`）。
  API 利用には DeepAI Pro が必要で、無料枠は **DeepAI Code の GUI 内**だけ。
- 画像生成用の補助スクリプトを追加:
  `~/.config/opencode/scripts/deepai-image.rs "<prompt>" [output.jpg]`。
  Pro 未有効時は 402 を検出してヒントを出し、画像を保存しない（fail-closed）。
- 運用方針（2026-12-05 / 12-07 強化）: **無料枠のみ**。API は Pro 必須なので使わず、
  GUI の無料モデルを人が中継する「ミートプロンプトプロキシ」方式にする。
  `~/.config/opencode/scripts/deepai-relay.py`（`~/.local/bin/deepai-relay`）がプロンプトを
  `~/.local/share/deepai-relay/` にバッチ保存し（`--stdin` 対応・送信前秘密値ガードは `exit 3` 遮断）、
  既定（`--copy-mode trigger`）で安全な 1 行トリガー（ファイル編集・外部送信禁止付き）をクリップボードへコピー＋デスクトップ通知して GUI を開く。
  未回答確認・トリガー再生成は `next` / `trigger`、回答回収は `deepai-relay.py save <batch> <file|->` で行う（バックグラウンド自動巡回での無人実行はしない）。
- `deepai-image.rs` は Pro 加入後の画像生成用で、無料運用では使わない。
  402 を検出したら画像を保存せず終了する。
- opencode のチャットプロバイダには登録しない。

## キー設定（AMD / Logfare）

### AMD Radeon Cloud Token Factory

1. `https://developer.amd.com.cn/` にサインインする（コンソールは中国サイト）。
2. コンソールで **Token Factory** を開く。
3. **Your API key** カードの **Show key** / **Copy** で `rc-` から始まるキーを取得する。
4. Base URL は `https://api.tokenlab.amd.com/v1`。コンソールの旧 URL
   `https://developer.amd.com.cn/radeon/api/v1` は使わない。
5. モデルは 10 件。主なものは `DeepSeek-V4.1-Flash`、`DeepSeek-V4-Flash`、
   `Qwen3.8-27B`、`Gemma-4-31B-IT`、`Clef`、`d3` / `d3-flash`、`MiniCPM5-2B`、
   `MiniCPM-V-4.7-1B` / `-35B-A3B`。
6. Token Factory は無料だが、毎分・同時接続・日次ポイント上限がある。上限は北京時間 00:00 にリセット。
   本番利用は不可。
7. 2026-12-05: キーを設定し、`/v1/models` と `chat/completions`（`DeepSeek-V4.1-Flash`）が
   **200**。opencode からも `amd/deepseek-v4.1-flash` で応答を確認。

### Logfare

1. `https://logfare.ai/register` でユーザー名とパスワードを登録する（メール不要、即時発行）。
2. 表示された API キーをコピーする。
3. Base URL は `https://logfare.ai/v1`、モデルは `logfare/auto`。
4. **全リクエストがログされ、PII 除去後に内部評価データへ使われ得る**。機密・個人情報を送らない。
   同意しない場合は `/consent` でオプトアウトする。
5. 2026-12-05: キーを設定し、`GET /v1/models` と `POST /v1/chat/completions` が **200**。
   opencode からも `logfare/auto` で応答を確認。以前の 401 は Discord 連携 / `/migrate`
   待ちだったが、現在は解消している。

### 設定と確認

```bash
~/.config/opencode/scripts/set-provider-keys.rs
~/.config/opencode/scripts/check-providers.rs
```

キーは会話に貼らず、スクリプトのプロンプトへ入力する。

**注意**: キーファイルに末尾の空白や改行が残ると、`Authorization` ヘッダーが壊れて
401 や curl のエラー 43 になる。`check-providers.rs` はキーから空白を除去し、
ヘッダーを一時ファイル経由で渡す。手動で設定した場合は
`tr -d '[:space:]'` で正規化する。

`set-provider-keys.rs` は入力をエコーせず、以下へ書く。

| 対象 | 書き込み先 |
| --- | --- |
| opencode | `secrets/radeon.key` / `secrets/logfare.key` |
| DSH systemd | `~/.config/opencode/dsh.env` |
| DSH headless | `~/.dsh/.env` |

## 既知の注意

- `opencode` の古い `agents.json` には `openrouter/freecoder`、`nvidia/deepseek-ai/deepseek-v4.1-flash`、
  `opencode-go/beam-free` など、opencode 側の一覧に無い ID がコメントとして残っている。
  実際に使う前に `opencode models` で確認する。
- 無料モデルは予告なく 410 / 429 を返す。失敗時は有料の安定モデルへ切り替える。
- サブエージェントのモデルは生成元 `~/.agents/harness/opencode/agents.json` が正本。
  `~/.config/opencode/agents/*.md` を直接編集しない。
