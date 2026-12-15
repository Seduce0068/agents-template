# スクリプトと Rust の詳細手順

`AGENTS.md` §9・§15 から参照される。スクリプト作成・Rust 実装・userscript 作業の前に読む。

## スクリプト要件

- 仕様変更は事前合意。バグ修正・内部リファクタは対象外。
- 完全なフルスクリプトとして出力し、保存してすぐ実行できる形にする。
- 外部送信・中枢アクセス・破壊的コマンドを出力しない。
- 妥当な場合のみ Rust を使う。Violentmonkey を前提とする。

## userscript の規約

正本 <https://github.com/Seduce0068/userscript.git> の `AGENTS.md`・`README.md`・`tests/` を先に確認する。

- メタデータ検証
- `npm run test:check`
- Firefox MCP による実ブラウザ確認
- `raw/master` 配布

ローカル正本: `~/work/userscript/userscript`。

## Rust

- `unsafe` ブロック・関数・トレイトの使用を禁止。
- 例外は理由・影響・安全性の根拠を文書化しレビュー合意を得る。
- CI で `-D clippy::undocumented_unsafe_blocks` を必須化する。
- 定置・ワンライナー・パイプ処理は `rust-script`、プロジェクト内脚本は `cargo-run`。
- 禁止: `cargo install cargo-script`（非メンテ）。公式 `cargo script` は安定化後に段階移行。

## std のみの指針

外部クレートを使わない場合の実装パターン（`tools/ai-env` で実証済み）。

| 必要機能 | std の手段 | 注意 |
| --- | --- | --- |
| JSON | 手書きの再帰下降パーサ | エスケープ（`\uXXXX`）と末尾データを検証する |
| サブプロセス | `Command` + スレッドでパイプ排出 | `output()` はタイムアウトなし。`try_wait` でポーリング |
| ローカル時刻 | `date` コマンド + UTC フォールバック | `unsafe` 禁止下では FFI 不可 |
| ホーム | `env::var_os("HOME")` | 未設定は明示エラー |
| ソート | `BTreeSet` / `BTreeMap` | 決定論的な出力になる |
