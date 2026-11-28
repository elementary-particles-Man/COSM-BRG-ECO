const assert = require("assert");
const fs = require("fs");
const path = require("path");
const vm = require("vm");
const context = { URL, console };
context.globalThis = context;
vm.runInNewContext(fs.readFileSync(path.join(__dirname, "wakeup.js"), "utf8"), context);
const w = context.TUFFRelayWakeup;
const popupSource = fs.readFileSync(path.join(__dirname, "popup.js"), "utf8");
assert.ok(!popupSource.includes('`送信経路: BLOCKED_SEND_PATH'));
assert.ok(popupSource.includes("送信経路: 通常Composer"));
assert.ok(popupSource.includes("probe.status"));
const wakeupSource = fs.readFileSync(path.join(__dirname, "wakeup.js"), "utf8");
assert.ok(wakeupSource.includes("TUFF_RELAY_PROBE"));
assert.strictEqual(w.normalizeConversationUrl("https://chatgpt.com/c/abc?x=1"), "https://chatgpt.com/c/abc");
assert.strictEqual(w.conversationIdFromUrl("https://chatgpt.com/c/abc"), "abc");
assert.strictEqual(w.normalizeConversationUrl("https://chatgpt.com/share/abc"), "");
assert.strictEqual(w.periodSeconds(60), 60);
assert.strictEqual(w.periodSeconds(90), 90);
assert.strictEqual(w.periodSeconds(30), 60);
assert.strictEqual(w.shouldSuppress({ conversationId: "a", currentConversationId: "a", sendPathAllowed: true }), "");
assert.strictEqual(w.shouldSuppress({ conversationId: "a", currentConversationId: "a", streaming: true, sendPathAllowed: true }), "RESPONSE_IN_PROGRESS");
assert.strictEqual(w.shouldSuppress({ conversationId: "a", currentConversationId: "a", unsentText: true, sendPathAllowed: true }), "USER_INPUT_ACTIVE");
assert.strictEqual(w.shouldSuppress({ conversationId: "a", currentConversationId: "a", communicationUnknown: true }), "SEND_STATE_UNKNOWN");
assert.strictEqual(w.shouldSuppress({ conversationId: "a", currentConversationId: "a", sendPathAllowed: false }), "BLOCKED_SEND_PATH");
assert.strictEqual(w.currentCycle(60000, 60), 1);
assert.strictEqual(w.currentCycle(90000, 90), 1);
assert.strictEqual(w.shouldSuppress({ conversationId: "a", currentConversationId: "b", sendPathAllowed: true }), "CONVERSATION_MISMATCH");
assert.strictEqual(w.shouldSuppress({ conversationId: "a", currentConversationId: "a", approvalRequired: true, sendPathAllowed: true }), "APPROVAL_REQUIRED");
console.log("wakeup tests: 16 passed");

// Test popup.js and popup.html compliance for BRG-RELAY-002
const pSource = fs.readFileSync(path.join(__dirname, "popup.js"), "utf8");
const pHtml = fs.readFileSync(path.join(__dirname, "popup.html"), "utf8");

assert.ok(pHtml.includes("v2-lane"), "popup.html must have lane element");
assert.ok(pHtml.includes("v2-phase"), "popup.html must have phase element");
assert.ok(pHtml.includes("v2-worker-state"), "popup.html must have worker state element");
assert.ok(pHtml.includes("v2-report-state"), "popup.html must have report state element");
assert.ok(pHtml.includes("v2-next-action"), "popup.html must have next action element");

assert.ok(pSource.includes("v2-lane"), "popup.js must populate lane");
assert.ok(pSource.includes("v2-worker-state"), "popup.js must populate worker state");
assert.ok(pSource.includes("v2-report-state"), "popup.js must populate report state");
assert.ok(pSource.includes("v2-next-action"), "popup.js must populate next action");
console.log("popup compliance tests passed!");
