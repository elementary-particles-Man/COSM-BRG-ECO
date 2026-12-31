# BRG-ECO-RELAY-ADDON-001 結合実装・受入完了報告書

- **作成日**: 2027-01-01
- **準拠正本**: `COSM-Relay/docs/BRG-ECO_SERVICE_DIRECTORY_API_CONTRACT.md`
  - Commit: `4d9499d38e59a68a850cf02551043b05b1379d20`
  - サイズ / SHA-256: `14,880 B` / `9b5210d21d0b1bf56aae2c456db46e4d39981763295e22d6e2a67ea4064a3e58`（実機照合一致）
- **ステータス**: `INTEGRATION_COMPLETED_AND_TESTED`
- **変更境界**:
  - `COSM-Relay` 本体: **未変更**
  - `MemLib2AI`（MLA コア）: **未変更**
  - 本番 `mla-mcp.service` / `cloudflared-mla.service`: **無停止・無変更**

---

## 1. 実装成果物

| ファイル | 役割 |
|---|---|
| `Chrome-ADDON/relay_directory_client.js` | 契約 §5.1〜5.3 準拠の汎用 Relay ディレクトリ読取クライアント（`relay_service_list` / `relay_service_resolve` / `relay_service_changes`、`lan_direct` / `public_https` 分離、差分全件成功時のみ世代更新、クライアント独立 TTL 失効判定） |
| `scripts/mla_relay_registrar.py` | 契約 §5.4 準拠の MLA 起動管理側登録スクリプト（保護ファイルから `principal`/`credential` 読込、URL 不変時の `source_generation` 更新による TTL 延長、Relay 再起動検知 `relay_instance_mismatch` 自動再登録、登録元再起動時 `boot_generation` 加算） |
| `tests/relay_directory_acceptance.test.js` | 正式契約全8シナリオ検証用自動受入テスト（Node.js） |

---

## 2. 受入試験結果（全8シナリオ PASS）

契約準拠モック Streamable HTTP Relay に対して全件実行:

| # | シナリオ | 結果 |
|---:|---|---|
| 1 | `instance_mismatch` からの全件再同期 | **PASS** |
| 2 | `generation_evicted` からの全件再同期 | **PASS** |
| 3 | `future_generation` からの全件再同期 | **PASS** |
| 4 | 差分取得途中失敗時の世代据置・再取得回復 | **PASS** |
| 5 | 差分世代不変時のクライアント独立 TTL 失効判定 | **PASS** |
| 6 | 同一サービス `MLA` の `lan_direct` / `public_https` 所在分離 | **PASS** |
| 7 | URL 不変時の `source_generation` 加算による TTL 延長・`relay_instance_mismatch` 再登録 | **PASS** |
| 8 | 登録元再起動時の `boot_generation` 加算による旧世代排除（`stale_generation`） | **PASS** |

---

## 3. 未実施事項（実 Relay 稼働待ち）

- 現時点で `http://127.0.0.1:18100/health` は未起動（`Connection refused`）のため、実 Relay プロセスとの結合疎通は Relay 起動・保護資格ファイル配置後に実施する。
- 実運用時、`Chrome-ADDON/manifest.json` への `http://<LAN_IP>:18100/*` 等の `host_permissions` 追加要否は、利用環境の LAN IP・Chrome 運用ポリシー確定後に判断する。
