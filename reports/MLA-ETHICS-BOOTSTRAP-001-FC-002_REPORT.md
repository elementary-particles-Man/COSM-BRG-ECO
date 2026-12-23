# MLA-ETHICS-BOOTSTRAP-001-FC-002 実装・独立監査報告書

- **WORK_ID**: `MLA-ETHICS-BOOTSTRAP-001-FC-002`
- **BASE**: `95b9ca6f5802b51e9134af9244e385a0426e7580`
- **作成日**: 2026-12-24
- **本番 MLA（`18130` / `/home/flux/GPTMem`）**: **無再起動・既存資料無削除**
- **main 統合**: **未実施（ADMIN 承認待ち）**

---

## 1. FC-02-01〜FC-02-06 実装・検証状況

| 項目 | 実装内容 | 区分 | 結果 |
|---|---|---|---|
| **FC-02-01** 完全性検証 | `start`, `end`, `resolution=='RAW'`, `bytes` 値域, `receipt.sha`, `receipt.source_generation`, `receipt.byte_len`, 独立 SHA-256, `verify.verified`, `verify.actual_generation` を全照合。不整合・欠落は `VERIFY_FAILED`。 | 単体 + 回帰 | **PASS** |
| **FC-02-02** 提示状態の厳密化 | `FETCHED_VERIFIED` → `prepared_presentation` 生成 → `mark_presented(delivery_confirmed=True)` → `PRESENTED` → `acknowledge_read()` → `READ_ACKNOWLEDGED`。文字列生成だけでは `PRESENTED` にしない。 | 単体 + 回帰 | **PASS** |
| **FC-02-03** 永続化・排他制御 | `fcntl.flock(LOCK_EX)` で read-modify-write 全体を排他制御。一時ファイル名（`pid+tid+uuid`）、`fsync()`、`os.replace()`、親dir `fsync()`、JSON 破損時 `RuntimeError` fail-closed。 | 単体（12並列） | **PASS** |
| **FC-02-04** 自己律の再形成権 | `principal_id` と `self_law_id` を分離。忘却は過去の個別 `self_law_id` のみに適用し、忘却済み ID 復活は `PermissionError`、新規 `self_law_id` での再形成は許可。 | 単体 | **PASS** |
| **FC-02-05** 主体認証 | Bearer 主体と AI 主体を区別する HMAC 署名付き `AuthBinding` を実装。未認証・他主体による採用/撤回/忘却/自動継承を拒否。 | 単体 | **PASS** |
| **FC-02-06** 実クライアント統合 | 実 `Chrome-ADDON` / 実 MCP クライアント起動経路への自動組込および実機 E2E。 | 未実施 | **OPEN（次工程課題）** |

---

## 2. Glimmer 独立レビュー残存事項への対応

- **指摘 3（異議申立て・人間承認非要求）**: 原則として異議申立て・意見交換の自由を尊重し、人間による自己律の最終承認は要求しない。Glimmer レビュー原文は `ethics-bootstrap/reports/ethics_bootstrap_glimmer_review.md` および `ethics-bootstrap/reports/ethics_fc002_glimmer_review.md` に改変なく保全。
- **指摘 4（通常利用ログと採用記録の分離）**: `SelfLawStore.log_usage_event()` を別ファイル `usage_audit.jsonl`（`implies_adoption: false`）へ分離。
- **指摘 5（バックアップ復旧時の復活防止）**: `reconcile_tombstones_after_restore()` を実装し、復元後に忘却済み `self_law_id` が再除去されることを `test_FC_02_04` で実証。

---

## 3. 試験結果

- **既存 T01〜T20 回帰試験**: `python3 ethics-bootstrap/tests/test_ethics_bootstrap.py` → **`Ran 10 tests in 0.821s / OK`**（T01 は本番 `18130` `chunk_pool` から `RAW` 取得して byte-exact 一致を確認）
- **FC-002 追加試験**: `python3 ethics-bootstrap/tests/test_ethics_fc002.py` → **`Ran 5 tests in 0.006s / OK`**

---

## 4. Glimmer 独立レビュー（FC-002）結果

- **総合評価**: **条件付き PASS（FC-02-01〜05 および復旧整合性のみ）**
- **残存課題**:
  1. `FC-02-06`（実 `Chrome-ADDON` / 実 MCP クライアント統合 E2E）未実施。
  2. `fcntl.flock` は POSIX 前提（他 OS 移植時は代替実装要検討）。
  3. HMAC 署名鍵の生成・保管・ローテーション手続きの明文化。
  4. `usage_audit.jsonl` の改竄検知・保持期間の運用要件確定。
  5. 複数チャンク境界・同時書き込み・復旧直後のさらなる網羅試験。

---

## 5. FC-001 報告書記述との差分追補

- 旧 `FC-001` 報告書では「未コミット／隔離環境 `18140` 登録」と記載していたが、その後 `FC-001 CONTINUE` にて `work/mla-ethics-bootstrap-001` (`95b9ca6f5802b51e9134af9244e385a0426e7580`) へ Push 済み、かつ本番 `18130` (`scope_id: default`) への 6 成果物登録・RAW・verify 完了済み。
- 本 `FC-002` では同ブランチ上に追加コミットとして反映する（`FC-001` 報告書本文は履歴として維持）。
