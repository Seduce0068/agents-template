---
type: Reference
title: "マルチハーネス並列着手・worktree 分離・PR/レビュー競合防止ルール"
description: "複数ハーネス（Gemini / DSH / OpenCode / Muse / T3 Code / Antigravity）でタスク・ミートプロンプト・todo・PR・レビューの着手重複とデグレを防ぐ標準運用手順。"
tags:
  - multi-harness
  - concurrency
  - git-worktree
  - cross-harness
  - regression-prevention
generated:
  by: "gemini"
  at: "2026-12-15T12:55:00+09:00"
verified:
  at: "2026-12-15T15:10:00+09:00"
status: "approved"
---

## 目的

複数の AI ハーネスおよび複数セッションが同一リポジトリ・同一タスクへ非同期にアクセスする環境で、
「着手被り」「作業ツリー汚染」「古いベースによるデグレ」「レビュー競合」を防ぐための Phase 1 標準手順を定義する。

## 1. 着手前チェック（必須）

実装・修正・レビュー・ミートプロンプト実行の前に、必ず以下の鮮度・重複チェックを行う。

1. **既存 PR / Issue の確認**:
   `gh pr list --state open --repo <owner>/<repo> --limit 100 --json number,title,updatedAt,labels,isDraft,headRefName`
   および対象 Issue（`gh issue view <n> --repo <owner>/<repo>`）を確認し、
   既に他ハーネスがオープン中（Draft PR 含む）であれば **着手せず終了（No-op）** する。
   マージ済みかどうかは `gh pr list --state merged` 側でも確認する。
2. **Lease 確認・取得（`hub.claim_*` 標準必須手順）とラベル確認**:
   - **Lease 照会・取得**: 書き込み実装・PR レビュー・ミートプロンプト実行の前に、
     MCP または `pc-cli` 経由で `hub.claim_list` を確認し、対象キーが他ハーネスに保持されていれば
     **着手せず終了（No-op）** する。未取得であれば `hub.claim_acquire` で Lease を取得してから着手し、
     長時間作業は `hub.claim_renew` で延長、終了時に必ず `hub.claim_release` で解放する。
   - **標準 `resource_key` 規約**（小文字 ASCII・`/home/...` 等の絶対パス禁止）:
     - 作業ディレクトリ排他: `cwd:<repo-dir-name>`（例: `cwd:pc-bridge-mcp`）
       — `pc.dsh_run_start`（書き込みモード）は開始時に自動で `cwd:<dir>` を取得・衝突拒否し、
       終了時に自動解放するため、ローカル対話セッション側も同キーで取得しておけば相互に衝突を防止できる。
     - PR / Issue / ミートプロンプト排他: `pr:<owner>/<repo>#<num>` / `issue:<owner>/<repo>#<num>` /
       `prompt:<task-id>`（`idempotency_key` 指定で完了済み再実行を自動抑止）。
   - **CLI 実行例**:

   ```bash
   pc-cli call hub.claim_list '{}'
   pc-cli call hub.claim_acquire '{"resource_key":"cwd:pc-bridge-mcp","holder":"opencode:s1","ttl_secs":2700}'
   pc-cli call hub.claim_release '{"resource_key":"cwd:pc-bridge-mcp","holder":"opencode:s1","outcome":"completed"}'
   ```

   - **GitHub ラベル補助**: Issue / PR に `claimed:<harness>` または `reviewing:<harness>` が付いており、
     `updatedAt` が直近（目安 45 分以内）の場合も重複着手しない。
     `<harness>` の正規列挙は既存 CI（`pr-harness-guard`）と同一の
     `dsh` / `agy` / `opencode` / `gemini` / `human` とする。
     ラベル未作成リポジトリでは初回前に `gh label create 'claimed:<harness>' --repo <owner>/<repo>` で作成する。
3. **ベース鮮度の確認**:
   着手前に必ず `git fetch origin` を実行し、最新の既定ブランチ（`origin/master` または `origin/main`）から
   作業を開始する。古いローカルブランチや未同期の作業ツリーをベースにしない。

## 2. ローカル PC の作業ツリー物理分離（1 タスク = 1 `git worktree`）

ローカル PC（DSH 対話/headless・OpenCode・T3 経由・Antigravity）で同一リポジトリを複数ハーネスが触る場合、
作業ツリーの競合を防ぐため以下を遵守する。

- **メイン作業ディレクトリはクリーン維持**: 本体の作業ディレクトリは既定ブランチ（`master` / `main`）の
  読み取り・`git pull --ff-only` 専用とし、複数ハーネスが同時にブランチ切替や編集を行わない。
- **専用 worktree の作成**: 書き込みを伴うタスクは専用 worktree で実行する。
  推奨パスは `~/.local/share/agent-worktrees/<repo>/<task-id>-<harness>/` とする。

```bash
mkdir -p ~/.local/share/agent-worktrees/<repo>
git worktree add -b wip/<task-id>-<harness>-<slug> \
  ~/.local/share/agent-worktrees/<repo>/<task-id>-<harness> origin/master
```

既定ブランチが `main` のリポジトリでは `origin/master` を `origin/main` に置き換える。
worktree の自動作成は、サンドボックス外のホスト側プロセス（Hub 等）が担う前提とする
（`workspace-write` サンドボックス内のセッションからはリポジトリ外パスへ書込できないため）。

- **完了後の回収**: PR マージまたは作業中断後は
  `git worktree remove ~/.local/share/agent-worktrees/<repo>/<task-id>-<harness>` と
  `git worktree prune` で清掃する。作業ツリーが dirty な場合は `--force` の要否を判断してから除去する。

## 3. 先行予約（Draft PR・ラベル）

- **実装タスク**: 着手後、最初の中間成果または空コミットの段階でブランチを Push し、
  **Draft PR**（タイトル先頭に `[WIP]`、本文に `Author-Harness: <harness>` と対象 Issue 番号）を
  先行作成することで、他ハーネスから「着手済み」を即座に可視化する。

  ```bash
  gh pr create --draft --repo <owner>/<repo> \
    --title '[WIP] <task> (#<issue>)' --body 'Author-Harness: <harness>'
  ```

  単一コミットで完了する docs 変更など、予約すべき中間状態が無いタスクは
  Draft 先行作成を省略してよい（その場合も `Author-Harness` は必須）。
- **PR レビュー**: レビュー着手前に `gh pr view <n> --json headRefOid,labels,reviews` で最新の
  `headRefOid`（SHA）と `reviewing:*` ラベルを確認する。着手時は `reviewing:<harness>` を付与し、
  レビュー完了後に外す（ラベルが無ければ §1 の手順で先に作成する）。
- **自己承認禁止の徹底と `Author-Harness` 表記 SSOT**: PR 本文の `Author-Harness` と同一のハーネスは承認・マージを行わない。
  全ハーネスが同一 GitHub アカウントで動作する現行形態では、レビュー主体をアカウントでは
  区別できないため、強制は PR 本文の `Author-Harness` 申告（CI の `repo-hygiene.yml` 内 `pr-harness-guard` で厳格検証）と
  ローカル `policy-guard` / `cross-harness-merge`（エイリアス正規化＋未知値 Fail-Closed）の併用で行う。
  - **正規トークン（小文字固定）**: `dsh` / `agy` / `opencode` / `gemini` / `human` / `bot` / `claude`
  - **禁止事項**: `gemini-task`・`antigravity` 等の別名、バッククォート、箇条書き・太字装飾、
    括弧追記（例: `gemini (VM)`）、複数行の競合記載。モデル名や実行環境は `Author-Model:` / `Author-Env:` へ分離。
  - **CI 集約**: 各リポの軽量衛生ゲートは `Seduce0068/workflows/.github/workflows/repo-hygiene.yml@v1` の再利用を標準とする。必須チェック名がファサード化で変わるゲートは直接呼び出しを維持する。

## 4. `todo.md` と GitHub Issues の役割境界

- **複数ハーネスで共有・並列着手しうるタスク**: 必ず **GitHub Issue**（または PR）を正本とする。
- **`todo.md`**: 人間または単一ローカルセッションの短期メモに限定し、
  複数ハーネスからの並列直接編集による競合・先祖返りを避ける。

## 5. ミートプロンプトの冪等実行ルール

ミートプロンプト（OKF `type: Playbook` 等）を実行する際は、`task_id` / `idempotency_key` と
`## 実行前チェック` に従い、対象 PR のマージ済みや目標状態の達成が確認できた時点で
変更を行わず No-op 終了する（詳細は `references/prompt-structure.md`）。

## 6. デグレ防止の GitHub ゲート基準

アクティブな個人リポジトリでは、以下の Branch Protection 設定を目標基準とする。
ただし現行（2026-12-15 実測）はいずれのリポジトリにも適用されていない。

- `<owner>/agents-template`（public）: Branch Protection 未設定・rulesets なし。
- `<owner>/<private-notes-repo>`（private / free）:
  protection API が 403（public 化か GitHub Pro が必要）となり設定自体が不可能。

適用自体は本ルールのマージとは別の作業として切り出し、plan と可視性を満たしたリポジトリから順に行う。

- `Require branches to be up to date before merging` を有効化（古いベースからのマージを禁止）。
- `Dismiss stale pull request approvals when new commits are pushed` を有効化（古い SHA への Approve を自動失効）。
- 必須ステータスチェックとして各リポジトリの CI コンテキスト（例: `lint`、`betterleaks`、
  `check-author-harness`）を登録し、force push 禁止と admin への適用を含める。
- 履歴の簡潔化とコンフリクト局所化のため Squash merge を基本とする。

## 7. 共有サービスの安全なドレイン再起動フロー

`pc-bridge-mcp.service`・`dsh-web-agentrouter.service`・`cloudflared.service`・`caddy` などの
共有サービスを再起動・バイナリ差し替えする際は、他セッションの実行中ジョブを巻き添え終了
（SIGTERM / 応答欠損）させないよう、以下のドレイン手順を必須とする。

1. **実行中ジョブの事前確認（必須）**:
   再起動前に `pc.dsh_run_status`（`job_id` 省略で全ジョブ一覧）を確認し、
   `running_count == 0` かつ `reserved_slots == 0` であることを確認する。
   `hub.claim_list` が利用可能な場合は、再起動で中断されるアクティブ Lease が無いことも合わせて確認する。
2. **他ジョブ実行中の待機・分離**:
   他セッションのジョブが `running` の間は **再起動を実行せず待機** する。
   コードレビュー・PR マージ・バイナリのビルド（`cargo build --release` 等）までは再起動なしで先行させ、
   サービスの再起動だけ全ジョブ終了後に分離して実施する。
3. **自己巻き添えの禁止**:
   `pc.dsh_run_start` のジョブ内部から `pc-bridge-mcp.service` 自身を同期的に
   `systemctl --user restart` しない（親プロセスが停止して自ジョブが SIGTERM され結果が欠損する）。
   ビルド・配置まで完了させた後、他ジョブ終了確認のうえで対話シェルまたは
   `systemd-run --user` の遅延ワンショット（全ジョブ 0 件を確認してから再起動）で切り替える。
