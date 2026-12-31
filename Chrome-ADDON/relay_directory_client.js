/**
 * BRG-ECO-RELAY-ADDON-001 — Chrome Addon Relay Service Directory Client
 *
 * Strictly implements COSM-Relay/docs/BRG-ECO_SERVICE_DIRECTORY_API_CONTRACT.md
 * (commit 4d9499d38e59a68a850cf02551043b05b1379d20, SHA-256 9b5210d2...).
 *
 * - Read-only discovery: relay_service_list, relay_service_resolve, relay_service_changes
 * - No credential required (LAN good-faith policy preserved)
 * - Separates (service_id, scope) strictly (`lan_direct` vs `public_https`)
 * - Advances saved relay_generation ONLY after ALL changed targets resolve & cache-update succeed
 * - Evaluates TTL expiry independently on the client (since Relay generation does not advance on expiry)
 * - Does NOT proxy target MCP tool calls through Relay
 */
(function (root, factory) {
  if (typeof module === "object" && module.exports) {
    module.exports = factory();
  } else {
    root.RelayDirectoryClient = factory();
  }
})(typeof globalThis !== "undefined" ? globalThis : this, function () {
  "use strict";

  const STORAGE_KEY = "COSM_RELAY_SERVICE_DIRECTORY_STATE_V1";
  const VALID_SCOPES = new Set(["lan_direct", "public_https"]);
  const RESYNC_REASONS = new Set([
    "instance_mismatch",
    "generation_evicted",
    "future_generation"
  ]);

  function recordKey(serviceId, scope) {
    return `${serviceId}::${scope}`;
  }

  function createEmptyState() {
    return {
      relay_instance_id: null,
      relay_generation: null,
      records: {},
      last_resync_reason: null,
      last_sync_at_ms: null
    };
  }

  class RelayDirectoryClient {
    /**
     * @param {object} opts
     * @param {string} opts.relayUrl  e.g. "http://<LAN_IP>:18100/mcp"
     * @param {function} [opts.fetchImpl]  custom fetch implementation
     * @param {object} [opts.storage]  optional { load(): Promise<obj>, save(obj): Promise<void> }
     * @param {function} [opts.nowFn]  clock function returning Unix ms (default Date.now)
     */
    constructor(opts) {
      if (!opts || !opts.relayUrl) {
        throw new Error("relayUrl is required");
      }
      this.relayUrl = String(opts.relayUrl).replace(/\/+$/, "");
      this.fetchImpl = opts.fetchImpl || (typeof fetch === "function" ? fetch.bind(globalThis) : null);
      if (!this.fetchImpl) {
        throw new Error("fetch implementation not available");
      }
      this.nowFn = opts.nowFn || (() => Date.now());
      this._reqId = 1;
      this.storage = opts.storage || this._defaultStorage();
      this.state = createEmptyState();
    }

    _defaultStorage() {
      if (typeof chrome !== "undefined" && chrome.storage && chrome.storage.local) {
        return {
          load: () =>
            new Promise((resolve) => {
              chrome.storage.local.get([STORAGE_KEY], (data) => {
                resolve(data && data[STORAGE_KEY] ? data[STORAGE_KEY] : null);
              });
            }),
          save: (state) =>
            new Promise((resolve) => {
              chrome.storage.local.set({ [STORAGE_KEY]: state }, () => resolve());
            })
        };
      }
      let mem = null;
      return {
        load: async () => mem,
        save: async (state) => {
          mem = JSON.parse(JSON.stringify(state));
        }
      };
    }

    async loadState() {
      const loaded = await this.storage.load();
      if (loaded && typeof loaded === "object") {
        this.state = {
          relay_instance_id: loaded.relay_instance_id || null,
          relay_generation:
            typeof loaded.relay_generation === "number" ? loaded.relay_generation : null,
          records: loaded.records && typeof loaded.records === "object" ? loaded.records : {},
          last_resync_reason: loaded.last_resync_reason || null,
          last_sync_at_ms:
            typeof loaded.last_sync_at_ms === "number" ? loaded.last_sync_at_ms : null
        };
      }
      return this.state;
    }

    async _persist() {
      await this.storage.save(this.state);
    }

    async _callTool(name, args) {
      const id = this._reqId++;
      const res = await this.fetchImpl(this.relayUrl, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          jsonrpc: "2.0",
          id,
          method: "tools/call",
          params: { name, arguments: args || {} }
        })
      });
      if (!res.ok) {
        throw new Error(`Relay HTTP ${res.status} on ${name}`);
      }
      const json = await res.json();
      if (json.error) {
        throw new Error(`Relay RPC error on ${name}: ${JSON.stringify(json.error)}`);
      }
      const result = json.result || {};
      if (result.structuredContent !== undefined) {
        return result.structuredContent;
      }
      if (Array.isArray(result.content) && result.content[0] && typeof result.content[0].text === "string") {
        return JSON.parse(result.content[0].text);
      }
      return result;
    }

    _validateAndStoreRecord(targetRecords, rec) {
      if (!rec || !rec.service_id || !rec.scope || !VALID_SCOPES.has(rec.scope) || !rec.url) {
        return;
      }
      const key = recordKey(rec.service_id, rec.scope);
      targetRecords[key] = {
        service_id: rec.service_id,
        scope: rec.scope,
        url: rec.url,
        transport: rec.transport || "streamable_http",
        status: rec.status || "registered",
        reachability: rec.reachability || "unverified",
        owner_principal: rec.owner_principal || null,
        boot_generation: rec.boot_generation,
        source_generation: rec.source_generation,
        relay_generation: rec.relay_generation,
        updated_at_unix_ms: rec.updated_at_unix_ms,
        expires_at_unix_ms: rec.expires_at_unix_ms
      };
    }

    /**
     * Full snapshot resync via `relay_service_list` (Contract §5.1.1 & §5.1.3).
     */
    async fullSync(reason = "initial") {
      const resp = await this._callTool("relay_service_list", {});
      if (!resp || resp.ok === false || !resp.relay_instance_id || typeof resp.relay_generation !== "number") {
        throw new Error(`invalid relay_service_list response: ${JSON.stringify(resp)}`);
      }
      const nextRecords = {};
      const services = Array.isArray(resp.services) ? resp.services : [];
      for (const svc of services) {
        this._validateAndStoreRecord(nextRecords, svc);
      }
      this.state = {
        relay_instance_id: resp.relay_instance_id,
        relay_generation: resp.relay_generation,
        records: nextRecords,
        last_resync_reason: reason,
        last_sync_at_ms: this.nowFn()
      };
      await this._persist();
      return {
        mode: "full_resync",
        reason,
        relay_instance_id: this.state.relay_instance_id,
        relay_generation: this.state.relay_generation,
        count: Object.keys(nextRecords).length
      };
    }

    /**
     * Incremental sync via `relay_service_changes` + `relay_service_resolve` (Contract §5.1.2–5.1.4).
     * Never advances `relay_generation` unless ALL changed entries resolve & cache-update succeed.
     */
    async sync() {
      if (!this.state.relay_instance_id || this.state.relay_generation === null) {
        return this.fullSync("initial");
      }
      const ch = await this._callTool("relay_service_changes", {
        relay_instance_id: this.state.relay_instance_id,
        since_generation: this.state.relay_generation
      });
      if (!ch || ch.ok === false) {
        throw new Error(`invalid relay_service_changes response: ${JSON.stringify(ch)}`);
      }
      if (ch.full_resync_required === true) {
        const reason = RESYNC_REASONS.has(ch.resync_reason) ? ch.resync_reason : "unknown_resync_reason";
        return this.fullSync(reason);
      }
      const changes = Array.isArray(ch.changes) ? ch.changes : [];
      // Deduplicate targets by (service_id, scope)
      const uniqueTargets = new Map();
      for (const c of changes) {
        if (!c || !c.service_id || !c.scope || !VALID_SCOPES.has(c.scope)) continue;
        uniqueTargets.set(recordKey(c.service_id, c.scope), {
          service_id: c.service_id,
          scope: c.scope,
          action: c.action
        });
      }

      // Stage updates into a copy so partial failure NEVER corrupts state or advances generation.
      const stagedRecords = Object.assign({}, this.state.records);
      for (const [key, tgt] of uniqueTargets.entries()) {
        if (tgt.action === "delete" || tgt.action === "expire" || tgt.action === "evict") {
          delete stagedRecords[key];
          continue;
        }
        const resolved = await this._callTool("relay_service_resolve", {
          service_id: tgt.service_id,
          scope: tgt.scope
        });
        if (!resolved || resolved.ok === false) {
          throw new Error(`resolve failed for ${key}; holding generation ${this.state.relay_generation}`);
        }
        const endpoints = Array.isArray(resolved.endpoints) ? resolved.endpoints : [];
        const matched = endpoints.find((ep) => ep.service_id === tgt.service_id && ep.scope === tgt.scope);
        if (matched) {
          this._validateAndStoreRecord(stagedRecords, matched);
        } else {
          delete stagedRecords[key];
        }
      }

      // All resolves succeeded -> commit staged cache AND advance generation atomically.
      const nextGen =
        typeof ch.current_relay_generation === "number"
          ? ch.current_relay_generation
          : this.state.relay_generation;
      this.state = {
        relay_instance_id: ch.relay_instance_id || this.state.relay_instance_id,
        relay_generation: nextGen,
        records: stagedRecords,
        last_resync_reason: null,
        last_sync_at_ms: this.nowFn()
      };
      await this._persist();
      return {
        mode: "incremental",
        applied_targets: uniqueTargets.size,
        relay_instance_id: this.state.relay_instance_id,
        relay_generation: this.state.relay_generation
      };
    }

    /**
     * Independent client-side TTL check (Contract §5.2).
     * Returns null if missing or expired (even if Relay's relay_generation has not advanced).
     */
    getEndpoint(serviceId, scope, nowMs) {
      if (!VALID_SCOPES.has(scope)) {
        throw new Error(`invalid scope: ${scope}`);
      }
      const key = recordKey(serviceId, scope);
      const rec = this.state.records[key];
      if (!rec) return null;
      const now = typeof nowMs === "number" ? nowMs : this.nowFn();
      if (typeof rec.expires_at_unix_ms === "number" && rec.expires_at_unix_ms <= now) {
        return null;
      }
      return rec;
    }

    /**
     * Returns all non-expired records across both scopes.
     */
    getActiveRecords(nowMs) {
      const now = typeof nowMs === "number" ? nowMs : this.nowFn();
      const out = [];
      for (const rec of Object.values(this.state.records)) {
        if (typeof rec.expires_at_unix_ms === "number" && rec.expires_at_unix_ms <= now) {
          continue;
        }
        out.push(rec);
      }
      return out;
    }
  }

  return {
    RelayDirectoryClient,
    STORAGE_KEY,
    VALID_SCOPES,
    recordKey
  };
});
