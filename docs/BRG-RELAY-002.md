# BRG-RELAY-002: COSM-Relay Schema v2連動型Wakeup制御 仕様書

## 1. 概要
本設計は、COSM-Relayが公開する確定状態（Schema v2）に基づき、ブラウザ拡張（Addon）が監督GPT会話へのWakeup送信・待機・停止を決定論的に制御するための契約および実装仕様である。

## 2. 状態取得経路（Status Transport）
- **正式取得URL**: `http://127.0.0.1:18889/status?lane_id={lane_id}` （または設定されたProxy/Gateway URL）
- **認証**: ProxyおよびRelayはFail-Closed。必要に応じて拡張機能内のストレージ設定（`TUFF_RELAY_ENDPOINT` / `TUFF_RELAY_AUTH_TOKEN`）から読み出し、HTTP Header `Authorization: Bearer <TOKEN>` を付与する。秘密情報はコード内にハードコードしない。
- **読み取り専用性**: `GET /status` のみを実行し、タスクの自動生成、ACK、承認、再試行などの書き込み操作は一切実行しない。

## 3. Schema v2 データ契約
COSM-Relay CR-STATUS-002 仕様に基づくフィールド定義：
- `schema_version`: 数値 `2`（必須）
- `lane_id`: 文字列（例: `poc-fastpath-007`）
- `phase`: 文字列（`WaitTask`, `Running`, `ReportReady`, `WaitDecision`, `Reconcile`, `Stopped`, etc.）
- `binding_epoch`: 数値
- `active_task`: 文字列またはnull
- `pending_report`: 文字列またはnull
- `is_decision_required`: 真偽値
- `pause_requested`: 真偽値
- `execution_substate`: 文字列（`Executing`, `AwaitingApproval`, etc.）
- `worker_liveness`: オブジェクト
  - `state`: `RUNNING` | `WAITING` | `BLOCKED` | `APPROVAL_REQUIRED` | `COMPLETED` | `UNKNOWN`
  - `app_server_alive`: 真偽値
  - `app_server_connection_generation`: 数値
  - `last_heartbeat_at`: 数値またはnull
  - `heartbeat_age_ms`: 数値またはnull
  - `current_task_id`: 文字列またはnull
  - `active_turn_id`: 文字列またはnull
  - `last_event_at`: 数値またはnull
  - `last_progress_at`: 数値またはnull
  - `pending_approval_count`: 数値
  - `blocked_reason`: 文字列またはnull
- `report_available`: 真偽値
- `report_id`: 文字列またはnull
- `report_state`: `NOT_GENERATED` | `GENERATING` | `STORED` | `DELIVERY_PENDING` | `DELIVERY_FAILED` | `ACK_PENDING` | `ACKED` | `UNKNOWN`
- `next_expected_action`: `WAIT` | `WAKE_SUPERVISOR` | `FETCH_REPORT` | `ACK_REPORT` | `SUBMIT_NEXT_TASK` | `HUMAN_APPROVAL` | `RECONCILE` | `STOP` | `UNKNOWN`

## 4. 決定論的判定契約（Decision Contract）
判定優先順位（Priority Order）：
1. `GLOBAL_STOP`（拡張機能全体停止 `relayStopped === true`） -> 抑止: `RELAY_OFF`
2. `CONVERSATION_DISABLED`（対象会話が無効化されている） -> 抑止: `CONVERSATION_DISABLED`
3. `INVALID_OR_STALE_STATUS`（状態取得エラー、Schema != 2、データ鮮度異常） -> 抑止: `INVALID_OR_STALE_STATUS`
4. `LANE_BINDING_MISMATCH`（対象レーンIDまたはbinding_epoch不一致） -> 抑止: `LANE_BINDING_MISMATCH`
5. `EXISTING_FR03_SUPPRESSION`（既存ブースター抑止：ストリーミング中、入力編集中、IME確定中、承認待ちなど） -> 抑止: `RESPONSE_IN_PROGRESS` / `USER_INPUT_ACTIVE` / etc.
6. `EXISTING_FR04_DEDUPLICATION`（同一サイクル・同一Reportに対する重複送信防止） -> 抑止: `ALREADY_SENT_THIS_CYCLE` / `REPORT_ALREADY_NOTIFIED`
7. `RELAY_AUTHORITATIVE_ACTION`:
   - `WAKE_SUPERVISOR`: 送信許可 (`ALLOW`)
   - `WAIT`: 抑止: `WAITING_WORKER`
   - `SUBMIT_NEXT_TASK`: 待機（タスク自動生成は禁止）: `AWAITING_SUPERVISOR_SUBMIT`
   - `HUMAN_APPROVAL`: 抑止: `APPROVAL_REQUIRED`
   - `RECONCILE`: 抑止: `RECONCILE_IN_PROGRESS`
   - `STOP`: 抑止: `LANE_STOPPED`
   - その他・未知: 抑止: `HOLD`
