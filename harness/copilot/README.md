# GitHub Copilot Enterprise ハーネス設定テンプレート

このディレクトリは、GitHub Copilot Enterprise（および VS Code / JetBrains IDEs / Eclipse /
Visual Studio 混在環境）向けの最小設定テンプレートを収めます。
本リポジトリ内では二重注入を避けるため、生成物を `.github/copilot-instructions.md` ではなく
`harness/copilot/copilot-instructions.md` に配置しています。

## 収録ファイル

| ファイル | 役割 | 展開先（利用企業側） |
| --- | --- | --- |
| `overlay.md` | Copilot 固有の薄い差分（正本） | リポジトリ内保持 |
| `copilot-instructions.md` | `bin/build-copilot.rs` の既定生成物 | 対象リポの `.github/copilot-instructions.md` |
| `managed-settings.example.json` | 最小セキュアな Enterprise managed settings 雛形（Pure JSON） | `.github-private/copilot/managed-settings.json` |
| `org-rulesets.example.json` | Organization ruleset の fail-closed 雛形 | GitHub Organization Rulesets |
| `org-mcp-policy.example.json` | Organization MCP ポリシーの宣言的マニフェスト雛形 | 組織ガバナンス管理リポジトリ |

## 展開手順

### 1. `.github/copilot-instructions.md` の生成・ドリフト検査

```bash
# 本リポジトリ内の既定生成物を更新
rust-script bin/build-copilot.rs --agents-home .

# 対象リポジトリへ直接出力
rust-script bin/build-copilot.rs --agents-home . --out /path/to/repo/.github/copilot-instructions.md

# ドリフトおよび managed-settings.example.json の構文・fail-closed 検査
rust-script bin/build-copilot.rs --agents-home . --check

# 展開先の実ファイル（approved MCP 登録済み・.invalid 置換済み）を検証
rust-script bin/build-copilot.rs --managed-settings /path/to/.github-private/copilot/managed-settings.json

# 補完ガバナンス雛形（org-rulesets / org-mcp-policy）の検証
rust-script bin/build-copilot.rs --org-rulesets harness/copilot/org-rulesets.example.json
rust-script bin/build-copilot.rs --org-mcp-policy harness/copilot/org-mcp-policy.example.json
```

- **二重注入回避の前提**: `bin/build-copilot.rs` は `AGENTS.md`（共有コア）と `overlay.md` を連結して出力します。
  VS Code・Copilot CLI・Cloud Agent は `AGENTS.md` と `.github/copilot-instructions.md` を結合読込するため、
  展開先リポジトリの `AGENTS.md` には共有コアを再掲せずプロジェクト固有差分のみを記述してください。
  なお `--out` 出力時の生成ヘッダにはテンプレート側の再生成コマンド（`bin/build-copilot.rs` 等）が含まれるため、
  編集・再生成はテンプレート側で行ってください。
- **`Author-Harness` の扱い**: 本リポジトリの正規 `Author-Harness` トークン一覧には `copilot` を含めていません
  （本テンプレートは利用企業側への展開用です）。導入企業側で Copilot を PR 起票者として運用する場合は、
  各組織の `AGENTS.md` と `pr-harness-guard` の許可トークンへ `copilot` を追加してください。

### 2. Enterprise `managed-settings.json` の配置と検証

1. 組織の特殊リポジトリ `.github-private` に `copilot/managed-settings.json` として
   `managed-settings.example.json` をコピーします。
2. `https://otel-collector.example.invalid` を自社の OpenTelemetry Collector エンドポイントへ置換し、
   `deniedMcpServers` 内の `.example.invalid` 例も実運用対象へ置換または削除します。
3. 承認済み MCP サーバーがある場合は、`allowedMcpServers` に **`serverUrl`**（リモート文字列）または
   **`serverCommand`**（stdio コマンド・引数の文字列配列、例: `["npx", "-y", "@org/approved-mcp"]`）のみで
   登録します（1 エントリ 1 マッチャ）。
4. コミット前にテンプレート側ディレクトリから展開先の実ファイルへ
   `rust-script bin/build-copilot.rs --managed-settings /path/to/.github-private/copilot/managed-settings.json`
   を実行し、Pure JSON 構文・`serverName` 禁止・許可キー/型・`telemetry.protocol`（`http/protobuf` または `http/json`）・
   `telemetry.capture.identity: false`・`telemetry.endpoint` / `allowedMcpServers[].serverUrl` /
   `deniedMcpServers[].serverUrl` の `.invalid` プレースホルダ置換済みを検証します
   （`--check` は本リポジトリの雛形 `managed-settings.example.json` 専用です）。

### 3. ロールバック・無効化手順

- **指示ファイルの撤去**: 対象リポジトリの `.github/copilot-instructions.md` を直前コミットへ戻す
  （`git revert` または削除）だけで即時復元できます。
- **Enterprise managed settings のロールバック**: `.github-private/copilot/managed-settings.json` を
  前リビジョンへ `git revert` してプッシュします。緊急時に非組み込み MCP を全面遮断したい場合は、
  必須キー（`permissions` / `sandbox` / `telemetry` / `strictKnownMarketplaces` 等）を維持したまま
  `allowedMcpServers: []` へ戻し、`build-copilot.rs --managed-settings` で再検証してください。
  サーバー管理設定の自動反映は通常 **約 1 時間**（クライアント再起動 / 再サインインで即時リフレッシュ）のため、
  即時遮断が必要な場合は `forceRemoteSettingsRefresh` や MDM / file-based 配布を併用してください。

## 運用上の重要境界・fail-closed の注意点

一次仕様リファレンス（2026-12-31 確認）:
[Enterprise managed settings reference][ms-ref] /
[Deploy managed settings][ms-deploy] /
[Get started][ms-start]

### クライアント間の強制対象差分

| クライアント | `managed-settings.json` | `.github/copilot-instructions.md` | 主な非対応・補完方針 |
| --- | --- | --- | --- |
| **VS Code / Copilot CLI / Copilot app** | 対応 | 対応（`AGENTS.md` と結合読込） | 基準クライアント。展開先 `AGENTS.md` は差分のみとし二重注入を回避 |
| **JetBrains IDEs** | 一部対応 | 対応（ローカル Chat は `AGENTS.md` 非読込） | `permissions.deny`/`ask`/`allow`・`sandbox`・`forceRemoteSettingsRefresh`・`model` 非対応、`SKILL.md` は Preview |
| **Eclipse** | **対象外** | 対応（ローカル Chat は `AGENTS.md` 非読込） | `applyTo`・`SKILL.md`・Prompt files・Code review 非対応。静的解析と CI ゲートへオフロード |
| **Visual Studio** | **対象外** | 対応（ローカル Chat は `AGENTS.md` 非読込） | Enterprise Policies UI・社内プロキシ・CI ゲートで補完 |
| **Cloud Agent（GitHub Actions）** | 一部のみ | 対応（`AGENTS.md` と結合読込） | `disableBypassPermissionsMode`・`allowedMcpServers`・`deniedMcpServers`・`telemetry`・`sandbox` 非対応。BYOR（ARC / self-hosted runner）利用時は組み込み Agent firewall と非互換のため、自社 FW・ランナー隔離で代替 |

### `managed-settings.json` で踏みやすい罠

- **省略と空配列 `[]` の違い:** `allowedMcpServers` を省略すると全許可（`deniedMcpServers` のみ適用）になります。
  既定遮断にするには必ず空配列 `[]` を明記してください。
  `strictKnownMarketplaces: []` も同様にビルトイン含む全マーケットプレースを遮断します。
- **1st-party 組み込み MCP サーバー:** 組み込み GitHub MCP 等は `allowedMcpServers` / `deniedMcpServers` の対象外のため、
  全面停止が必要な場合は Enterprise / Organization の MCP ポリシーと併用します。
- **`serverName` マッチャ禁止:** `serverName` はユーザー側の任意ラベル一致で偽装可能なため、
  セキュリティ境界としては使用せず `serverUrl` または `serverCommand`（文字列配列）のみを使用します。
- **Malformed JSON / 取得失敗時の挙動:** 公式仕様上、不正値で fail-closed になることが確認できるのは
  Copilot CLI における `permissions.disableBypassPermissionsMode` のみです。検証が一時的にできない場合は
  既存設定が継続適用され、Copilot CLI で server-managed settings 取得失敗かつキャッシュなしの場合は
  当該セッションでポリシーが unavailable（未適用）になります。壊れた JSON を push しないよう必ず Pure JSON と
  `build-copilot.rs --managed-settings` 検証を通してください。
- **`forceRemoteSettingsRefresh: true`:** オフライン起動不可かつ初回適用に MDM 配布が必要なため、
  本雛形では既定に含めず必要組織のみ追加します。
- **`permissions.allow` / `deny` / `ask`:** 空配列であっても宣言すると未一致操作がすべて承認要求へ倒れるため、
  運用要件を確認したうえで追加します。

### 補完ガバナンス雛形（非 VS Code 系 IDE / Cloud Agent 向け）

`managed-settings.json` が対象外・一部非対応となるクライアント（Eclipse / Visual Studio / JetBrains / Cloud Agent）では、
以下の宣言的 JSON 雛形を Organization 側で適用して補完統制を行います。

- **`org-rulesets.example.json`**: デフォルトブランチ保護（deletion / non-fast-forward 禁止）、PR レビュー必須
  （stale 破棄・コードオーナー・last push 承認・スレッド解決）、必須ステータスチェック、および
  `bypass_actors: []` の fail-closed ベースライン。実際の必須チェック名は呼び出し構成に合わせて調整します
  （例: `repo-hygiene.yml` 経由時は `hygiene / pr-harness-guard / check-author-harness`）。
  導入時は `enforcement: "evaluate"` で試験評価した後に `"active"` へ切り替え、
  検証器（`build-copilot.rs --org-rulesets`）は本番の `"active"` ベースライン専用です。
  異常時は `"evaluate"` への戻しまたは `bypass_actors` ではなく revert でロールバックします。
- **`org-mcp-policy.example.json`**: `default_policy: "deny"`、`allow_custom_servers: false`、
  `allow_unverified_marketplaces: false`、`require_https_endpoints: true`、`allowed_servers: []` を備えた
  **宣言的ポリシーマニフェスト雛形**です（GitHub API の生ペイロードではなく社内統制・検証用スキーマ）。

[ms-ref]: https://docs.github.com/en/copilot/reference/enterprise-administrators/enterprise-managed-settings
[ms-deploy]: https://docs.github.com/en/copilot/how-tos/administer-copilot/manage-for-enterprise/use-managed-settings/deploy-managed-settings
[ms-start]: https://docs.github.com/en/copilot/how-tos/administer-copilot/manage-for-enterprise/use-managed-settings/get-started
