---
type: Reference
title: "ADR scaffold（テンプレート・命名・運用）"
description: "意思決定記録を最小の型で残すためのテンプレートと運用ルール"
tags:
  - adr
  - document-format
  - template
generated:
  by: opencode
  at: "2026-12-04T22:20:00+09:00"
status: approved
---

## 使い方

- 対象リポジトリに `adr/` が無ければ作る。ファイル名は `adr/ADR-001-<slug>.md`。
- 連番は既存の最大 +1。欠番は再利用しない。
- 1 決定 1 ファイル。決定を変えるときは既存を `deprecated` にし、
  旧側 `superseded_by` と新側 `supersedes` の双方向リンクを張る。
- 本文は `##` から始める（H1 は frontmatter の `title`）。
- 既存の置き場（`docs/decisions/` 等）があるリポジトリではそちらを優先する。
- 決定を伴わない調査は ADR ではなく Report / Note に置く。
- 公開リポジトリでは author を `dsh-agent` に匿名化してコミットする。

## 状態の対応

| OKF `status` | ADR の意味 |
| --- | --- |
| `draft` | 提案中（proposed） |
| `review` | レビュー中 |
| `approved` | 採用（accepted） |
| `deprecated` | 却下・置換済み（理由を本文に残す） |

置換された場合は旧 ADR に `superseded_by: adr/ADR-00X-....md`、
新 ADR に `supersedes: adr/ADR-00Y-....md` を双方向で追記する。

## テンプレート

```markdown
---
type: ADR
title: "ADR-001: <決定の要約>"
description: "<1 文の要約>"
tags:
  - adr
  - <topic>
generated:
  by: opencode
  at: "2026-12-04T22:20:00+09:00"
status: draft
---

## Context

- 決定が必要になった事実と制約。
- 推測と確認済みの事実を分けて書く。
- 関連する issue / 障害 / 監査 ID があれば示す。

## Decision

- 採用した案を 1 文で書く。
- 設定値、API 契約、所有者、期限など、後から検証できる形で書く。

## Alternatives

- 検討した案を最低 1 つ。
- 不採用理由を、コスト・リスク・制約で書く。

## Consequences

- 良い影響。
- 悪い影響・運用コスト・移行手順・戻し方。
- 監視・アラート・テストへの影響。

## Revisit Triggers

- 決定の前提が崩れたときに再評価する条件。
- 例: ランナー既定 OS 変更、依存ツールのプリインストール化、クオータ・料金体系変更。

## Verification

- 決定が守られていることを確認するコマンドやレビュー観点。
- 例: `cargo test -p <crate>`、設定値の grep、CI ゲート名。

## References

- 一次情報の URL。
- 関連ファイルへの相対リンク。
```

## 自動想起トリガー（いつ ADR を書く／更新するか）

次のいずれかに該当する PR・作業では、`adr/`（または既存の `docs/decisions/`）に
ADR を新規作成するか、既存 ADR を `deprecated` + `superseded_by`（新側に `supersedes`）で更新する。

- ランナー・ツールチェーン・主要依存のバージョン方針を変更するとき。
- CI ガードレールや承認ゲートを追加・緩和・撤廃するとき。
- 認証・公開境界・サニタイズ方針・データ保存形式を変更するとき。
- 過去の決定やデフォルト方針を覆すとき（「前はこう決めたが状況が変わった」）。
- 複数案を比較してトレードオフ付きの採用・不採用を決めたとき。

軽微なバグ修正や決定を伴わない作業では不要（PR 本文で不要理由を 1 行記載する）。

## 記入ルール

- `Context` には「なぜ今決めるのか」を書く。背景の説明だけで終わらせない。
- `Decision` は選択肢の説明ではなく、選んだ 1 案を断定形で書く。
- `Consequences` は良い面だけにしない。保守・コスト・セキュリティの負担を必ず書く。
- `Revisit Triggers` には「いつ見直すか」を観測可能な条件で書く。判断変更時の起点にする。
- `Verification` が書けない決定は、まだ決定ではない。観測可能な形に落とす。
- 日時は RFC 3339（オフセット必須）。`generated.at` を省略しない。
- 秘密情報・実アカウント・内部ホスト名を書かない。

## 索引

- `adr/index.md` を作る場合、タイトル・状態・1 行要約を列挙する。
- 索引はフロントマターを持たず、単一 `#` から始める（予約ファイル扱い）。
- 生成が面倒なら `ls adr/` と `grep -h '^title:' adr/*.md` で代替してよい。
