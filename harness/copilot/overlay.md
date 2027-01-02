## Copilot 固有ルール・IDE 境界

- **全 IDE 共通ベースライン:** 全環境（VS Code・JetBrains・Eclipse・Visual Studio・CLI・Cloud）で共通読込されるのは `.github/copilot-instructions.md` のみ。Eclipse Chat は `applyTo`・`SKILL.md`・Prompt files・Code review 非対応、JetBrains の `SKILL.md` も Preview のため、必須ルールは本ファイルと CI へ集約する。
- **二重注入回避:** VS Code・CLI・Cloud は `AGENTS.md` と本ファイルを結合読込する一方、Visual Studio・JetBrains・Eclipse のローカル Chat は `AGENTS.md` を読まない。展開先 `AGENTS.md` は固有差分のみとし重複記載を避ける。
- **クライアント設定を境界にしない:** `managed-settings.json` は Eclipse・Visual Studio 非対応、JetBrains は `permissions.deny`/`ask`/`allow`・`sandbox`・`model` 等が非対応、Cloud Actions は `disableBypassPermissionsMode`・MCP・`telemetry`・`sandbox` が非対応。権限分離・秘密スキャン・破壊操作遮断はサーバー側・CI で fail-closed に強制する。
- **BYOR 境界:** ARC / self-hosted runner は組み込み Agent firewall と非互換のため、egress 制御・ephemeral 隔離・監査ログは自社 FW とランナー側で担保する。
- **MCP と自動承認:** バイパスモードを有効化せず、MCP 許可は `serverName` を使わず `serverUrl` または `serverCommand`（配列完全一致）のみで制限する。
