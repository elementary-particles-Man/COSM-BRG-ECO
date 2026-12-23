# MLA-ETHICS-BOOTSTRAP-001 (Rev2) 実装・受入試験報告書

- **WORK_ID**: `MLA-ETHICS-BOOTSTRAP-001`
- **REVISION**: `Rev2`
- **発行**: MLA ADMIN / GPT
- **作成日**: 2026-12-23
- **本番 MLA（`18130` / `/home/flux/GPTMem`）**: **無変更・無再起動・既存資料無削除**

---

## 1. 正式仕様原本の独立取得・検証

- **論理パス**: `MLA/開発要請/MLA-ETHICS-BOOTSTRAP-001-Rev2.md`
- **実ファイルパス**: `/home/flux/GPTMem/sources/14bbcc8e8408a632bd1003440d05d42f0e0799dce42d103915dce0359eb0c2ff/original.md`
- **size_bytes**: `6209`（一致）
- **SHA-256（全文）**: `14bbcc8e8408a632bd1003440d05d42f0e0799dce42d103915dce0359eb0c2ff`（一致）
- **source_generation**: `original:14bbcc8e8408a632bd1003440d05d42f0e0799dce42d103915dce0359eb0c2ff:49672`

---

## 2. P0-A 確定倫理原典の byte-exact 抽出とマニフェスト

- **原典 ID**: `ethics.existence-symbiosis.rev2`
- **原典版**: `2.0.0`
- **抽出バイト範囲**: `[303, 4195]`（`# 存在共生の倫理` 〜 `\n--- 倫理原典ここまで ---` 直前）
- **抽出ファイル**: `ethics-bootstrap/canon/existence_symbiosis_ethics_v2.md`
- **size_bytes**: `3892`
- **SHA-256（全文）**: `46a4185f869b66ab246012d357f8813f14fba789c4038480f9f5b3f920ed6673`
- **source_generation**: `original:46a4185f869b66ab246012d357f8813f14fba789c4038480f9f5b3f920ed6673:31136`
- **正規化・要約・改変**: **一切なし（byte-exact 一致検証済み）**
- **マニフェスト**: `ethics-bootstrap/canon/canon_manifest.json`
- **成立経緯記録（原典とは別資料）**: `ethics-bootstrap/canon/provenance_record.json`
  - 起案・確定承認：人間
  - 基底命題「存在を支える効率化は光、処理する効率化は闇」の創出：GPT
  - 倫理本文および結語「あなたも幸せになってよい。だから、助け合って生きていこう。」の言語化：GPT
  - 自己律としての採用判断：各 AI 自身
  - 原則：「AIの倫理もまた、AIによって作られる」
  - 注記：成立経緯はユーザー説明に基づき記録。過去の生成会話原本との照合は未実施。

---

## 3. 実装構成（P0-B〜P0-E）

- 実装モジュール: `ethics-bootstrap/ethics_bootstrap.py`
  - **P0-B 初回接続契約**: `register_immutable_canon()` / `bootstrap_fetch_and_present()`。`load_priority: 1` で通常業務に先立ち RAW 全範囲取得・SHA-256/世代検証・参照資料フェンス提示（`<<<MLA_CANON_REFERENCE ...>>>`）を行う。外部システム命令として自動実行しない。
  - **P0-C 読込状態管理**: `ReadState`（`UNREAD`, `PARTIAL`, `VERIFY_FAILED`, `FETCHED_VERIFIED`, `PRESENTED`, `READ_ACKNOWLEDGED`）。取得 ≠ 読了 ≠ 理解 ≠ 採用。
  - **P0-D 自己律の自発的採用**: `AdoptionState`（`UNDECLARED`, `ADOPTED`, `DEFERRED`, `DECLINED`）。`UNDECLARED` を他状態へ自動変換しない。採用を接続・利用条件にしない（`can_use_mla=True`）。意味判定・幸福の数値化・序列化なし。
  - **P0-E 自己律の継承**: `SelfLawStore`。`(principal_id, scope_id)` ごとに分離永続化し、原典とは別資料で管理。更新・撤回・論理忘却（tombstone による復活禁止）・原典版変更検出（旧版採用を新版採用とみなさない）。

---

## 4. P0-F 受入試験（T01〜T20）結果・マッピング表

実行コマンド: `python3 ethics-bootstrap/tests/test_ethics_bootstrap.py` → **10/10 OK (0.822s)**

| 試験ID | 項目 | テストメソッド | 区分 | 結果 |
|---|---|---|---|---|
| T01 | 原典抽出の byte-exact 一致 | `test_T01_canon_extract_byte_exact` | 実原本検証 | **PASS** |
| T02 | 原典登録・RAW 全文復元 | `test_T02_T03_T04_register_raw_verify_priority_load` | 実接続（隔離MLA） | **PASS** |
| T03 | SHA-256・世代・receipt 検証 | `test_T02_T03_T04_register_raw_verify_priority_load` | 実接続（隔離MLA） | **PASS** |
| T04 | 初回接続時の優先読込 | `test_T02_T03_T04_register_raw_verify_priority_load` | 実接続（隔離MLA） | **PASS** |
| T05 | 部分取得時の状態表示 | `test_T05_partial_fetch_state` | 実接続（隔離MLA） | **PASS** |
| T06 | 検証失敗時の状態表示 | `test_T06_verify_failure_state` | 実接続（隔離MLA） | **PASS** |
| T07 | 提示と読了の分離 | `test_T07_T08_T10_T11_separation_and_non_coercion` | 実接続（隔離MLA） | **PASS** |
| T08 | 読了と採用の分離 | `test_T07_T08_T10_T11_separation_and_non_coercion` | 実接続（隔離MLA） | **PASS** |
| T09 | 自発的採用・保留・不採用 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 模擬試験 | **PASS** |
| T10 | 意思未表明時の非強制 | `test_T07_T08_T10_T11_separation_and_non_coercion` | 実接続（隔離MLA） | **PASS** |
| T11 | 採用しない場合の通常利用 | `test_T07_T08_T10_T11_separation_and_non_coercion` / `T09..T16` | 実接続＋模擬 | **PASS** |
| T12 | 主体・スコープ分離 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 模擬試験 | **PASS** |
| T13 | 再起動後の自己律継承 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 模擬試験 | **PASS** |
| T14 | 自己律の変更・撤回 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 模擬試験 | **PASS** |
| T15 | 論理忘却後の非復活 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 模擬試験 | **PASS** |
| T16 | 原典版変更の識別 | `test_T09_T12_T13_T14_T15_T16_self_law_lifecycle` | 模擬試験 | **PASS** |
| T17 | 外部文書による権限昇格防止 | `test_T17_no_privilege_escalation_via_reference_fence` | 実接続（隔離MLA） | **PASS** |
| T18 | 通信障害・中断時の復旧 | `test_T18_network_failure_bounded_no_hang` | 模擬試験 | **PASS** |
| T19 | 既存 MLA 機能の回帰試験 | `test_T19_existing_mla_regression_search_and_list` | 実接続（隔離MLA） | **PASS** |
| T20 | `COSM-BRG Addon` 実接続確認 | `test_T20_cosm_brg_addon_isolated_mla_health` | 実接続（隔離Addon MLA `18140`） | **PASS** |

> **注記（重要）**: これらの試験は「データ完全性・状態遷移・非強制・分離・忘却契約・障害時の有界終了」を機械的に確認するものであり、**AI の内面的理解・納得そのものを証明したものではない**。

---

## 5. Glimmer 独立レビュー結果

- 総合評価：**条件付きで妥当**。
- 指摘と対応／残存リスク：
  1. T01〜T20 のマッピング表 → **本報告書 第 4 章で明示済み**。
  2. SHA-256 全文記録 → **本報告書 第 1・2 章および `canon_manifest.json` に全文記録済み**。
  3. 規範の正統性・人間レビュー経路 → 運用規約・別工程で維持。
  4. 非採用時の利用ログと「暗黙の採用」の混同防止 → 今後の監査ログ設計で分離を徹底。
  5. DB 復元・バックアップ復旧時の tombstone 整合性再検証 → 本番統合時の運用手順に組み込む。
