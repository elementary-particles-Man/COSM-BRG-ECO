// TUFF Relay Schema v2 Status Provider, Validator, and Wakeup Decision Engine
(function (root) {
  "use strict";

  const DEFAULT_STATUS_ENDPOINT = "http://127.0.0.1:18889";
  const DEFAULT_LANE = "poc-fastpath-007";
  const MAX_STALENESS_MS = 180000; // 3 minutes staleness threshold if timestamp present

  // 1. RelayStatusValidator
  function validateRelayStatus(status, expectedLaneId, expectedBindingEpoch) {
    if (!status || typeof status !== "object") {
      return { ok: false, reason: "STATUS_NULL_OR_NOT_OBJECT" };
    }
    if (status.schema_version !== 2) {
      return { ok: false, reason: "SCHEMA_VERSION_MISMATCH" };
    }
    if (!status.lane_id || typeof status.lane_id !== "string") {
      return { ok: false, reason: "LANE_ID_MISSING" };
    }
    if (expectedLaneId && status.lane_id !== expectedLaneId) {
      return { ok: false, reason: "LANE_ID_MISMATCH" };
    }
    if (typeof status.binding_epoch !== "number") {
      return { ok: false, reason: "BINDING_EPOCH_MISSING" };
    }
    if (expectedBindingEpoch !== undefined && expectedBindingEpoch !== null && status.binding_epoch !== expectedBindingEpoch) {
      return { ok: false, reason: "BINDING_EPOCH_MISMATCH" };
    }
    if (!status.phase || typeof status.phase !== "string") {
      return { ok: false, reason: "PHASE_MISSING" };
    }
    if (!status.worker_liveness || typeof status.worker_liveness !== "object") {
      return { ok: false, reason: "WORKER_LIVENESS_MISSING" };
    }
    const wl = status.worker_liveness;
    const validWorkerStates = ["RUNNING", "WAITING", "BLOCKED", "APPROVAL_REQUIRED", "COMPLETED", "UNKNOWN"];
    if (!validWorkerStates.includes(wl.state)) {
      return { ok: false, reason: "INVALID_WORKER_STATE" };
    }
    const validReportStates = ["NOT_GENERATED", "GENERATING", "STORED", "DELIVERY_PENDING", "DELIVERY_FAILED", "ACK_PENDING", "ACKED", "UNKNOWN"];
    if (status.report_state && !validReportStates.includes(status.report_state)) {
      return { ok: false, reason: "INVALID_REPORT_STATE" };
    }
    const validActions = ["WAIT", "WAKE_SUPERVISOR", "FETCH_REPORT", "ACK_REPORT", "SUBMIT_NEXT_TASK", "HUMAN_APPROVAL", "RECONCILE", "STOP", "UNKNOWN"];
    if (status.next_expected_action && !validActions.includes(status.next_expected_action)) {
      return { ok: false, reason: "INVALID_NEXT_EXPECTED_ACTION" };
    }
    return { ok: true, status };
  }

  // 2. RelayStatusProvider (Read-only fetch)
  async function fetchRelayStatus(endpointUrl, laneId, authToken) {
    const base = (endpointUrl || DEFAULT_STATUS_ENDPOINT).replace(/\/+$/, "");
    const targetLane = laneId || DEFAULT_LANE;
    const url = `${base}/status?lane_id=${encodeURIComponent(targetLane)}`;
    const headers = { Accept: "application/json" };
    if (authToken && typeof authToken === "string" && authToken.trim()) {
      headers["Authorization"] = `Bearer ${authToken.trim()}`;
    }

    try {
      const resp = await fetch(url, { method: "GET", headers, cache: "no-store" });
      if (!resp.ok) {
        return { ok: false, error: `HTTP_${resp.status}` };
      }
      const data = await resp.json();
      return { ok: true, data };
    } catch (e) {
      return { ok: false, error: String(e && e.message || e) };
    }
  }

  // 3. WakeupController Decision Logic
  // Contract Priority:
  // 1. GLOBAL_STOP
  // 2. CONVERSATION_DISABLED
  // 3. INVALID_OR_STALE_STATUS
  // 4. LANE_BINDING_MISMATCH
  // 5. EXISTING_FR03_SUPPRESSION
  // 6. EXISTING_FR04_DEDUPLICATION
  // 7. RELAY_AUTHORITATIVE_ACTION
  function decideWakeupAction(params) {
    const p = params || {};

    // 1. GLOBAL_STOP
    if (p.globalStopped) {
      return { allow: false, reason: "GLOBAL_STOPPED" };
    }

    // 2. CONVERSATION_DISABLED
    if (p.conversationEnabled === false) {
      return { allow: false, reason: "CONVERSATION_DISABLED" };
    }

    // 3. INVALID_OR_STALE_STATUS
    const statusVal = validateRelayStatus(p.relayStatus, p.expectedLaneId, p.expectedBindingEpoch);
    if (!statusVal.ok) {
      return { allow: false, reason: `STATUS_${statusVal.reason}` };
    }
    const status = statusVal.status;

    // Check freshness if fetchedAtMs provided
    if (p.nowMs && p.statusFetchedAtMs && (p.nowMs - p.statusFetchedAtMs > MAX_STALENESS_MS)) {
      return { allow: false, reason: "STATUS_STALE" };
    }

    // 5. EXISTING_FR03_SUPPRESSION (Composer/DOM state: generating, editing, composing, etc.)
    const domState = p.domState || {};
    if (domState.generating || domState.thinking || domState.streaming) {
      return { allow: false, reason: "RESPONSE_IN_PROGRESS" };
    }
    if (domState.editing || domState.unsentText) {
      return { allow: false, reason: "USER_INPUT_ACTIVE" };
    }
    if (domState.imeComposing) {
      return { allow: false, reason: "IME_COMPOSING" };
    }
    if (domState.approvalRequired || status.worker_liveness.state === "APPROVAL_REQUIRED" || status.next_expected_action === "HUMAN_APPROVAL") {
      return { allow: false, reason: "APPROVAL_REQUIRED" };
    }
    if (domState.communicationUnknown) {
      return { allow: false, reason: "SEND_STATE_UNKNOWN" };
    }
    if (domState.sendPathAllowed === false) {
      return { allow: false, reason: "BLOCKED_SEND_PATH" };
    }

    // 6. EXISTING_FR04_DEDUPLICATION (Cycle deduplication & Report notification deduplication)
    if (p.lastAttemptCycle !== undefined && p.currentCycle !== undefined && p.lastAttemptCycle === p.currentCycle) {
      return { allow: false, reason: "ALREADY_SENT_THIS_CYCLE" };
    }
    if (status.report_id && p.lastNotifiedReportId && status.report_id === p.lastNotifiedReportId) {
      return { allow: false, reason: "REPORT_ALREADY_NOTIFIED" };
    }

    // 7. RELAY_AUTHORITATIVE_ACTION
    const action = status.next_expected_action;
    switch (action) {
      case "WAKE_SUPERVISOR":
        return {
          allow: true,
          reason: "RELAY_WAKE_REQUESTED",
          reportId: status.report_id || null,
          action: "WAKE_SUPERVISOR"
        };
      case "WAIT":
        return { allow: false, reason: "WAITING_WORKER" };
      case "SUBMIT_NEXT_TASK":
        // WaitTask: waiting for human / supervisor GPT decision to submit next task.
        // Auto-generation is forbidden.
        return { allow: false, reason: "AWAITING_SUPERVISOR_SUBMIT" };
      case "ACK_REPORT":
      case "FETCH_REPORT":
        // Supervisor needs to fetch/ack report, wake supervisor if report not notified yet
        if (status.report_available && status.report_id && status.report_id !== p.lastNotifiedReportId) {
          return {
            allow: true,
            reason: "RELAY_REPORT_READY",
            reportId: status.report_id,
            action: action
          };
        }
        return { allow: false, reason: "REPORT_ALREADY_HANDLED" };
      case "RECONCILE":
        return { allow: false, reason: "RECONCILE_IN_PROGRESS" };
      case "STOP":
        return { allow: false, reason: "LANE_STOPPED" };
      default:
        return { allow: false, reason: "HOLD" };
    }
  }

  root.TUFFRelayV2 = Object.freeze({
    DEFAULT_STATUS_ENDPOINT,
    DEFAULT_LANE,
    MAX_STALENESS_MS,
    validateRelayStatus,
    fetchRelayStatus,
    decideWakeupAction
  });

})(typeof globalThis !== "undefined" ? globalThis : self);
