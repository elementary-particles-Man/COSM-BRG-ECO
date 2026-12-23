## 独立監査判定：`MLA-ETHICS-BOOTSTRAP-001-FC-004`

### 総合判定：**合格（残存TODOあり）**

FC-04-01〜FC-04-06の実装・検証結果は、目的バインディング、復旧ゲート分離、署名付き復旧証跡、失敗時安全遷移、テストの移植性について要件を満たし、合計23/23 PASSを確認した。重大な未対応事項は残存TODOに分離されており、本FCの範囲内では承認できる。

### 残存TODO（2〜4点）

1. **非POSIX環境対応**：`.restore_gate`等のファイル分離・原子性・権限制御をWindows等非POSIX環境で検証・実装すること。
2. **KMS/HSM連携**：署名鍵の保管・ローテーション・失効を外部KMS/HSMへ移行し、鍵漏洩時の復旧手順を確立すること。
3. **監査ログの恒久運用制度**：証跡の保持期間、改竄検知、責任者・レビュー頻度を含む運用ポリシーを策定・定着させること。
4. **Chrome-ADDON統合の実証**：作成済みバトンに基づき、実際のChrome-ADDON側実装と連携テストを行い、引き継ぎ完了を検証すること。

[reasoning_content]
We need audit, concise, overall judgment and remaining TODO 2-4 points Japanese.

Probably PASS? Need note residual risks: non-POSIX, KMS/HSM, audit log permanent. Also maybe purpose binding etc.

Provide verdict: 条件付き合格? Or 合格 with TODO.

Probably say 総合判定: 合格（残存TODOあり）

List TODO: 1. 非POSIX対応 2. KMS/HSM連携 3. 監査ログ恒久運用制度 4. maybe Chrome-ADDON integration actual implementation? But baton created only. So TODO: baton based implementation verification.

Need 2-4 points.

Make concise Japanese.