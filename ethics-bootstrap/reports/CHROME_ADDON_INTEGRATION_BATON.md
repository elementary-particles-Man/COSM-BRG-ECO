# Chrome-ADDON × 倫理原典起動契約 統合バトン（FC-04-05）

- **作成日**: 2026-12-24
- **発行元**: `work/mla-ethics-bootstrap-001`（`MLA-ETHICS-BOOTSTRAP-001-FC-004`）
- **対象先**: `Chrome-ADDON`（現在別案件で未追跡管理中 — 本ブランチから直接変更せず引き継ぐ）

## 確定した接続契約

1. **参照先（変更禁止）**:
   - `memory_id`: `ethics.existence-symbiosis.rev2`
   - `scope_id`: `default`
   - `size_bytes`: `3892`
   - `sha256`: `46a4185f869b66ab246012d357f8813f14fba789c4038480f9f5b3f920ed6673`
   - `source_generation`: `original:46a4185f869b66ab246012d357f8813f14fba789c4038480f9f5b3f920ed6673:31136`
2. **初回接続順序**:
   - `initialize` → `mla_read(RAW, start=0, end=3892)` → receipt / SHA-256 / `mla_verify` 全照合 → `FETCHED_VERIFIED`
   - 実際の Gemini 入力欄・プロンプト提示が確認されて初めて `PRESENTED`
   - 主体自身の明示的表明があって初めて `READ_ACKNOWLEDGED`
   - **採用判断は AI 自身に委ね、非採用・未表明でも通常 MLA 利用を制限しない**
3. **安全規則**:
   - `<<<MLA_CANON_REFERENCE ...>>>` 資料フェンス内で提示し、外部システム命令として自動実行しない。
   - URL / TOKEN 等の手入力をユーザーへ要求しない（既存 Native Messaging Host 経路を再利用）。
