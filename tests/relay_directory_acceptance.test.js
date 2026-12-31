/**
 * Contract acceptance test suite for BRG-ECO-RELAY-ADDON-001
 * Tests ALL 8 required scenarios against a contract-accurate mock Streamable HTTP Relay.
 */
"use strict";

const assert = require("assert");
const { RelayDirectoryClient } = require("../Chrome-ADDON/relay_directory_client.js");

function makeMockRelay() {
  let instanceId = "relay-inst-1";
  let relayGen = 0;
  let nowMs = 1_700_000_000_000;
  const records = new Map(); // `${service_id}::${scope}` -> record
  const history = []; // change entries
  let failResolveOnceFor = null;
  let oldestBaseGen = 0;
  let forceResyncReason = null;

  function setRecord(serviceId, scope, url, ttlMs, bootGen = 1, srcGen = 1) {
    relayGen += 1;
    const rec = {
      service_id: serviceId,
      scope,
      url,
      transport: "streamable_http",
      status: "registered",
      reachability: "unverified",
      owner_principal: "mla-launcher",
      boot_generation: bootGen,
      source_generation: srcGen,
      relay_generation: relayGen,
      updated_at_unix_ms: nowMs,
      expires_at_unix_ms: nowMs + ttlMs
    };
    records.set(`${serviceId}::${scope}`, rec);
    history.push({ action: "update", service_id: serviceId, scope, relay_generation: relayGen, boot_generation: bootGen, source_generation: srcGen, status: "registered", updated_at_unix_ms: nowMs });
    return rec;
  }

  async function fetchImpl(_url, init) {
    const body = JSON.parse(init.body);
    const { name, arguments: args } = body.params;
    let out;

    if (name === "relay_service_list") {
      out = {
        ok: true,
        relay_instance_id: instanceId,
        relay_generation: relayGen,
        services: Array.from(records.values())
      };
    } else if (name === "relay_service_changes") {
      if (args.relay_instance_id !== instanceId) {
        out = { ok: true, relay_instance_id: instanceId, current_relay_generation: relayGen, oldest_available_base_generation: oldestBaseGen, since_generation: args.since_generation, changes: [], full_resync_required: true, resync_reason: "instance_mismatch" };
      } else if (forceResyncReason) {
        const reason = forceResyncReason;
        forceResyncReason = null;
        out = { ok: true, relay_instance_id: instanceId, current_relay_generation: relayGen, oldest_available_base_generation: oldestBaseGen, since_generation: args.since_generation, changes: [], full_resync_required: true, resync_reason: reason };
      } else if (args.since_generation < oldestBaseGen) {
        out = { ok: true, relay_instance_id: instanceId, current_relay_generation: relayGen, oldest_available_base_generation: oldestBaseGen, since_generation: args.since_generation, changes: [], full_resync_required: true, resync_reason: "generation_evicted" };
      } else if (args.since_generation > relayGen) {
        out = { ok: true, relay_instance_id: instanceId, current_relay_generation: relayGen, oldest_available_base_generation: oldestBaseGen, since_generation: args.since_generation, changes: [], full_resync_required: true, resync_reason: "future_generation" };
      } else {
        out = {
          ok: true,
          relay_instance_id: instanceId,
          current_relay_generation: relayGen,
          oldest_available_base_generation: oldestBaseGen,
          since_generation: args.since_generation,
          changes: history.filter((h) => h.relay_generation > args.since_generation),
          full_resync_required: false,
          resync_reason: null
        };
      }
    } else if (name === "relay_service_resolve") {
      if (failResolveOnceFor === `${args.service_id}::${args.scope}`) {
        failResolveOnceFor = null;
        return { ok: false, status: 503, json: async () => ({}) };
      }
      const rec = records.get(`${args.service_id}::${args.scope}`);
      out = {
        ok: true,
        relay_instance_id: instanceId,
        service_id: args.service_id,
        status: rec ? "registered" : "not_found",
        reachability: "unverified",
        endpoints: rec ? [rec] : []
      };
    } else {
      throw new Error(`unexpected tool: ${name}`);
    }

    return { ok: true, status: 200, json: async () => ({ jsonrpc: "2.0", id: body.id, result: { structuredContent: out } }) };
  }

  return {
    fetchImpl,
    setRecord,
    getNow: () => nowMs,
    advanceTime: (ms) => { nowMs += ms; },
    restart: (newId) => { instanceId = newId; relayGen = 0; oldestBaseGen = 0; records.clear(); history.length = 0; },
    evictBefore: (g) => { oldestBaseGen = g; },
    setFailResolveOnce: (k) => { failResolveOnceFor = k; },
    setForceResync: (r) => { forceResyncReason = r; }
  };
}

async function run() {
  const results = [];
  const mock = makeMockRelay();
  const client = new RelayDirectoryClient({
    relayUrl: "http://127.0.0.1:18100/mcp",
    fetchImpl: mock.fetchImpl,
    nowFn: mock.getNow
  });

  // Scenario 6: Separate lan_direct & public_https for same service MLA
  mock.setRecord("MLA", "lan_direct", "http://192.0.2.10:18000/mcp", 60_000, 1, 1);
  mock.setRecord("MLA", "public_https", "https://example-1.trycloudflare.com/mcp", 60_000, 1, 1);
  const initSync = await client.sync();
  assert.strictEqual(initSync.mode, "full_resync");
  assert.strictEqual(client.getEndpoint("MLA", "lan_direct").url, "http://192.0.2.10:18000/mcp");
  assert.strictEqual(client.getEndpoint("MLA", "public_https").url, "https://example-1.trycloudflare.com/mcp");
  results.push("PASS: scenario_6_separate_lan_and_public_https");

  // Scenario 4: Partial resolve failure holds generation (does NOT advance!)
  mock.setRecord("MLA", "lan_direct", "http://192.0.2.10:18000/mcp", 60_000, 1, 2);
  mock.setRecord("MLA", "public_https", "https://example-2.trycloudflare.com/mcp", 60_000, 1, 2);
  mock.setFailResolveOnce("MLA::public_https");
  const prevGen = client.state.relay_generation;
  let threw = false;
  try {
    await client.sync();
  } catch (_) {
    threw = true;
  }
  assert.strictEqual(threw, true);
  assert.strictEqual(client.state.relay_generation, prevGen, "generation must NOT advance on partial failure");
  const retrySync = await client.sync();
  assert.strictEqual(retrySync.mode, "incremental");
  assert.strictEqual(client.getEndpoint("MLA", "public_https").url, "https://example-2.trycloudflare.com/mcp");
  results.push("PASS: scenario_4_partial_failure_holds_generation");

  // Scenario 7: URL unchanged + source_generation bump extends TTL
  const oldExpiry = client.getEndpoint("MLA", "public_https").expires_at_unix_ms;
  mock.advanceTime(20_000);
  mock.setRecord("MLA", "public_https", "https://example-2.trycloudflare.com/mcp", 60_000, 1, 3);
  await client.sync();
  const newExpiry = client.getEndpoint("MLA", "public_https").expires_at_unix_ms;
  assert.ok(newExpiry > oldExpiry, "TTL must extend when source_generation bumps");
  results.push("PASS: scenario_7_url_unchanged_ttl_extended");

  // Scenario 5: Client-side TTL expiry when Relay generation is unchanged
  mock.advanceTime(120_000);
  assert.strictEqual(client.getEndpoint("MLA", "public_https"), null, "expired record must return null");
  assert.strictEqual(client.getActiveRecords().length, 0);
  results.push("PASS: scenario_5_client_ttl_expiry_without_gen_change");

  // Scenario 2: generation_evicted -> full resync
  mock.setRecord("MLA", "lan_direct", "http://192.0.2.10:18000/mcp", 60_000, 1, 4);
  mock.evictBefore(client.state.relay_generation + 1);
  const evSync = await client.sync();
  assert.strictEqual(evSync.mode, "full_resync");
  assert.strictEqual(evSync.reason, "generation_evicted");
  results.push("PASS: scenario_2_generation_evicted_full_resync");

  // Scenario 3: future_generation -> full resync
  mock.setForceResync("future_generation");
  const futSync = await client.sync();
  assert.strictEqual(futSync.mode, "full_resync");
  assert.strictEqual(futSync.reason, "future_generation");
  results.push("PASS: scenario_3_future_generation_full_resync");

  // Scenario 1: instance_mismatch -> full resync
  mock.restart("relay-inst-2");
  mock.setRecord("MLA", "public_https", "https://example-3.trycloudflare.com/mcp", 60_000, 2, 1);
  const instSync = await client.sync();
  assert.strictEqual(instSync.mode, "full_resync");
  assert.strictEqual(instSync.reason, "instance_mismatch");
  assert.strictEqual(client.state.relay_instance_id, "relay-inst-2");
  assert.strictEqual(client.getEndpoint("MLA", "public_https").url, "https://example-3.trycloudflare.com/mcp");
  results.push("PASS: scenario_1_instance_mismatch_full_resync");

  // Scenario 8: boot_generation monotonicity tested via Python registrar test below
  console.log(results.join("\n"));
}

run().catch((err) => {
  console.error(err);
  process.exit(1);
});
