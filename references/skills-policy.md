---
type: Reference
title: "スキル運用とゴール上限"
description: "スキルの自動選択、オーケストレーション既定、max_goal_rounds の扱い、スキル一覧"
tags:
  - skills
  - goal
  - orchestration
---

## 運用原則

- 作業開始時に提示済みスキルを確認し、タスクに合致するものは正確なIDを指定して `skill` ツールで読み込む。
- ユーザーが `@skill-id` を指定した場合やIDを明示した場合は、提示一覧に無くてもID指定で読み込む。
- スキル本文とプロジェクト固有の `AGENTS.md`・`GEMINI.md`・ユーザー指示が矛盾する場合は、プロジェクト固有の指示とユーザー指示を優先する。
- 読み込み済みスキルを同一作業内で再読込しない。補助ファイルはスキルの指示がある場合のみ読む。
- スキルは手順・基準の標準化に使い、compile/lint/test 等の決定論的検証の代替にしない。標準検証ループを省略しない。
- スキルや常設ルールを追加・変更する前に、[harness-codebase-quality.md](harness-codebase-quality.md) の
  「rule / skill eval」を 1 repo で実行し、採用可否を記録する。
- スキルが外部送信・公開・課金・破壊的操作を行う場合は事前にユーザー確認を得る。読み取り・ローカル編集は確認不要。
- スキルの追加・変更・削除は、ユーザーの承認を得てから行う。
- スキルの正本は `~/.agents/skills`。ハーネス固有の追加探索パスは各ハーネスの設定に従う。同名スキルの重複を作らない。

## オーケストレーション既定（自動スキル利用）

- スキルはエージェントが `name` と `description` を見て自動で選ぶ。人間が個別に呼び出すことを前提にしない。
- 複数のスキルが関係する依頼では、ワーカー（サブエージェント）の既定として
  `swarm-unlimited` を起動し、ゴールを立ててから必要なスキルを順に適用する。
  DSH 以外（opencode）は `swarm-opencode` を使う。`swarm-limited` は
  ユーザーがコスト・同時数を明示的に抑えたい場合だけ使う。
- エラーや問題が発生し、多少の実験・対策・対処を繰り返しても解消が難しい場合は、`swarm-research`（スワームリサーチ）の使用を検討する。
- タスクが終わったら「ゴール運用」に従い、次の作業を自律的に探して続ける。
  コンテキスト圧縮は自動で挟まるため、圧縮を避ける目的でユーザーの「続き」を待たない。
  完了記録を残して即次タスクへ進む（2026-11-28 の誤用の再発防止）。
- 全スキルを常時適用しない。progressive disclosure を保ち、スキル間の指示衝突を避けるため、そのタスクに必要なスキルだけを起動する。
- 使い漏れを減らすため、`description` に「Use when ...」形の起動トリガーを維持し、定期的に監査する。監査結果は `passkey-gateway/docs/` に残す。

## ゴールのラウンド上限（DSH）

- ゴールのラウンド上限（`max_goal_rounds` / `maxGoalRounds`）の既定値は 5000 とする。
  deployment の `defaultMaxGoalRounds` が 5000 に設定されているため、エージェントはこれを既定として扱う。
- `create_goal` では `max_goal_rounds` を**明示しない**。既定値 5000 を使うデプロイ設定に委ねる（明示値はデフォルトを上書きするため）。
  ユーザーが明示的に数値を求めた場合のみ例外。
- `update_goal` の `edit` でも `max_goal_rounds` を変更しない。ユーザーが明示的に「ラウンド上限を N に変更して」と求めた場合のみ例外とする。
- 明示値は deployment デフォルトを上書きするため、エージェントが自主的に小さい値（例: 30）を指定すると、意図せず早期に上限へ達して自動継続が止まる。
- このルールは `swarm-*` スキルに限らず、すべてのセッション・すべてのスキルで守る。
- R1〜R6 はスキル内のプロトコル上のラウンドであり、`max_goal_rounds`（ゴールの自動継続ラウンド数）と 1:1 で対応しない。
- `update_goal` の `complete` / `blocked` は、直接の人間ターンまたは `<goal_complete>` ラウンドでのみ実行できる。成果物確定後は次の goal_round を待って complete
  する（途中の自動ラウンドでは拒否される）。
- swarm 連続実行（`swarm-*` と「任せる／繰り返せ」の指示）では、**次のゴールを `create_goal` で先に作成してから**現在のゴールを `complete` する。完了後に作ろうとすると
  `<goal_complete>` で実行が終了し、ループが止まる（2026-11-28 の実例）。
- 未実行の作業（バックログ補充、次イテレーションの探索、レビュー指摘の反映など）が残っている間は complete しない。イテレーション単位の区切りは objective
  に明記し、ゴール全体の完了条件と混同しない（同日、ループが意図せず停止した原因）。

## キーワードの認知状況（2026-11-27 のレビューで確認）

- **RAG**: `ai-selection` スキル（モデル・RAG・エージェントFW の選定）、`ragcore` 実運用手順（[rag-usage.md](rag-usage.md)）、および検証ループの rag-poc 失敗例（[verification.md](verification.md)）に記載がある。
- **jev**: DSH 同梱 `@earendil-works/pi-ai` のビルトイン classifier モデル（`typesafe/jev-latest` 等）。ユーザーの `~/.config/opencode`
  設定には記載がなく、毎ターンの固定プロンプトには含まれない。
- **lean**: Lean 4 定理証明ガードレール `policy-guard`（[lean-guardrails.md](lean-guardrails.md)）および
  Antigravity `PreToolUse` フック（`~/.local/bin/agy-policy-hook`）として実運用している
  （`loop` スキル等の一般英語表現 "lean" とは別）。

## スキル一覧（抜粋）

| スキル | 用途 | 適用の目安 |
| --- | --- | --- |
| `review-flow` | PR作成からマージまでの工程管理 | レビュー標準化 |
| `cross-review` | セキュリティ・設計・運用の並列レビュー | 重大変更・PR前 |
| `test-spec` | テスト仕様・コード・エビデンスの標準化 | テスト設計時 |
| `doc-create` | 仕様書・設計書・ADR/RFC/Runbook の生成 | 文書生成時 |
| `tech-selection` | 技術・ライブラリ・サービスの選定 | 選定と決定記録 |
| `ai-selection` | AI/LLM・モデル・基盤・RAG の選定 | AI技術選定 |
| `okf` | OKFメタデータの生成・検証 | 文書メタデータ |
| `typst` | Typst文書・スライド・レポートの組版 | 組版が必要な場合 |
| `userscript-validator` | Userscriptの構文・メタデータ検証 | スクリプト検証時 |
| `policy-law` | 法令・規制・ポリシーの調査と遵守評価 | 調査・起草時 |
| `gemini-doc` | 日本語長文ドキュメントの作成・構成・推敲 | 長文文書の生成時 |
| `yomiyasu` | AI生成日本語の推敲 | 日本語の文章を書いたり直したりするとき（明示依頼時） |

全一覧は `~/.agents/skills/` 配下を参照する。

## skills CLI（vercel-labs/skills）

スキルの導入・更新は `npx skills`（`skills` npm パッケージ、MIT）を使う。正本は `~/.agents/skills`。

- 導入（グローバル・正本パスへ）:
  `npx skills add <owner/repo> --skill <name> -a universal -g`
  - `universal`（または `codex`）の global パスが `~/.agents/skills` と一致する。
- **使わない指定**:
  - `-a opencode` は `~/.config/opencode/skills/`（廃止パス）へ入るため使わない。
  - `-a antigravity` は `~/.gemini/config/skills/` へ**コピー**するため使わない（symlink と二重化する）。
- 配布: 導入後に `rust-script ~/.agents/bin/link-skills.rs` を実行し、Antigravity へ symlink を張る。
- 更新・確認: `npx skills check` / `npx skills update` / `npx skills list`
- 版管理: `~/.agents/.skill-lock.json` をコミット対象にする。
- 供給網: 第三者の `SKILL.md` は**中身を読んでから**導入する。一括導入はしない。
- 必要環境: Node.js 22.20 以上。
