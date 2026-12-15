---
type: Reference
title: "Lean 4 定理証明ガードレール（業務ルール・方針の機械的検証）"
description: "事実グラフ・最終状態命題・不足事実逆算・#print axioms によるズル防止と policy-guard の運用"
tags:
  - lean4
  - formal-verification
  - guardrails
  - policy-guard
generated:
  by: agy
  at: "2026-12-06T21:35:00+09:00"
status: draft
---

## 出典

- freee Developers Hub「[Lean の定理証明ガードレールで AI エージェントに業務ルールを守らせる](https://developers.freee.co.jp/entry/lean-formal-verification-ai-agent-guardrails)」
  （freee 技術の日 2026 ポスター発表に背景・具体例を追記、記事内数値は `2026-11-03` 時点）。
- X 投稿（[kokeshiM0chi, 2026-12-04](https://x.com/kokeshiM0chi/status/2128919302103584899)
  ※参照ポインタ。本ファイル作成時は本文未取得のため、詳細解説は上記一次記事およびローカル実装に基づく）。

## なぜ定理証明ガードレールが必要か

- 業務ルールや運用方針が増えると、AI エージェントは悪意なく条件の読み落とし・取り違えを起こす。
- 一次記事が引く τ-bench 小売ドメイン（`gpt-4o`）では、1回成功率 `pass^1` が約 61% なのに対し、
  8回連続成功率 `pass^8` は約 25% まで低下する。プロンプトへの追記だけでは再現性を担保できない。
- 同記事の実験（τ²-bench 金融ドメイン 97 タスクのうち開発用 74 タスク、2026-11-03 時点、評価用 23 タスクは未評価）では、
  公式採点満点かつ証明完了が 45 タスク、仕様書と模範解答のずれが 29 タスク（うち補足版で満点 23 タスク、作業中 6 タスク）確認された。
  形式化により「文書が答えを一つに決めていない箇所」も機械的に炙り出せる。
- 「AI が正しく動くことを期待する」のではなく、**「規則から導けない変更・書き込み・高リスク操作はそもそも実行させない」**構造を作る。

## 設計原則

### 1. 事実グラフと最終状態命題（手順を書かない）

- **事実グラフ（Fact Graph）**: 会話やツール実行で確定した事実を述語で結んだ状態集合。
  1つの事実グラフに蓄積するため、途中の目的変更や複数依頼の追加があっても、確認済み事実（本人確認やスキャン結果など）を再利用できる。
- **最終状態命題（Final-State Proposition）**: 判定条件は「この会話・作業の事実は目的／安全要件を満たしている」という
  **最終状態だけ**を宣言し、途中の命令型手続き（「まず A を呼び、次に B を呼ぶ」）を書かない。
- 手順を命題に混ぜないことで、条件変更や目的差し替え時の巻き戻し設計が不要になる。

### 2. 不足事実の逆算

- 業務ルール・運用方針の module が定義する型に対して定理・評価関数をコンパイルすると、
  現在の事実状態から命題を真にするのに**足りない事実のリスト（`missingFacts`）**だけを逆算できる。
- エージェントは全文書や全手順を読み直す必要がなく、返された不足事実の解消（必要な確認・検査・承認取得）だけに集中できる。
  公理／規則から導けない操作はコンパイル・評価時点で弾かれるため、手戻りも減る。

### 3. 決定論と局所 LLM オラクルの分離

- 自然言語で書かれた規約や判断には、決定論で扱える規則と扱えない判断が混在する。
  丸ごと捨てるのではなく、**「判断の中身は局所 LLM オラクル、判断が行われたことと手順の保証は決定論」**に分解する。
- 本環境では、設計・監査・機械判定の質が問われる局所判断を `~/.local/bin/agy-judge`（詳細は
  [qa-judgment-delegation.md](qa-judgment-delegation.md)）へ逃がし、
  最終的な実行可否ゲートを Lean 4 の決定論的ガードレールで閉じる。

### 4. `#print axioms` によるズル防止

- AI に Lean コードや証明を書かせる場合、**`sorry`（未証明）** や**勝手な `axiom` 追加**によるすり抜けが起き得る。
- 対策として次の2点を機械検証ゲートにする。
  1. 仕様側が提供する module の型を入出力に強制し、別定義や緩い型への逃避を防ぐ。
  2. `#print axioms <定理名>` を実行し、`sorryAx` や意図しない独自 `axiom` が依存に含まれないことを検査する。

### 5. ハーネス計測による決定論的事実（自己申告を信じない）

- LLM の「Betterleaks を通した」「サニタイズした」「テストを弱めていない」という**自己申告を事実として信用しない**。
- ガードレールへ渡す `Facts` は、Rust ハーネスラッパーやスクリプトが実際のコマンド（`betterleaks`・`git diff`・テスト実行結果）を
  直接起動・計測して組み立てる（[verification-integrity.md](verification-integrity.md) と連動）。

## アンチパターン

- **読み取り専用ツールまでラップしない**: 副作用や状態変更のない `readOnly` 操作まで重い証明・承認ゲートで包むと、
  遅延と複雑性だけが増す。ガードレールは書き込み・公開・削除・課金・権限拡張などの境界に絞る。
- **Mathlib 依存で肥大化させない**: ポリシー判定や業務状態検査に `Mathlib` を持ち込むと、
  ビルド時間・ディスク容量・起動コストが跳ね上がる。Lean 4 標準ライブラリ（`std` / `Init`）のみで構成し、
  ネイティブバイナリでミリ秒単位に抑える。
- **性質をコードに合わせて弱めない**: ガードレールが落ちたときに、制約やテスト期待値を緩めて通さない
  （[verification-integrity.md](verification-integrity.md)）。

## ローカル運用（`policy-guard`）

本環境では、`~/document/deepseek-harness/default-workspace/policy-guard` に純 Lean 4（Mathlib なし）＋ Rust ラッパーを配置し、
`~/.local/bin/policy-guard` として利用する。

### 構成要素

| コンポーネント | 役割 |
| --- | --- |
| `PolicyGuard.lean` | `Action`（12種）、`Facts`（9個の `Bool`）、`missingFacts`、`allowed`、8つの安全性定理を定義 |
| `CheckAxioms.lean` | 8定理すべてに `#print axioms` を実行し、`sorryAx`・独自 `axiom` がゼロであることを機械確認 |
| `Main.lean` / `policy-guard-lean` | `lake build` で生成するネイティブバイナリ。JSON `{"allowed":...,"missing_facts":[...]}` と終了コード `0`/`1` を出力 |
| `policy-guard.rs`（`~/.local/bin/policy-guard`） | `--repo` に対して `betterleaks` や `git diff` 検査を決定論実行し、`policy-guard-lean` へ渡す std のみの Rust ラッパー |

### 主なアクション境界と使い方

- **低摩擦で通す境界**: 非公開リポでテスト期待値変更もない通常 `commitPush`、`readOnly`、`mcpReduce` は人手承認なしで許可（exit `0`）。
- **機械衛生を要求する境界**: `--public` な `commitPush` は `betterleaksPassed` / `sanitizedPassed` / `authorAnonymous` を必須とし、
  `testFilesChanged` 時は `expectationsIntact` を必須とする。
- **人間承認（`--human-approved`）を必須とする境界**: `forcePush` / `historyRewrite` / `externalPublish` /
  `destructiveDelete` / `secretExport` / `paidAction` / `mcpAdd`、および `deploy`（加えて `testsPassed` / `betterleaksPassed`）。
- **別ハーネス必須の境界**: `prApproveOrMerge` は `differentHarness` を必須とする。
  `--different-harness` の明示表明、または `--executor-harness` / `--pr-author-harness` の両指定時に
  正規化比較（`agy`=`antigravity`、`dsh`=`deepseek-harness` 等）で異なる場合のみ許可する。
  両指定時はその比較が明示表明より優先し、片方欠落・空白は不同とみなさない（fail-closed）。

```bash
# 公理チェック（sorryAx や余分な axiom がないこと）
lake env lean CheckAxioms.lean

# 公開リポジトリでの commitPush 判定例（不足事実がある場合は exit 1 で missing_facts を返す）
~/.local/bin/policy-guard --action commitPush --repo . --public --author-anonymous
```

- **同一文字列内でのリポジトリ作成と `git commit` の同居**:
  PreToolUse フックは実行前に静的評価するため、同じ bash 文字列内の
  `mkdir` / `git init` で作られる予定のリポジトリは不存在パスとして評価され、
  work tree 確認に失敗して `force_ask` になる
  （2026-12-15 再現確認済み。作成+commit 同一文字列で
  `[policy-guard/Lean4] git work tree を確認できません` が再現する）。
  回避は、リポジトリ作成と初回 commit を別々の呼び出しに分けること。
  フック側の改善案として、拒否理由への repo パスと理由区分
  （不存在 / 非work-tree / cwd空）の埋め込み、アダプタ側の cwd 欠落時の
  フォールバック明示化（空文字転送とプロセス現在地依存の排除）がある。
- **リダイレクトの削除対象誤判定（2026-12-15 修正済み）**:
  `rm -rf /tmp/x 2>/dev/null` の `2>/dev/null` を削除対象と誤認し、
  復元不能として `force_ask` になる事象を再現・修正した。
  修正後はリダイレクト演算子とオペランドを対象から除外し、
  拒否理由に対象パス（復元不能と判定したもの）を含める。
  旧バイナリは `/tmp/agy-policy-hook.bak-*` へ退避した。
- **`git -C ~/...` のチルダ未展開と `GIT_*` 環境変数の継承（2026-12-15 修正済み）**:
  フックの静的評価は `~` を展開しないため `git -C ~/.agents` が存在しないパスとして
  評価され `force_ask` になった（再現確認済み）。`resolve_repo_path` でチルダを
  展開するよう修正した。あわせて親プロセスから `GIT_DIR` 等が継承されると
  rev-parse が誤ったリポジトリを見て fail-closed になるため、フックのgit・
  betterleaks子プロセスでは `GIT_*` を除去するようにした。回避は `-C` に絶対パスを使うこと。

### Antigravity `PreToolUse` フックによる自動強制

Antigravity では `~/.gemini/config/hooks.json` から `agy-policy-hook`（`agy-policy-hook.rs` を
std のみでネイティブビルドし `~/.local/bin/agy-policy-hook` へ配置）を `run_command` 実行前に
自動起動し、`policy-guard-lean` と連携させている。

- **自動検査する 6 境界**:
  1. `forcePush`（`git push -f` / `--force` / `--force-with-lease` / `+ref`）→ `force_ask`
  2. `historyRewrite`（`git reset --hard` / `filter-repo` / `filter-branch` / `rebase -i` / `tag -f`）→ `force_ask`
  3. `destructiveDelete`（`/tmp/` 配下以外に及ぶ `rm -r` / `-rf`）→ `force_ask`
  4. `externalPublish`（`cargo publish` / `npm publish`（`--dry-run` 除く） /
     `twine upload` / `gh repo create --public` 等）→ `force_ask`
  5. `git commit` 時のステージ差分に対する `betterleaks` スキャン → 検出時 `deny`
  6. 公開リポへの非 force `git push` 追加行の `/home/<user>` パス検査 → 混入時 `force_ask`
- 上記に該当しない通常コマンドは数ミリ秒で `{"decision":"allow"}` を返す。

## 関連

- [qa-judgment-delegation.md](qa-judgment-delegation.md) — `agy-judge` による判断委任と自律境界
- [verification-integrity.md](verification-integrity.md) — 検証の期待値書き換え防止
- [secrets.md](secrets.md) / [public-sanitization.md](public-sanitization.md) — 公開前・コミット前ゲート
