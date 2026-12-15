---
name: gemini-decision
description: 出力トークン 0 の Gemini Decisions API で二値・選択・採点の判断を低コストで行う。Use when 大量の分類、採点、yes/no 判断を低コストで行いたいとき。
---
# gemini-decision（低トークン判断）

`~/.local/bin/gemini-decision`（ソース: `~/.config/opencode/scripts/gemini-decision.rs`、既定モデル `gemini-decision-1`）を使う。
閉じた質問（yes/no・選択・採点）を送り、較正済みの確率だけを受け取る（出力トークン 0）。

## いつ使うか

- 大量の二値/多値分類、採点、yes/no 判断を安く済ませたい
- 文章を丸ごと生成させず、判断だけ欲しい

## 使い方

```bash
# 共有入力を stdin から、質問を定義
printf '%s' "判定対象の文章" | gemini-decision --stdin --noul "is_japanese=日本語か？"
gemini-decision --input "対象テキスト" --noul "positive=肯定的か？"
gemini-decision --file input.txt --questions-json '{"q1":{"type":"noul","instructions":"..."}}'
gemini-decision ... --dry-run   # 送信前のリクエスト確認
```

- 入力: `--input` / `--file` / `--stdin`
- 質問: `--noul key=instr`（繰り返し可）、`--questions-json '<json|@path>'`（choice / score は JSON で）
- その他: `--model`、`--endpoint`、`--dry-run`、`--no-cache`（キャッシュは `~/.cache/gemini-decision`）

## 注意

- API キーは環境変数等から読む。値は表示しない。
- 大量処理は 1 リクエストに複数質問をまとめ、`--dry-run` で形を確認してから実行する。
- 結果は確率なので、閾値は用途ごとに決めて使う。
