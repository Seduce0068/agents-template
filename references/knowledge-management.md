---
type: Reference
title: "ナレッジ管理は Markdown を正とし、2 系統正本と失敗知見の記録基準で運用する"
description: "Markdown + git を正本とし、Tier 0（Public 雑談リポ）と Tier 1（Private agent-hub/memory）の 2 系統運用、および再現性ある失敗知見の記録基準を定める"
tags:
  - knowledge
  - obsidian
  - gemini-notebook
  - workflow
  - failure-learning
generated:
  by: opencode
  at: "2026-12-04T23:10:00+09:00"
status: draft
---

## 出典

- ベク (@beku_AI) の投稿
  （<https://x.com/beku_AI/status/2128773552266744096>）
- 今野健介「ObsidianとGemini Notebook、どっちを使う？天才の使い分け」
- Gemini Notebook 公式（<https://notebook.google/>、旧 NotebookLM）
- Google Workspace Updates「Transform your notes and research into dynamic
  tools with Gemini Notebook」（2026-11-18）

## 結論

**正本は Markdown + git（Tier 0 Public と Tier 1 Private の 2 系統）。Obsidian は任意のクライアント、
Gemini Notebook は一時的な調査ワークスペースとして使う。**

- Obsidian を正本にしない。`.obsidian/` の設定・プラグイン・キャッシュが
  リポジトリを汚し、環境ごとに挙動が変わる（2026-12 時点で Vault 自体も未導入）。
- Gemini Notebook を正本にしない。ソースは notebook 内に閉じ、恒久的な
  リンク・版管理・差分レビューの対象にならない。
- Gemini Notebook の出力は、根拠を確認して Markdown へ移す。移した時点で
  git の履歴とレビューの対象になる。

## 比較

| 観点 | Markdown + git | Obsidian | Gemini Notebook |
| --- | --- | --- | --- |
| 正本性 | 高い（差分・履歴） | 高い（ローカルファイル） | 低い（notebook 内） |
| 可搬性 | 高い | 高い（Markdown） | 低い（Google 依存） |
| AI  grounding | 自前で組む | プラグイン次第 | 強い（出典付き回答） |
| 引用 | 自分で書く | 自分で書く | 自動で付く |
| 音声・動画・サイト化 | 不可 | プラグイン次第 | 可能 |
| 秘密情報 | ローカルで制御 | ローカルで制御 | クラウドへ送信 |
| 自動化 | git / CI / CLI | プラグイン依存 | API は限定的 |
| 長期の保守 | 容易 | プラグイン更新に依存 | サービス仕様に依存 |

## 使い分け

### Markdown + git を使う

- 残す結論、設計、ADR、Runbook、法務メモ、再現性のある失敗知見。
- レビューと差分が必要なもの。
- 外部へ出したくない実機固有の運用手順（Private の `agent-hub/memory/`）。

### Obsidian を使う

- Markdown リポジトリを**読む・繋ぐ**ためのクライアント。
- グラフ、バックリンク、デイリーノート、Canvas を補助的に使う。
- 使う場合も `.obsidian/workspace*.json` は共有しない。
- プラグインは最小限にし、正本の変換はしない。

### Gemini Notebook を使う

- 数十件の PDF・Web・議事録をまとめて読み、出典付きで質問する。
- 音声 Overview、学習ガイド、インタラクティブなサイト化。
- 一時的な調査。結論は Markdown へ書き戻す。
- 機密・要配慮個人情報は入れない。

## ワークフロー

1. **収集**: 原本 URL・PDF・議事録を集める。
2. **調査**: Gemini Notebook に投入し、出典付きで質問する。
3. **検証**: 引用元を原典で確認する。Notebook の要約だけを信じない。
4. **執筆**: `type: Note` / `Report` の Markdown に、結論・根拠・
   未確認事項を分けて書く。
5. **記録**: `resource` キーか `参照` セクションに原典 URL を残す。
6. **レビュー**: markdownlint、リンク切れ、出典の再確認。
7. **コミット**: 1 論理変更 1 コミット。`log.md` に 1 行。

## アンチパターン

- Notebook の回答をそのまま正本にする。
- Obsidian のプラグイン設定をリポジトリへコミットする。
- Notebook に機密情報を入れて、あとで消す。
- 出典を確認せず、引用だけをコピーする。
- 同じ長文を Obsidian、Notebook、memory MCP、各ハーネス固有メモリ、todo に重複させる。

## この環境へのマッピング（2 系統正本・2026-12-13 確定）

| 区分・用途 | 置き場（正本） | 検索・参照経路 | 秘密・公開制約 |
| --- | --- | --- | --- |
| **Tier 0（Public・汎用知見）** | `Policy_discussion_casualconversation/notes/`（設計判断は `adr/`） | 全ハーネス＋GitHub | 実ドメイン・プライベート IP・`/home/` パス・秘密・PII 禁止 |
| **Tier 1（Private・実機運用ランブック）** | `agent-hub/memory/` | 全ハーネス（`hub.memory_search` 直結） | 秘密トークン値・Tier 2 PII 禁止 |
| **補助索引（L0 キャッシュ）** | `memory` MCP / 各ハーネス固有メモリ | 起動時の自動参照 | 短い行動ルールと上記正本へのポインタのみ |
| 法令の改正履歴 | `work/houritsu` + `policy-law` スキル | ローカル | — |
| 過去セッションの recall | `~/.config/opencode/scripts/session-search.py` | ローカル FTS5 | 外部送信禁止 |
| 一時的な調査 | Gemini Notebook（クラウド） | ブラウザ | 機密・要配慮個人情報不可 |

## 失敗知見の記録基準

成功手順だけでなく、再発防止や設計判断に効く**実のある失敗知見**も上記 2 系統の正本へ積極的に蓄積する。
長文の試行錯誤ログは残さず、**`事象 → 根本原因 → 回避策・判断`** の 3 点に圧縮して記録する。

- **残す失敗（実のある知見）**:
  - 再現する仕様・プラットフォーム制約（例: Android VPN 枠の競合）。
  - 安全分類器・CI・lint・フックの踏みがちなトリガーと回避手順。
  - 車輪の再発明や不採用とした設計案の判断理由。
  - 根本原因まで特定できたサービス障害・設定不具合の復旧手順。
- **残さない失敗（ノイズ）**:
  - 単発のタイポや一時的なネットワーク瞬断。
  - 根本原因が未確定な試行錯誤ログ。
- **格納先の振り分け**:
  - 汎用的な設計・運用アンチパターンは Tier 0（`Policy_discussion_casualconversation/notes/` または `adr/`）。
  - 実機・ローカル環境固有の障害・罠は Tier 1（`agent-hub/memory/`）。

## 注意

- Gemini Notebook のソース数・プラン・対応機能は変わる。利用前に公式で確認する。
- Notebook の引用は、原典の該当箇所まで戻って確認する。
- クラウドへ送った時点で、削除しても完全消去を保証できない前提で扱う。
- Obsidian を使う場合も、正本はあくまで Markdown ファイル群とする。
