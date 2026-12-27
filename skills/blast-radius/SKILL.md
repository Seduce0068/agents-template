---
name: blast-radius
description: >-
  Find what a change could break somewhere else before it ships, beyond the
  diff, and prove the one safety fact by running real code instead of writing
  it up. Use when asked about the blast radius of a change, what a diff could
  break, or runtime proof for a risky diff (影響範囲・何が壊れる・blast radius・
  実行証明). Do not use for routine multi-perspective PR reviews (use
  cross-review) or typo/formatting/docs-only diffs.
---

# Blast Radius（変更影響範囲の実証レビュー）

変更が diff の外で何を壊しうるかをマージ前に特定し、**安全性の根拠となる核心事実を文章ではなく実コード実行で証明する**。

呼び出し元の grep 列挙は仕事ではない。grep では見えない壊れ方（暗黙契約・型境界・シリアライズ形式・実行順序・別言語からの読み取り等）を突く。

## 自分の作文を信用しない

もっともらしい影響分析の文章は、真偽に関係なく説得力を持って見えてしまう。作文で終わらせず、**安全性を支える 1〜2 個の核心事実を特定し、コードを実行して証明する**。

### 根拠の強さ（5 段階ラダー）

安全性を支える各事実について、安く到達できる最も深い段階まで進め、**どこで止まったか**を明記する。

1. **主張しただけ** — 単体では無価値。
2. **行を示した** — 実在する `file:line` または依存ライブラリのソースを示した。
3. **経路を追った** — 失敗ケースをステップごとに追い、到達しないことを示した。
4. **実行して証明した** — 実コードを呼ぶテストや小規模な検証コマンドを走らせ、誤っていれば明確に落ちる形で確認した。
5. **実アプリで再現・確認した** — 稼働中のバイナリ／サービスで実際に動かして確認した。

Rust 資産では、対象クレートの単体テスト（`cargo test`）や `rust-script` による最小再現で段階 4 まで落とすのが基本となる。

## 手順

1. **変更の全体を読む**: diff、追加・変更・削除されたシンボル、および diff に直接書かれていない振る舞い変化を把握する。PR とコミット履歴も確認する。
2. **安全性を支える「1つの事実」を特定する**:
   リスクが高そうに見える変更も、多くは単一の事実（例: 期限切れエントリしか消さない）で安全になっている。
   可能性の羅列より、この核心事実の特定と検証に時間を使う。
3. **grep が止まる先を追う**:
   呼び出し先ライブラリのピン留め版・ローカルパッチ、実行タイミング（Drop / 非同期キャンセル / ロック順序 / 再起動時排他）、
   およびシンボル検索から漏れる経路（JSON / YAML / ワイヤ形式・DB・別言語バイナリ・設定・機能フラグ・3 ホップ先）を追う。
4. **リスクを誠実に評価する**:
   発生確率と影響度を具体的に書き、確認済みリスクと問題なし（Cleared）を分離する。
   実在する `file:line` を引用し、検索でヒットしなかった事実も結果として明記する（存在しない呼び出し元や API を推測しない）。
5. **核心事実を実行で証明する**: 実コードを呼ぶテストまたは検証コマンドを実行し、コマンドと出力をそのまま貼る。証明できなかった場合は `unproven` と明記する。
6. **影響範囲が大きい変更は並列検証する**: 変更が広い場合は `cross-review` を併用し、異なる観点・モデルで死角を潰して統合する。

## 出力フォーマット

- **変更内容**: 非自明な振る舞い変化を含めた要約。
- **安全性を支える核心事実**: 事実の記述、到達した段階（1〜5）、実行証明（コマンドと出力）。未証明なら `unproven`。
- **確認されたリスク**: 壊れ方、`file:line`、発生確率・影響度、確認方法（重要項目は実行証明付き）。
- **問題なしと確認済み（Cleared）**: 確認した対象と安全な理由。
- **マージ前に必要な最小テスト**: 実バグを捕まえる最も安いテストまたは再現手順。

公開先へ出す前に秘匿情報や個人パスを除去する。日本語の推敲は利用者が `yomiyasu` を明示指定した場合のみ適用する。

## Eval 記録

- 2026-12-27（`<owner>/agents-template#116` 導入時）:
  `references/skills-policy.md` および `references/harness-codebase-quality.md` の rule / skill eval を
  `<owner>/agents-template`（46 skills 整合・`check-skills` / `check-routes` / `check-gates` 実行証明）で実施し、採用を確認。

## 出典・帰属

Adapted from `cursor/plugins/pstack` (`skills/blast-radius/SKILL.md`, v0.15.51, commit `3f7f415`,
MIT License, Copyright (c) 2026 Lauren Tan). See [LICENSE](LICENSE).
