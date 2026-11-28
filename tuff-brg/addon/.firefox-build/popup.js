(function () {
  const BUILD_TAG = "popup-20261129-v2";
  console.info("[TUFF popup]", BUILD_TAG);
  const DEFAULT_BASE = "http://127.0.0.1:8787";
  const PAUSE_KEY = "TUFF_ADDON_PAUSED";
  const FALLBACK_BASES = [
    "http://127.0.0.1:8787",
    "http://localhost:8787",
  ];
  const sendRuntime = (message) => new Promise((resolve) => chrome.runtime.sendMessage(message, resolve));
  const currentTab = () => new Promise((resolve) => chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => resolve(tabs && tabs[0])));

  function normalizeBase(raw) {
    if (typeof raw !== "string") return DEFAULT_BASE;
    const t = raw.trim();
    if (!t) return DEFAULT_BASE;
    return t.replace(/\/+$/, "");
  }

  function getBase() {
    return new Promise((resolve) => {
      if (typeof chrome === "undefined" || !chrome.storage || !chrome.storage.local) {
        resolve(DEFAULT_BASE);
        return;
      }
      chrome.storage.local.get(["TUFF_WEB_BASE"], (res) => {
        resolve(normalizeBase(res && res.TUFF_WEB_BASE));
      });
    });
  }

  function getPaused() {
    return new Promise((resolve) => {
      if (typeof chrome === "undefined" || !chrome.storage || !chrome.storage.local) {
        resolve(false);
        return;
      }
      chrome.storage.local.get([PAUSE_KEY], (res) => {
        resolve(Boolean(res && res[PAUSE_KEY]));
      });
    });
  }

  function setPaused(value) {
    return new Promise((resolve) => {
      chrome.storage.local.set({ [PAUSE_KEY]: Boolean(value) }, resolve);
    });
  }

  async function openHistory() {
    const base = await getBase();
    chrome.tabs.create({ url: `${base}/history` });
  }

  async function fetchPending() {
    const base = await getBase();
    const tryUrls = [base, ...FALLBACK_BASES].filter((v, i, a) => a.indexOf(v) === i);
    let lastErr = null;
    for (const b of tryUrls) {
      try {
        const resp = await fetch(`${b}/facts/pending`, { cache: "no-store" });
        if (resp.ok) return await resp.json();
      } catch (e) {
        lastErr = e;
      }
    }
    throw lastErr || new Error("Failed to fetch pending facts");
  }

  function renderList(items) {
    const list = document.getElementById("list");
    list.innerHTML = "";
    if (!Array.isArray(items) || items.length === 0) {
      const empty = document.createElement("div");
      empty.className = "muted";
      empty.textContent = "pending はありません";
      list.appendChild(empty);
      return;
    }

    items.forEach((item) => {
      const card = document.createElement("div");
      card.className = "item";

      const tag = document.createElement("div");
      tag.className = "tag";
      tag.textContent = item.tag || "(no-tag)";

      const val = document.createElement("div");
      val.className = "val";
      val.textContent = item.value || "";

      card.append(tag, val);
      list.appendChild(card);
    });
  }

  function renderPauseUi(paused) {
    const btn = document.getElementById("pause-toggle");
    const status = document.getElementById("pause-status");
    if (btn) {
      btn.textContent = paused ? "再開" : "一時停止";
      btn.className = paused ? "btn ok" : "btn warn";
    }
    if (status) {
      status.textContent = paused ? "状態: 一時停止中" : "状態: 稼働中";
    }
  }

  async function load() {
    try {
      const items = await fetchPending();
      renderList(items);
    } catch (_) {
      renderList([]);
    }
  }

  async function loadRelay() {
    const tab = await currentTab();
    const conversationId = TUFFRelayWakeup.conversationIdFromUrl(tab && tab.url);
    const state = await sendRuntime({ type: "TUFF_RELAY_STATE" });
    const records = state.records || [];
    const record = records.find((r) => r.conversationId === conversationId);

    document.getElementById("relay-current").textContent = conversationId
      ? `現在会話: ${conversationId}`
      : "現在会話: 未登録（ChatGPT会話URLで登録）";

    document.getElementById("relay-toggle").textContent =
      record && record.enabled !== false ? "この会話を解除" : "この会話を登録";

    if (record) {
      document.getElementById("relay-period").value = String(record.periodSeconds || 60);
      if (record.laneId) {
        document.getElementById("relay-lane").value = record.laneId;
      }
    }

    // Render FR-12 Relay State
    const relayStatus = record && record.lastRelayStatus;
    if (relayStatus) {
      document.getElementById("v2-lane").textContent = relayStatus.lane_id || "-";
      document.getElementById("v2-epoch").textContent = String(relayStatus.binding_epoch || 1);
      document.getElementById("v2-phase").textContent = relayStatus.phase || "-";

      const wl = relayStatus.worker_liveness || {};
      const hbStr = wl.heartbeat_age_ms !== null && wl.heartbeat_age_ms !== undefined
        ? `${Math.round(wl.heartbeat_age_ms / 1000)}s前`
        : "未計測";
      document.getElementById("v2-worker-state").textContent = wl.state || "UNKNOWN";
      document.getElementById("v2-hb-age").textContent = hbStr;

      document.getElementById("v2-report-state").textContent = relayStatus.report_state || "-";
      document.getElementById("v2-report-id").textContent = relayStatus.report_id || "なし";

      const actEl = document.getElementById("v2-next-action");
      const act = relayStatus.next_expected_action || "UNKNOWN";
      actEl.textContent = act;
      actEl.className = "badge " + (act === "WAKE_SUPERVISOR" ? "active" : (act === "WAIT" ? "wait" : "blocked"));

      const decText = record.lastSkipReason
        ? `待機/抑止 (${record.lastSkipReason})`
        : (record.lastConfirmedAt ? "送信完了" : "待機中");
      document.getElementById("v2-decision").textContent = decText;
    } else {
      document.getElementById("v2-lane").textContent = (record && record.laneId) || "-";
      document.getElementById("v2-epoch").textContent = (record && record.bindingEpoch) || "-";
      document.getElementById("v2-phase").textContent = "未取得";
      document.getElementById("v2-worker-state").textContent = "-";
      document.getElementById("v2-hb-age").textContent = "-";
      document.getElementById("v2-report-state").textContent = "-";
      document.getElementById("v2-report-id").textContent = "-";
      document.getElementById("v2-next-action").textContent = "-";
      document.getElementById("v2-decision").textContent = (record && record.lastSkipReason) || "未実行";
    }

    const pathState = record && record.lastSkipReason
      ? `結果: ${record.lastSkipReason}`
      : (record && record.lastConfirmedAt ? "結果: 送信確認済み" : "結果: 未実行");
    document.getElementById("relay-status").textContent = state.stopped
      ? "全体停止中"
      : `送信経路: 通常Composer / ${pathState} / 最終: ${(record && (record.lastConfirmedAt || record.lastAttemptAt)) || "未実行"}`;

    const probes = Object.fromEntries((state.probes || []).map((p) => [p.conversationId, p]));
    document.getElementById("relay-list").textContent = records.map((r) => {
      const probe = probes[r.conversationId];
      const laneStr = r.laneId ? ` [${r.laneId}]` : "";
      return `${r.conversationId}${laneStr}: ${r.enabled === false ? "OFF" : "ON"} / ${r.lastSkipReason || "未実行"} / ${probe ? probe.status : "未診断"}`;
    }).join("\n");
  }

  document.getElementById("open-history")?.addEventListener("click", openHistory);
  document.getElementById("refresh")?.addEventListener("click", () => { load(); loadRelay(); });
  document.getElementById("pause-toggle")?.addEventListener("click", async () => {
    const current = await getPaused();
    await setPaused(!current);
    renderPauseUi(!current);
  });
  document.getElementById("relay-toggle")?.addEventListener("click", async () => {
    const tab = await currentTab();
    const id = TUFFRelayWakeup.conversationIdFromUrl(tab && tab.url);
    const state = await sendRuntime({ type: "TUFF_RELAY_STATE" });
    const record = (state.records || []).find((r) => r.conversationId === id);
    if (record && record.enabled !== false) {
      await sendRuntime({ type: "TUFF_RELAY_UNREGISTER", conversationId: id });
    } else {
      await sendRuntime({
        type: "TUFF_RELAY_REGISTER",
        url: tab && tab.url,
        laneId: document.getElementById("relay-lane").value,
        periodSeconds: Number(document.getElementById("relay-period").value)
      });
    }
    await loadRelay();
  });
  document.getElementById("relay-stop-all")?.addEventListener("click", async () => {
    await sendRuntime({ type: "TUFF_RELAY_STOP_ALL" });
    await loadRelay();
  });
  document.getElementById("relay-resume-all")?.addEventListener("click", async () => {
    await sendRuntime({ type: "TUFF_RELAY_RESUME_ALL" });
    await loadRelay();
  });

  getPaused().then(renderPauseUi);
  load();
  loadRelay();
})();
