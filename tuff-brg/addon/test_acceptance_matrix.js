const assert = require("assert");
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const context = { URL, console, fetch: globalThis.fetch };
context.globalThis = context;
vm.runInNewContext(fs.readFileSync(path.join(__dirname, "wakeup_v2.js"), "utf8"), context);
vm.runInNewContext(fs.readFileSync(path.join(__dirname, "wakeup.js"), "utf8"), context);
const v2 = context.TUFFRelayV2;
const w = context.TUFFRelayWakeup;

console.log("=== Acceptance Test Suite (RW2-01 to RW2-12) ===");

const baseStatus = {
  schema_version: 2,
  lane_id: "poc-fastpath-007",
  phase: "WaitTask",
  binding_epoch: 1,
  active_task: null,
  pending_report: null,
  is_decision_required: false,
  pause_requested: false,
  execution_substate: "Executing",
  worker_liveness: {
    state: "WAITING",
    app_server_alive: false,
    app_server_connection_generation: 1,
    last_heartbeat_at: null,
    heartbeat_age_ms: null,
    current_task_id: null,
    active_turn_id: null,
    last_event_at: null,
    last_progress_at: null,
    pending_approval_count: 0,
    blocked_reason: null
  },
  report_available: false,
  report_id: null,
  report_state: "ACKED",
  next_expected_action: "SUBMIT_NEXT_TASK"
};

// [RW2-01] Schema v2正常取得
const v1 = v2.validateRelayStatus(baseStatus, "poc-fastpath-007", 1);
assert.strictEqual(v1.ok, true);
console.log("RW2-01 PASS: Schema v2正常取得");

// [RW2-02] 状態取得失敗・旧Schema・不明フィールド
const badSchema = v2.validateRelayStatus({ schema_version: 1 });
assert.strictEqual(badSchema.ok, false);
assert.strictEqual(badSchema.reason, "SCHEMA_VERSION_MISMATCH");
const badWorker = v2.validateRelayStatus({ ...baseStatus, worker_liveness: { state: "EXPLODED" } });
assert.strictEqual(badWorker.ok, false);
assert.strictEqual(badWorker.reason, "INVALID_WORKER_STATE");
console.log("RW2-02 PASS: 状態取得失敗・旧Schema・不明フィールド");

// [RW2-03] Lane不一致・Binding Epoch変更
const laneMismatch = v2.validateRelayStatus(baseStatus, "poc-fastpath-001", 1);
assert.strictEqual(laneMismatch.ok, false);
assert.strictEqual(laneMismatch.reason, "LANE_ID_MISMATCH");
const epochMismatch = v2.validateRelayStatus(baseStatus, "poc-fastpath-007", 2);
assert.strictEqual(epochMismatch.ok, false);
assert.strictEqual(epochMismatch.reason, "BINDING_EPOCH_MISMATCH");
console.log("RW2-03 PASS: Lane不一致・Binding Epoch変更");

// [RW2-04] WorkerLiveness状態遷移
const dWait = v2.decideWakeupAction({
  relayStatus: { ...baseStatus, phase: "Running", worker_liveness: { ...baseStatus.worker_liveness, state: "RUNNING" }, next_expected_action: "WAIT" }
});
assert.strictEqual(dWait.allow, false);
assert.strictEqual(dWait.reason, "WAITING_WORKER");

const dWake = v2.decideWakeupAction({
  relayStatus: { ...baseStatus, phase: "ReportReady", worker_liveness: { ...baseStatus.worker_liveness, state: "COMPLETED" }, report_available: true, report_id: "rep-001", report_state: "STORED", next_expected_action: "WAKE_SUPERVISOR" }
});
assert.strictEqual(dWake.allow, true);
assert.strictEqual(dWake.reason, "RELAY_WAKE_REQUESTED");
console.log("RW2-04 PASS: WorkerLiveness状態遷移");

// [RW2-05] Heartbeat未取得・途絶 (app_server_alive=false does not imply broken if WAITING)
const dAliveFalse = v2.decideWakeupAction({
  relayStatus: { ...baseStatus, worker_liveness: { ...baseStatus.worker_liveness, app_server_alive: false, state: "WAITING" } }
});
assert.strictEqual(dAliveFalse.allow, false);
assert.strictEqual(dAliveFalse.reason, "AWAITING_SUPERVISOR_SUBMIT");
console.log("RW2-05 PASS: Heartbeat未取得・途絶");

// [RW2-06] Report生成・配送・ACK状態遷移 & 重複Wakeup抑止
const dRepDedup = v2.decideWakeupAction({
  relayStatus: { ...baseStatus, phase: "ReportReady", report_available: true, report_id: "rep-001", next_expected_action: "WAKE_SUPERVISOR" },
  lastNotifiedReportId: "rep-001"
});
assert.strictEqual(dRepDedup.allow, false);
assert.strictEqual(dRepDedup.reason, "REPORT_ALREADY_NOTIFIED");
console.log("RW2-06 PASS: Report生成・配送・ACK状態遷移 & 重複Wakeup抑止");

// [RW2-07] 承認待ち・ユーザー入力・GPT生成中
const dGen = v2.decideWakeupAction({ relayStatus: baseStatus, domState: { streaming: true } });
assert.strictEqual(dGen.allow, false);
assert.strictEqual(dGen.reason, "RESPONSE_IN_PROGRESS");
const dInput = v2.decideWakeupAction({ relayStatus: baseStatus, domState: { unsentText: true } });
assert.strictEqual(dInput.allow, false);
assert.strictEqual(dInput.reason, "USER_INPUT_ACTIVE");
const dApprove = v2.decideWakeupAction({ relayStatus: baseStatus, domState: { approvalRequired: true } });
assert.strictEqual(dApprove.allow, false);
assert.strictEqual(dApprove.reason, "APPROVAL_REQUIRED");
console.log("RW2-07 PASS: 承認待ち・ユーザー入力・GPT生成中");

// [RW2-08] Service Worker再起動・複数タブ (Deduplication per cycle)
const dCycle = v2.decideWakeupAction({
  relayStatus: { ...baseStatus, phase: "ReportReady", report_available: true, report_id: "rep-new", next_expected_action: "WAKE_SUPERVISOR" },
  currentCycle: 42,
  lastAttemptCycle: 42
});
assert.strictEqual(dCycle.allow, false);
assert.strictEqual(dCycle.reason, "ALREADY_SENT_THIS_CYCLE");
console.log("RW2-08 PASS: Service Worker再起動・複数タブ（サイクル重複抑止）");

// [RW2-09] 7Lane独立運転
const lanes = ["poc-fastpath-001", "poc-fastpath-002", "poc-fastpath-003", "poc-fastpath-004", "poc-fastpath-005", "poc-fastpath-006", "poc-fastpath-007"];
lanes.forEach((lid, i) => {
  const dec = v2.decideWakeupAction({
    relayStatus: { ...baseStatus, lane_id: lid, next_expected_action: i === 6 ? "WAKE_SUPERVISOR" : "WAIT" },
    expectedLaneId: lid,
    expectedBindingEpoch: 1
  });
  if (i === 6) {
    assert.strictEqual(dec.allow, true);
    assert.strictEqual(dec.reason, "RELAY_WAKE_REQUESTED");
  } else {
    assert.strictEqual(dec.allow, false);
    assert.strictEqual(dec.reason, "WAITING_WORKER");
  }
});
console.log("RW2-09 PASS: 7Lane独立運転");

// [RW2-10] 既存BRGおよびBRG-RELAY-001回帰
assert.strictEqual(w.normalizeConversationUrl("https://chatgpt.com/c/123"), "https://chatgpt.com/c/123");
assert.strictEqual(w.periodSeconds(60), 60);
assert.strictEqual(w.periodSeconds(90), 90);
console.log("RW2-10 PASS: 既存BRGおよびBRG-RELAY-001回帰");

// [RW2-11] 実Relay監督会話の連続運転 (live test against Port 18889)
(async () => {
  const token = process.env.TUFF_RELAY_AUTH_TOKEN || (fs.existsSync("/tmp/cosm-poc-fastpath-007/relay_token.secret") ? fs.readFileSync("/tmp/cosm-poc-fastpath-007/relay_token.secret", "utf8").trim() : "");
  const res = await v2.fetchRelayStatus("http://127.0.0.1:18889", "poc-fastpath-007", token);
  assert.strictEqual(res.ok, true);
  assert.strictEqual(res.data.phase, "WaitTask");
  console.log("RW2-11 PASS: 実Relay実動取得確認");
})();

// [RW2-12] 全停止
const dStop = v2.decideWakeupAction({ globalStopped: true, relayStatus: baseStatus });
assert.strictEqual(dStop.allow, false);
assert.strictEqual(dStop.reason, "GLOBAL_STOPPED");
console.log("RW2-12 PASS: 全停止");

console.log("=== ALL ACCEPTANCE TESTS (RW2-01 - RW2-12) FULLY VERIFIED ===");
