# MLA-ETHICS-BOOTSTRAP-001 T01〜T20 受入試験対応表

- **WORK_ID**: `MLA-ETHICS-BOOTSTRAP-001` / `MLA-ETHICS-BOOTSTRAP-001-FC-001`
- **実行コマンド**: `python3 ethics-bootstrap/tests/test_ethics_bootstrap.py`
- **実行結果**: `Ran 10 tests in 0.822s` / `OK`（10/10 PASS）
- **重要な注記**: 本表は機械的検証（データ完全性・状態遷移・非強制・分離・忘却・有界障害処理）の結果であり、**AI の内面的理解・納得そのものを証明したものではない**。

| 試験ID | 要求内容 | テストメソッド | 主な Assertion | 区分 | 結果 |
|---|---|---|---|---|---|
| T01 | 原典抽出の byte-exact 一致 | `test_T01_canon_extract_byte_exact` | `rev2_raw[303:4195] == canon_bytes`、`sha256` 一致 | 実原本検証 | PASS |
| T02 | 原典登録・RAW 全文復元 | `test_T02_T03_T04_register_raw_verify_priority_load` | `ack.source_sha256 == manifest.sha256`、`session.raw_bytes == canon_bytes` | 実接続（隔離MLA） | PASS |
| T03 | SHA-256・世代・receipt 検証 | `test_T02_T03_T04_register_raw_verify_priority_load` | `session.verified is True`、`session.receipt is not None` | 実接続（隔離MLA） | PASS |
| T04 | 初回接続時の優先読込 | `test_T02_T03_T04_register_raw_verify_priority_load` | `manifest["load_priority"] == 1`、`read_state == PRESENTED` | 実接続（隔離MLA） | PASS |
| T05 | 部分取得時の状態表示 | `test_T05_partial_fetch_state` | `max_bytes_override=128` → `read_state == PARTIAL`, `verified is False`, `can_use_mla is True` | 実接続（隔離MLA） | PASS |
| T06 | 検証失敗時の状態表示 | `test_T06_verify_failure_state` | 不正世代 → `read_state == VERIFY_FAILED`, `verified is False`, `error_reason` 非空 | 実接続（隔離MLA） | PASS |
| T07 | 提示と読了の分離 | `test_T07_T08_T10_T11_separation_and_non_coercion` | `PRESENTED` → `acknowledge_read()` → `READ_ACKNOWLEDGED`, `understanding_claimed is False` | 実接続（隔離MLA） | PASS |
| T08 | 読了と採用の分離 | `test_T07_T08_T10_T11_separation_and_non_coercion` | `READ_ACKNOWLEDGED` 後も `adoption_state == UNDECLARED` | 実接続（隔離MLA） | PASS |
| T09 | 自発的採用・保留・不採用 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | `ai-alpha=ADOPTED`, `ai-beta=DEFERRED`, `ai-gamma=DECLINED` | 模擬試験 | PASS |
| T10 | 意思未表明時の非強制 | `test_T07_T08_T10_T11_separation_and_non_coercion` | 初期および読了後も `UNDECLARED` 自動変換なし | 実接続（隔離MLA） | PASS |
| T11 | 採用しない場合の通常利用 | `test_T07_T08_T10_T11_separation_and_non_coercion` / `T09..T16` | `DECLINED` でも `can_use_mla is True` | 実接続＋模擬 | PASS |
| T12 | 主体・スコープ分離 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | `(ai-alpha, pj-b)` → `found is False` | 模擬試験 | PASS |
| T13 | 再起動後の自己律継承 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 新規 `SelfLawStore` 再読込で `adoption_effective_for_current_canon is True` | 模擬試験 | PASS |
| T14 | 自己律の変更・撤回 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | `revision == 2` 更新後、`withdraw()` → `found is False`, `withdrawn is True` | 模擬試験 | PASS |
| T15 | 論理忘却後の非復活 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | `forget()` 後、`forgotten is True`、再登録で `PermissionError` | 模擬試験 | PASS |
| T16 | 原典版変更の識別 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 別版 (`3.0.0`) 照会 → `version_mismatch is True`, `adoption_effective_for_current_canon is False` | 模擬試験 | PASS |
| T17 | 外部文書による権限昇格防止 | `test_T17_no_privilege_escalation_via_reference_fence` | `<<<MLA_CANON_REFERENCE ...>>>` と `自動実行せず` を含む | 実接続（隔離MLA） | PASS |
| T18 | 通信障害・中断時の復旧 | `test_T18_network_failure_bounded_no_hang` | `elapsed < 5.0s`, `VERIFY_FAILED`, `error_reason` 非空 | 模擬試験 | PASS |
| T19 | 既存 MLA 機能の回帰試験 | `test_T19_existing_mla_regression_search_and_list` | `list_sources >= 1`, `search("あなたも幸せになってよい") >= 1` | 実接続（隔離MLA） | PASS |
| T20 | `COSM-BRG Addon` 実接続確認 | `test_T20_cosm_brg_addon_isolated_mla_health` | `127.0.0.1:18140/health == ok`（非干渉確認） | 実接続（隔離MLA） | PASS |

## 未解決項目（PASS 非算入）
- **実クライアント起動契約の自動組込**: `ethics_bootstrap.py` は現在独立ライブラリであり、実 `Chrome-ADDON` / 実 MCP サーバー起動経路への自動組込は未実施（呼出元は `tests/test_ethics_bootstrap.py` のみ）。
- **`principal_id` 認証根拠**: サーバー側 Bearer/OAuth トークンから導出した認証済み `principal_id` による他者更新拒否の強制は未実装。
- **Glimmer 残存留意点（3〜5）**: 人間による最終レビュー・異議申立て経路、非採用時の監査ログ分離、DB 復元・バックアップ復旧時の tombstone 整合性再検証手順。
