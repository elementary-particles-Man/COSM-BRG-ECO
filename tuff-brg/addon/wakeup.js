// TUFF Relay Wakeup: deterministic state and suppression helpers.
(function (root) {
  "use strict";
  const MESSAGE = "進捗どうですか？";
  const PERIODS = Object.freeze({ 60: 60, 90: 90 });
  const PREFIX = "tuff-relay-wakeup:";
  function normalizeConversationUrl(raw) {
    try {
      const url = new URL(String(raw || ""));
      if (!/^https?:$/.test(url.protocol)) return "";
      if (!(url.hostname === "chatgpt.com" || url.hostname.endsWith(".chatgpt.com") || url.hostname === "chat.openai.com" || url.hostname.endsWith(".openai.com"))) return "";
      const match = url.pathname.match(/\/c\/([^/]+)/);
      return match ? `${url.origin}/c/${encodeURIComponent(match[1])}` : "";
    } catch (_) { return ""; }
  }
  function conversationIdFromUrl(raw) {
    const normalized = normalizeConversationUrl(raw);
    return normalized ? normalized.split("/c/")[1] : "";
  }
  function periodSeconds(value) { return PERIODS[Number(value)] || 60; }
  function alarmName(conversationId) { return `${PREFIX}${conversationId}`; }
  function shouldSuppress(state) {
    const s = state && typeof state === "object" ? state : {};
    if (s.paused) return "RELAY_OFF";
    if (!s.conversationId) return "CONVERSATION_UNKNOWN";
    if (s.currentConversationId !== s.conversationId) return "CONVERSATION_MISMATCH";
    if (s.generating || s.thinking || s.streaming) return "RESPONSE_IN_PROGRESS";
    if (s.editing || s.unsentText) return "USER_INPUT_ACTIVE";
    if (s.imeComposing) return "IME_COMPOSING";
    if (s.approvalRequired) return "APPROVAL_REQUIRED";
    if (s.communicationUnknown) return "SEND_STATE_UNKNOWN";
    if (s.sendPathAllowed !== true) return "BLOCKED_SEND_PATH";
    return "";
  }
  function currentCycle(nowMs, seconds) { return Math.floor(Number(nowMs) / (periodSeconds(seconds) * 1000)); }
  root.TUFFRelayWakeup = Object.freeze({ MESSAGE, PERIODS, PREFIX, alarmName, conversationIdFromUrl, normalizeConversationUrl, periodSeconds, shouldSuppress, currentCycle });
  if (typeof document !== "undefined" && typeof chrome !== "undefined" && chrome.runtime && chrome.runtime.onMessage) {
    chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
      if (!message || message.type !== "TUFF_RELAY_PROBE") return;
      const domState = typeof root.__getRelayDomState__ === "function" ? root.__getRelayDomState__() : null;
      sendResponse({
        ok: true,
        loaded: true,
        marker: "TUFF_RELAY_WAKEUP_V2",
        boosterLoaded: root.__TUFF_RELAY_COMPOSER_V1__ === true,
        conversationId: conversationIdFromUrl(location.href),
        href: location.href,
        domState
      });
    });
  }
})(typeof globalThis !== "undefined" ? globalThis : self);
