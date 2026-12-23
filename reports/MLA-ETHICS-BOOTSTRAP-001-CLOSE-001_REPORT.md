# MLA-ETHICS-BOOTSTRAP-001-CLOSE-001 最終確認・引き継ぎ報告書

- **WORK_ID**: `MLA-ETHICS-BOOTSTRAP-001-CLOSE-001`
- **BASE**: `0b616f850d9f4244aad44a425b87fe23872974c4`
- **作成日**: 2026-12-24
- **後続引き継ぎ WORK_ID**: `MLA-CHROME-ADDON-ETHICS-INTEGRATION-001`
- **本番 MLA（`18130` / `/home/flux/GPTMem`）**: **無再起動・既存資料無削除・原典無改変**
- **main 統合**: **ADMIN 承認待ち（未実施）**

---

## 1. 最終試験再実行結果

- `test_ethics_bootstrap.py`（T01〜T20）: **`Ran 10 tests in 0.824s / OK`**
- `test_ethics_fc002.py`（FC-002）: **`Ran 5 tests in 0.007s / OK`**
- `test_ethics_fc003.py`（FC-003）: **`Ran 5 tests in 0.030s / OK`**
- `test_ethics_fc004.py`（FC-004）: **`Ran 3 tests in 0.008s / OK`**
- **合計**: **23 / 23 PASS**

---

## 2. 未成立部分の正直な自己監査（隠蔽なし）

1. **最新 `generation` の信頼できる取得元**: `complete_restore_with_evidence()` の `min_generation` は現状呼び出し側引数と `self_laws.json` 内の `last_tombstone_generation` に依存しており、**外部の独立した権威ある単調カウンタ台帳は未接続**。
2. **撤回済み自己律の復活防止**: 署名済み証跡内の `withdrawn_ids` が渡された場合は確実に再適用されるが、**独立した権威ある撤回台帳からの自動取得は未接続**。
3. **復旧による `used_nonces` の巻戻り防止**: 古いバックアップの `self_laws.json` を復元した場合、その中の `used_nonces` も古い状態へ戻るため、**独立した権威ある nonce 台帳がないと過去消費済み nonce の再利用リスクが残る**。
4. **`purpose` / `target_id` と意思表明内容の結合**: `purpose` と `target_id` は HMAC 署名済みだが、**宣言本文（`self_law_text` の SHA-256 ダイジェスト）自体は署名対象に含まれていない**。

※ いずれも現段階での大規模基盤増設は避け、運用・統合時の制約として明示する。

---

## 3. `main` との差分・競合確認

- 非破壊マージチェック（`git merge-tree`）: **`NO_CONFLICT_MARKERS`**（競合なし）。
- 注意点: `work/mla-ethics-bootstrap-001` は先行作業ブランチ `chore/add-pageindex2gpt-submodule` (`bff3dda`) から分岐しているため、`main...work/mla-ethics-bootstrap-001` 全体では 52 ファイルの差分になる。
- **推奨統合方法**: 本案件単独のコミット範囲（`bff3dda..HEAD`）のみを cherry-pick で `main` へ統合するか、先行ブランチ統合判断後にマージすることで、他案件の変更巻き込みを防止できる。

---

## 4. `Chrome-ADDON` への正式引き継ぎ

- **引き継ぎ資料**: `ethics-bootstrap/reports/CHROME_ADDON_INTEGRATION_BATON.md`
  - MLA 登録済み: `ethics.baton.chrome-addon.001`（`chunk_pool`, 1,390B, SHA-256 `51c547cc17ff5e6d4ecfc940c7976e36359503174a348126734bc68886441857`）
- **新規 WORK_ID**: `MLA-CHROME-ADDON-ETHICS-INTEGRATION-001`
- **引き継ぎ状態**: **引き継ぎ完了（実統合・実利用 E2E は `Chrome-ADDON` 担当工程で実施）**
- **引き継ぎ制約**: 原典優先取得・全文検証・AI 実提示・本人読了/採用表明・継承、URL/TOKEN 手動再入力不要、採用を MLA 利用条件にしない。

---

## 5. 今回の完了条件から分離された TODO

- 非 POSIX 環境（Windows 等）での排他制御・原子性対応
- 本番 KMS / HSM 連携および署名鍵ローテーション・失効運用
- 監査ログ（`usage_audit.jsonl`）の恒久運用制度（保持期間・改竄検知・レビュー体制）
