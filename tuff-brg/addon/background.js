importScripts("wakeup.js", "wakeup_v2.js");

const WS_URL = "ws://127.0.0.1:8787";
const MENU_ID = "tuff-register-fact";
const RELAY_RECORDS_KEY = "TUFF_RELAY_CONVERSATIONS";
const RELAY_STOPPED_KEY = "TUFF_RELAY_STOPPED";
const RELAY_ENDPOINT_KEY = "TUFF_RELAY_ENDPOINT";
const RELAY_AUTH_TOKEN_KEY = "TUFF_RELAY_AUTH_TOKEN";
const RELAY_ALARM_PREFIX = "tuff-relay-wakeup:";
const RELAY_SEND_PATH_VERSION = 2;

function normalizeTag(input) {
  const s = String(input || "")
    .toLowerCase()
    .trim()
    .replace(/[^a-z0-9\u3040-\u30ff\u3400-\u9fff]+/g, "-")
    .replace(/-+/g, "-")
    .replace(/^-|-$/g, "");
  return s.slice(0, 64) || "fact";
}

function parseSelection(text) {
  const raw = String(text || "").trim();
  if (!raw) return null;
  if (raw.includes("\t")) {
    const [tag, ...rest] = raw.split("\t");
    const value = rest.join("\t").trim();
    if (value) return { tag: normalizeTag(tag), value };
  }
  if (raw.includes("=")) {
    const idx = raw.indexOf("=");
    const tag = raw.slice(0, idx).trim();
    const value = raw.slice(idx + 1).trim();
    if (value) return { tag: normalizeTag(tag), value };
  }
  const value = raw.replace(/\s+/g, " ").trim();
  const head = value.slice(0, 18);
  return { tag: normalizeTag(head), value };
}

function sendProposeFact(payload) {
  return new Promise((resolve, reject) => {
    let settled = false;
    let ws;
    try {
      ws = new WebSocket(WS_URL);
    } catch (e) {
      reject(e);
      return;
    }

    const timer = setTimeout(() => {
      if (settled) return;
      settled = true;
      try { ws.close(); } catch (_) {}
      reject(new Error("WebSocket timeout"));
    }, 2500);

    ws.onopen = () => {
      ws.send(JSON.stringify({
        type: "ProposeFact",
        id: crypto.randomUUID(),
        ts: new Date().toISOString(),
        payload
      }));
      setTimeout(() => {
        if (settled) return;
        settled = true;
        clearTimeout(timer);
        try { ws.close(); } catch (_) {}
        resolve();
      }, 180);
    };

    ws.onerror = (err) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      reject(err);
    };
  });
}

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: MENU_ID,
    title: "TUFF: Register as Fact",
    contexts: ["selection"]
  });
});

chrome.contextMenus.onClicked.addListener(async (info) => {
  if (info.menuItemId !== MENU_ID) return;
  const parsed = parseSelection(info.selectionText || "");
  if (!parsed) return;
  try {
    await sendProposeFact(parsed);
  } catch (e) {
    console.warn("TUFF propose failed", e);
  }
});

function storageGet(keys) { return new Promise((resolve) => chrome.storage.local.get(keys, resolve)); }
function storageSet(value) { return new Promise((resolve) => chrome.storage.local.set(value, resolve)); }

async function relayConfig() {
  const data = await storageGet([RELAY_ENDPOINT_KEY, RELAY_AUTH_TOKEN_KEY]);
  return {
    endpoint: data[RELAY_ENDPOINT_KEY] || TUFFRelayV2.DEFAULT_STATUS_ENDPOINT,
    token: data[RELAY_AUTH_TOKEN_KEY] || ""
  };
}

async function relayRecords() {
  const result = await storageGet([RELAY_RECORDS_KEY]);
  const records = Array.isArray(result[RELAY_RECORDS_KEY]) ? result[RELAY_RECORDS_KEY] : [];
  let migrated = false;
  const next = records.map((record) => {
    let rec = { ...record };
    if (!rec.laneId) {
      rec.laneId = TUFFRelayV2.DEFAULT_LANE;
      migrated = true;
    }
    if (rec.bindingEpoch === undefined) {
      rec.bindingEpoch = 1;
      migrated = true;
    }
    if (rec.sendPathVersion !== RELAY_SEND_PATH_VERSION) {
      rec.sendPathVersion = RELAY_SEND_PATH_VERSION;
      migrated = true;
    }
    return rec;
  });
  if (migrated) await storageSet({ [RELAY_RECORDS_KEY]: next });
  return next;
}

async function scheduleRelay(record) {
  if (!record || !record.conversationId) return;
  await chrome.alarms.clear(RELAY_ALARM_PREFIX + record.conversationId);
  chrome.alarms.create(RELAY_ALARM_PREFIX + record.conversationId, { periodInMinutes: TUFFRelayWakeup.periodSeconds(record.periodSeconds) / 60 });
}

async function restoreRelayAlarms() {
  const state = await storageGet([RELAY_STOPPED_KEY]);
  if (state[RELAY_STOPPED_KEY] === true) return;
  const records = await relayRecords();
  await Promise.all(records.filter((r) => r.enabled !== false).map(scheduleRelay));
}

async function relayRegister(sender, requested) {
  const normalized = TUFFRelayWakeup.normalizeConversationUrl((requested && requested.url) || (sender.tab && sender.tab.url));
  if (!normalized) return { ok: false, reason: "CONVERSATION_UNKNOWN" };
  const conversationId = TUFFRelayWakeup.conversationIdFromUrl(normalized);
  const laneId = (requested && requested.laneId) ? String(requested.laneId).trim() : TUFFRelayV2.DEFAULT_LANE;
  const bindingEpoch = (requested && typeof requested.bindingEpoch === "number") ? requested.bindingEpoch : 1;
  const records = await relayRecords();
  const current = records.find((r) => r.conversationId === conversationId) || {
    conversationId,
    url: normalized,
    laneId,
    bindingEpoch,
    enabled: true,
    periodSeconds: 60,
    lastAttemptAt: 0,
    lastAttemptCycle: -1,
    lastConfirmedAt: 0,
    lastNotifiedReportId: null,
    lastRelayStatus: null,
    lastRelayStatusFetchedAt: 0,
    lastSkipReason: "",
    sendPathVersion: RELAY_SEND_PATH_VERSION
  };
  current.url = normalized;
  current.laneId = laneId;
  current.bindingEpoch = bindingEpoch;
  current.enabled = true;
  current.periodSeconds = TUFFRelayWakeup.periodSeconds(requested && requested.periodSeconds);
  const next = records.filter((r) => r.conversationId !== conversationId).concat(current);
  await storageSet({ [RELAY_RECORDS_KEY]: next, [RELAY_STOPPED_KEY]: false });
  await scheduleRelay(current);
  return { ok: true, record: current };
}

async function relayUnregister(conversationId) {
  const records = await relayRecords();
  await storageSet({ [RELAY_RECORDS_KEY]: records.filter((r) => r.conversationId !== conversationId) });
  await chrome.alarms.clear(RELAY_ALARM_PREFIX + conversationId);
  return { ok: true };
}

async function relayStopAll() {
  await storageSet({ [RELAY_STOPPED_KEY]: true });
  const alarms = await chrome.alarms.getAll();
  await Promise.all(alarms.filter((a) => a.name.startsWith(RELAY_ALARM_PREFIX)).map((a) => chrome.alarms.clear(a.name)));
  return { ok: true };
}

async function relayResumeAll() {
  await storageSet({ [RELAY_STOPPED_KEY]: false });
  await restoreRelayAlarms();
  return { ok: true };
}

async function probeRelayRecords(records) {
  const tabs = await chrome.tabs.query({});
  return Promise.all(records.map(async (record) => {
    const target = tabs.find((tab) => TUFFRelayWakeup.conversationIdFromUrl(tab.url) === record.conversationId);
    if (!target || !target.id) return { conversationId: record.conversationId, status: "TARGET_TAB_UNAVAILABLE" };
    return new Promise((resolve) => {
      chrome.tabs.sendMessage(target.id, { type: "TUFF_RELAY_PROBE" }, (response) => {
        if (chrome.runtime.lastError) {
          resolve({ conversationId: record.conversationId, status: "CONTENT_SCRIPT_UNAVAILABLE", tabId: target.id, url: target.url });
          return;
        }
        const status = response && response.loaded ? (response.boosterLoaded ? "CONTENT_SCRIPT_LOADED" : "WAKEUP_ONLY_NO_BOOSTER") : "CONTENT_SCRIPT_INVALID";
        resolve({
          conversationId: record.conversationId,
          status,
          tabId: target.id,
          url: target.url,
          marker: response && response.marker,
          domState: response && response.domState
        });
      });
    });
  }));
}

async function handleRelayAlarm(alarm) {
  if (!alarm || !alarm.name.startsWith(RELAY_ALARM_PREFIX)) return;
  const conversationId = alarm.name.slice(RELAY_ALARM_PREFIX.length);
  const state = await storageGet([RELAY_STOPPED_KEY]);
  if (state[RELAY_STOPPED_KEY] === true) return;
  const records = await relayRecords();
  const record = records.find((r) => r.conversationId === conversationId);
  if (!record || record.enabled === false) return;

  const nowMs = Date.now();
  const cycle = TUFFRelayWakeup.currentCycle(nowMs, record.periodSeconds);

  // 1. Fetch Authoritative Relay Status (Schema v2)
  const cfg = await relayConfig();
  const laneId = record.laneId || TUFFRelayV2.DEFAULT_LANE;
  const fetchRes = await TUFFRelayV2.fetchRelayStatus(cfg.endpoint, laneId, cfg.token);

  if (!fetchRes.ok) {
    record.lastSkipReason = `STATUS_FETCH_FAILED:${fetchRes.error}`;
    record.lastRelayStatus = null;
    await storageSet({ [RELAY_RECORDS_KEY]: records });
    return;
  }

  const relayStatus = fetchRes.data;
  record.lastRelayStatus = relayStatus;
  record.lastRelayStatusFetchedAt = nowMs;

  // 2. Query target tab DOM state
  const tabs = await chrome.tabs.query({});
  const target = tabs.find((tab) => TUFFRelayWakeup.conversationIdFromUrl(tab.url) === conversationId);
  if (!target || !target.id) {
    record.lastSkipReason = "TARGET_TAB_UNAVAILABLE";
    await storageSet({ [RELAY_RECORDS_KEY]: records });
    return;
  }

  const probe = await new Promise((resolve) => {
    chrome.tabs.sendMessage(target.id, { type: "TUFF_RELAY_PROBE" }, (resp) => {
      if (chrome.runtime.lastError) {
        resolve({ ok: false, reason: "CONTENT_SCRIPT_UNAVAILABLE" });
      } else {
        resolve({ ok: true, resp });
      }
    });
  });

  if (!probe.ok) {
    record.lastSkipReason = probe.reason;
    await storageSet({ [RELAY_RECORDS_KEY]: records });
    return;
  }

  const domState = (probe.resp && probe.resp.domState) || {};

  // 3. Evaluate Decision Contract
  const decision = TUFFRelayV2.decideWakeupAction({
    globalStopped: state[RELAY_STOPPED_KEY] === true,
    conversationEnabled: record.enabled !== false,
    relayStatus,
    expectedLaneId: laneId,
    expectedBindingEpoch: record.bindingEpoch,
    nowMs,
    statusFetchedAtMs: nowMs,
    domState,
    currentCycle: cycle,
    lastAttemptCycle: record.lastAttemptCycle,
    lastNotifiedReportId: record.lastNotifiedReportId
  });

  if (!decision.allow) {
    record.lastSkipReason = decision.reason;
    await storageSet({ [RELAY_RECORDS_KEY]: records });
    return;
  }

  // 4. Send Wakeup via Content Script
  record.lastAttemptCycle = cycle;
  record.lastAttemptAt = new Date().toISOString();
  record.lastSkipReason = "AWAITING_CONTENT_CONFIRMATION";
  await storageSet({ [RELAY_RECORDS_KEY]: records });

  chrome.tabs.sendMessage(
    target.id,
    {
      type: "TUFF_RELAY_WAKEUP",
      conversationId,
      text: TUFFRelayWakeup.MESSAGE,
      periodSeconds: record.periodSeconds
    },
    (response) => {
      if (chrome.runtime.lastError) {
        record.lastSkipReason = "CONTENT_SCRIPT_UNAVAILABLE";
        storageSet({ [RELAY_RECORDS_KEY]: records });
        return;
      }
      if (response && response.sent === true && response.confirmed === true) {
        record.lastConfirmedAt = new Date().toISOString();
        record.lastSkipReason = "";
        if (decision.reportId) {
          record.lastNotifiedReportId = decision.reportId;
        }
      } else {
        record.lastSkipReason = (response && response.reason) || "SEND_RESULT_UNKNOWN";
      }
      storageSet({ [RELAY_RECORDS_KEY]: records });
    }
  );
}

chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  (async () => {
    if (!message || typeof message.type !== "string") return;
    if (message.type === "TUFF_RELAY_REGISTER") return relayRegister(sender, message);
    if (message.type === "TUFF_RELAY_UNREGISTER") return relayUnregister(message.conversationId);
    if (message.type === "TUFF_RELAY_STOP_ALL") return relayStopAll();
    if (message.type === "TUFF_RELAY_RESUME_ALL") return relayResumeAll();
    if (message.type === "TUFF_RELAY_CONFIG_SET") {
      await storageSet({
        [RELAY_ENDPOINT_KEY]: message.endpoint,
        [RELAY_AUTH_TOKEN_KEY]: message.token
      });
      return { ok: true };
    }
    if (message.type === "TUFF_RELAY_CONFIG_GET") {
      return await relayConfig();
    }
    if (message.type === "TUFF_RELAY_STATE") {
      const result = await storageGet([RELAY_STOPPED_KEY]);
      const records = await relayRecords();
      const cfg = await relayConfig();
      return {
        records,
        stopped: result[RELAY_STOPPED_KEY] === true,
        config: cfg,
        sendPath: "CHATGPT_COMPOSER_CLICK_V1",
        probes: await probeRelayRecords(records)
      };
    }
    return undefined;
  })()
    .then((result) => sendResponse(result || { ok: true }))
    .catch((error) => sendResponse({ ok: false, reason: String(error && error.message || error) }));
  return true;
});

chrome.alarms.onAlarm.addListener(handleRelayAlarm);
chrome.runtime.onStartup.addListener(restoreRelayAlarms);
restoreRelayAlarms();
