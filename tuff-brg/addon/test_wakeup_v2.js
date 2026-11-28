function assertDeep(a, b) { assert.strictEqual(JSON.stringify(a), JSON.stringify(b)); }
const assert = require("assert");
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const context = { URL, console, fetch: globalThis.fetch };
context.globalThis = context;
vm.runInNewContext(fs.readFileSync(path.join(__dirname, "wakeup_v2.js"), "utf8"), context);
const v2 = context.TUFFRelayV2;

console.log("Testing RelayStatusValidator...");

// Valid Schema v2
const validStatus = {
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

assert.strictEqual(v2.validateRelayStatus(validStatus, "poc-fastpath-007", 1).ok, true);

// RW2-02: 状態取得失敗・旧Schema・不明フィールド
assert.strictEqual(v2.validateRelayStatus(null).ok, false);
assert.strictEqual(v2.validateRelayStatus({ schema_version: 1 }).reason, "SCHEMA_VERSION_MISMATCH");
assert.strictEqual(v2.validateRelayStatus({ schema_version: 2 }).reason, "LANE_ID_MISSING");
assert.strictEqual(v2.validateRelayStatus({ ...validStatus, worker_liveness: { state: "INVALID" } }).reason, "INVALID_WORKER_STATE");
assert.strictEqual(v2.validateRelayStatus({ ...validStatus, report_state: "INVALID" }).reason, "INVALID_REPORT_STATE");
assert.strictEqual(v2.validateRelayStatus({ ...validStatus, next_expected_action: "INVALID" }).reason, "INVALID_NEXT_EXPECTED_ACTION");

// RW2-03: Lane不一致・Binding Epoch変更
assert.strictEqual(v2.validateRelayStatus(validStatus, "poc-fastpath-001", 1).reason, "LANE_ID_MISMATCH");
assert.strictEqual(v2.validateRelayStatus(validStatus, "poc-fastpath-007", 2).reason, "BINDING_EPOCH_MISMATCH");

// RW2-04 & RW2-06 & RW2-07: Decision Engine tests
console.log("Testing WakeupController Decision Engine...");

// Global Stop
assertDeep(v2.decideWakeupAction({ globalStopped: true, relayStatus: validStatus }), {
  allow: false,
  reason: "GLOBAL_STOPPED"
});

// Conversation Disabled
assertDeep(v2.decideWakeupAction({ conversationEnabled: false, relayStatus: validStatus }), {
  allow: false,
  reason: "CONVERSATION_DISABLED"
});

// Invalid / Stale Status
assertDeep(v2.decideWakeupAction({ relayStatus: { schema_version: 1 } }), {
  allow: false,
  reason: "STATUS_SCHEMA_VERSION_MISMATCH"
});
assertDeep(v2.decideWakeupAction({
  relayStatus: validStatus,
  nowMs: 200000,
  statusFetchedAtMs: 10000
}), {
  allow: false,
  reason: "STATUS_STALE"
});

// FR03 Suppression: Response in progress (generating/streaming)
assertDeep(v2.decideWakeupAction({
  relayStatus: validStatus,
  domState: { streaming: true }
}), {
  allow: false,
  reason: "RESPONSE_IN_PROGRESS"
});

// FR03 Suppression: User editing composer
assertDeep(v2.decideWakeupAction({
  relayStatus: validStatus,
  domState: { unsentText: true }
}), {
  allow: false,
  reason: "USER_INPUT_ACTIVE"
});

// FR03 Suppression: Approval required
assertDeep(v2.decideWakeupAction({
  relayStatus: {
    ...validStatus,
    worker_liveness: { ...validStatus.worker_liveness, state: "APPROVAL_REQUIRED" },
    next_expected_action: "HUMAN_APPROVAL"
  }
}), {
  allow: false,
  reason: "APPROVAL_REQUIRED"
});

// Authoritative Actions:
// WaitTask / SUBMIT_NEXT_TASK -> must NOT auto-wake and must NOT auto-submit!
assertDeep(v2.decideWakeupAction({
  relayStatus: validStatus, // next_expected_action: SUBMIT_NEXT_TASK
}), {
  allow: false,
  reason: "AWAITING_SUPERVISOR_SUBMIT"
});

// Running / WAIT -> must WAIT
assertDeep(v2.decideWakeupAction({
  relayStatus: {
    ...validStatus,
    phase: "Running",
    worker_liveness: { ...validStatus.worker_liveness, state: "RUNNING" },
    next_expected_action: "WAIT"
  }
}), {
  allow: false,
  reason: "WAITING_WORKER"
});

// ReportReady / WAKE_SUPERVISOR -> ALLOW!
assertDeep(v2.decideWakeupAction({
  relayStatus: {
    ...validStatus,
    phase: "ReportReady",
    worker_liveness: { ...validStatus.worker_liveness, state: "COMPLETED" },
    report_available: true,
    report_id: "rep-001",
    report_state: "STORED",
    next_expected_action: "WAKE_SUPERVISOR"
  }
}), {
  allow: true,
  reason: "RELAY_WAKE_REQUESTED",
  reportId: "rep-001",
  action: "WAKE_SUPERVISOR"
});

// Deduplication: same report already notified -> suppress!
assertDeep(v2.decideWakeupAction({
  relayStatus: {
    ...validStatus,
    phase: "ReportReady",
    worker_liveness: { ...validStatus.worker_liveness, state: "COMPLETED" },
    report_available: true,
    report_id: "rep-001",
    report_state: "STORED",
    next_expected_action: "WAKE_SUPERVISOR"
  },
  lastNotifiedReportId: "rep-001"
}), {
  allow: false,
  reason: "REPORT_ALREADY_NOTIFIED"
});

// Deduplication: cycle already attempted -> suppress!
assertDeep(v2.decideWakeupAction({
  relayStatus: {
    ...validStatus,
    phase: "ReportReady",
    worker_liveness: { ...validStatus.worker_liveness, state: "COMPLETED" },
    report_available: true,
    report_id: "rep-002",
    report_state: "STORED",
    next_expected_action: "WAKE_SUPERVISOR"
  },
  currentCycle: 10,
  lastAttemptCycle: 10
}), {
  allow: false,
  reason: "ALREADY_SENT_THIS_CYCLE"
});

console.log("ALL wakeup_v2 tests passed!");

console.log("Testing 7-Lane Independence Simulation...");
const lanes = [
  "poc-fastpath-001",
  "poc-fastpath-002",
  "poc-fastpath-003",
  "poc-fastpath-004",
  "poc-fastpath-005",
  "poc-fastpath-006",
  "poc-fastpath-007"
];

// Verify each lane has independent status and decision mapping
const statuses = {};
lanes.forEach((laneId, idx) => {
  // Give each lane distinct mock state
  const isRunning = idx === 3; // lane-004 is Running
  const hasReport = idx === 6; // lane-007 has ReportReady
  statuses[laneId] = {
    schema_version: 2,
    lane_id: laneId,
    phase: isRunning ? "Running" : (hasReport ? "ReportReady" : "WaitTask"),
    binding_epoch: 1,
    active_task: isRunning ? `TASK-004` : null,
    pending_report: hasReport ? `rep-007` : null,
    is_decision_required: false,
    pause_requested: false,
    execution_substate: "Executing",
    worker_liveness: {
      state: isRunning ? "RUNNING" : (hasReport ? "COMPLETED" : "WAITING"),
      app_server_alive: isRunning,
      app_server_connection_generation: 1,
      last_heartbeat_at: isRunning ? Date.now() : null,
      heartbeat_age_ms: isRunning ? 100 : null,
      current_task_id: isRunning ? `TASK-004` : null,
      active_turn_id: isRunning ? `turn-004` : null,
      last_event_at: null,
      last_progress_at: null,
      pending_approval_count: 0,
      blocked_reason: null
    },
    report_available: hasReport,
    report_id: hasReport ? `rep-007` : null,
    report_state: hasReport ? "STORED" : "ACKED",
    next_expected_action: isRunning ? "WAIT" : (hasReport ? "WAKE_SUPERVISOR" : "SUBMIT_NEXT_TASK")
  };
});

// Run decision evaluation across all 7 lanes independently
lanes.forEach((laneId, idx) => {
  const dec = v2.decideWakeupAction({
    relayStatus: statuses[laneId],
    expectedLaneId: laneId,
    expectedBindingEpoch: 1
  });

  if (laneId === "poc-fastpath-004") {
    assert.strictEqual(dec.allow, false);
    assert.strictEqual(dec.reason, "WAITING_WORKER");
  } else if (laneId === "poc-fastpath-007") {
    assert.strictEqual(dec.allow, true);
    assert.strictEqual(dec.reason, "RELAY_WAKE_REQUESTED");
    assert.strictEqual(dec.reportId, "rep-007");
  } else {
    assert.strictEqual(dec.allow, false);
    assert.strictEqual(dec.reason, "AWAITING_SUPERVISOR_SUBMIT");
  }
});

console.log("7-Lane Independence Simulation PASSED: 0 crosstalk, 100% isolated decision!");

console.log("Testing live fetchRelayStatus against Port 18889...");
(async () => {
  const token = process.env.TUFF_RELAY_AUTH_TOKEN || (fs.existsSync("/tmp/cosm-poc-fastpath-007/relay_token.secret") ? fs.readFileSync("/tmp/cosm-poc-fastpath-007/relay_token.secret", "utf8").trim() : "");
  const res = await v2.fetchRelayStatus("http://127.0.0.1:18889", "poc-fastpath-007", token);
  assert.strictEqual(res.ok, true, `fetch failed: ${res.error}`);
  assert.strictEqual(res.data.schema_version, 2);
  assert.strictEqual(res.data.lane_id, "poc-fastpath-007");
  assert.strictEqual(res.data.phase, "WaitTask");
  assert.strictEqual(res.data.next_expected_action, "SUBMIT_NEXT_TASK");

  const val = v2.validateRelayStatus(res.data, "poc-fastpath-007", 1);
  assert.strictEqual(val.ok, true);

  const dec = v2.decideWakeupAction({
    relayStatus: res.data,
    expectedLaneId: "poc-fastpath-007",
    expectedBindingEpoch: 1
  });
  assert.strictEqual(dec.allow, false);
  assert.strictEqual(dec.reason, "AWAITING_SUPERVISOR_SUBMIT");
  console.log("Live fetchRelayStatus against local Relay PASSED!");
})();
