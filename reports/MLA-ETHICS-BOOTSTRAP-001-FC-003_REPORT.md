# MLA-ETHICS-BOOTSTRAP-001-FC-003 実装・実接続 E2E・独立監査報告書

- **WORK_ID**: `MLA-ETHICS-BOOTSTRAP-001-FC-003`
- **BASE**: `41b2950677f4fd21cc79a7c0466e94dc3ee416c7`
- **作成日**: 2026-12-24
- **対象環境**: Linux (POSIX `fcntl.flock`)
- **本番 MLA（`18130` / `/home/flux/GPTMem`）**: **無再起動・既存資料無削除**
- **main 統合**: **未実施（ADMIN 承認待ち）**

---

## 1. FC-03-01〜FC-03-05 実施・検証結果

| 項目 | 実装・実測内容 | 区分 | 結果 |
|---|---|---|---|
| **FC-03-01** 認証 fail-closed 化 | `keyring` / `AuthBinding` 未設定時の認証省略経路を完全排除。`key_id`, `revoked_key_ids`, `issued_at`, `expires_at`, 単回 `nonce`（`used_nonces` によるリプレイ攻撃拒否）を実装。通常 MLA 利用 (`can_use_mla=True`) は維持。 | 単体 | **PASS** |
| **FC-03-02** 現在有効な自己律の明示管理 | `candidates[-1]` の暗黙選択を廃止し、`active_pointer` を明示管理。`A採用→B採用→B撤回→A非継承`、`A採用→B採用→B忘却→A非継承`、明示的 `select_active(A)` 復帰可、忘却済み ID 復活不可を実証。 | 単体 | **PASS** |
| **FC-03-03** 復旧契約 | `restore_in_progress` ゲートと `complete_restore_with_tombstones()` を実装。tombstone 欠損・破損時は継承停止のまま fail-closed。検証成功時のみ忘却レコード除去・`active_pointer` 整合修正を実施して解除。 | 単体 | **PASS** |
| **FC-03-04** 実 MCP クライアント統合 | `mcp_bootstrap_client.py`（`POST /mcp` `initialize` → `tools/call mla_read(RAW)` → `tools/call mla_verify`）を実装し、本番 `18130/mcp` への実接続優先取得・検証 E2E を PASS。 | 実接続 | **PASS** |
| **FC-03-04** Chrome-ADDON 自動組込 | `Chrome-ADDON/` は別案件ブランチで未追跡管理中のため、他案件変更を巻き込まない禁止事項に従い未実施。 | 未実施 | **OPEN** |
| **FC-03-05** 回帰・実機 E2E | T01〜T20 (`10/10 OK`, `0.821s`)、FC-002 (`5/5 OK`, `0.007s`)、FC-003 (`5/5 OK`, `0.029s`: マルチプロセス 6 並列競合、本番 `chunk_pool` 7,108B 複数チャンク境界連結 SHA-256 一致、実 `/mcp` E2E 含む)。 | 実接続 + 模擬 | **PASS** |

> **重要注記**: これらの試験はデータ完全性・認証・状態遷移・排他制御・復旧契約の機械的検証であり、**AI の内面的理解・納得を証明したものではない**。

---

## 2. Glimmer 独立レビュー結果

- **総合評価**: **条件付き合格（コア要件は充足）**
- **残存課題（PASS 非算入）**:
  1. `FC-03-04` の `Chrome-ADDON` 側自動組込は未実施（別案件ブランチ統合後に実施）。
  2. 監査ログ（`usage_audit.jsonl`）の保持期間・改竄防止・削除ポリシーは未確定（運用開始前に決定）。
  3. 非 POSIX 環境（Windows 等）は別工程の対応課題。
  4. 本番 KMS/HSM 連携および `used_nonces` の掃除・上限運用方針。
  5. 復旧ゲートの部分復元・中途停止後の再試行シナリオの追加網羅。

---

## 3. 未確定事項（勝手に恒久仕様化しない）
- `usage_audit.jsonl` の保持期間・アーカイブ基準・法務要件
- 本番運用における `keyring` ローテーション周期
