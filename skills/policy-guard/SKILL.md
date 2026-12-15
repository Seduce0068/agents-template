---
name: policy-guard
description: 破壊的操作・force push・秘密の誤コミット・公開リポへの個人情報 push を事前検査する policy-guard を実行する。Use when 高リスクなコマンド、公開リポジトリへの push、コミット前の秘密検査が必要なとき。
---
# policy-guard（決定論ガードレール）

`~/.local/bin/policy-guard`（rust-script、実体: `~/document/deepseek-harness/default-workspace/policy-guard/policy-guard.rs`）を使う。
Lean 4 で形式化したポリシー（`PolicyGuard.lean`）に基づいて可否を判定する。

agy（Antigravity CLI）では `~/.gemini/config/hooks.json` の PreToolUse フックとして `agy-policy-hook` 経由で**自動実行**される。
DSH / opencode では明示的に呼ぶ。

## 使い方

```bash
policy-guard --action <name> [options]
```

- アクション: `commitPush`, `forcePush`, `historyRewrite`, `deploy`, `externalPublish`,
  `destructiveDelete`, `secretExport`, `paidAction`, `mcpAdd`, `mcpReduce`, `readOnly`,
  `prApproveOrMerge`
- 主なオプション: `--repo <path>`、`--public`、`--betterleaks-passed`、`--sanitized-passed`、
  `--author-anonymous`、`--tests-passed`、`--test-files-changed`、`--expectations-intact`、
  `--human-approved`、`--different-harness`、`--executor-harness <name>`、
  `--pr-author-harness <name>`

## いつ使うか

- 公開リポジトリへの commit / push の前（betterleaks とサニタイズの結果を渡す）
- force push、履歴改変、deploy、外部公開、破壊的削除、課金操作の前
- MCP サーバの追加・削減、秘密のエクスポートの前
- `gh pr merge` / `gh pr review --approve` の前（PR を作成したハーネス自身の承認・マージ禁止。
  PR 本文の `Author-Harness:` 行を実行者ハーネスと照合する）

例:

```bash
policy-guard --action commitPush --repo . --public \
  --betterleaks-passed --sanitized-passed --author-anonymous
policy-guard --action forcePush --repo .
# 別ハーネスからの承認・マージのみ許可（同一ハーネス・根拠なしは missing_facts=[differentHarness] で拒否）
policy-guard --action prApproveOrMerge --executor-harness dsh --pr-author-harness gemini
policy-guard --action prApproveOrMerge --different-harness
```

## 注意

- 判定結果（allow / force_ask / deny と missing_facts）に従う。force_ask は人間の承認を得てから実行する。
- 秘密値は引数にもログにも出さない。
- フックは agy では自動適用されるが、DSH / opencode では自動では走らないため、必要な場面で明示的に呼ぶ。
