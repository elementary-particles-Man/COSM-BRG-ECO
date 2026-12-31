#!/usr/bin/env python3
"""
MLA Service Directory Registrar for COSM-Relay (BRG-ECO-RELAY-ADDON-001 §3 / Contract §5.4).

Registers MLA's `lan_direct` and `public_https` (Quick Tunnel) endpoints into COSM-Relay's
volatile Service Directory WITHOUT modifying MLA core or restarting MLA / cloudflared.

- Reads `principal` & `credential` from a protected file (mode 0600 recommended). Never prints secrets.
- Increments `boot_generation` on registrar process restart (eliminating stale prior-boot updates).
- Increments `source_generation` on EVERY refresh/heartbeat (even when URL is unchanged) to extend TTL.
- On `relay_instance_mismatch` (Relay restart detected), re-registers against the new instance.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import socket
import subprocess
import sys
import time
import urllib.request
from pathlib import Path
from typing import Any


def detect_lan_ip() -> str:
    try:
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
            s.connect(("8.8.8.8", 80))
            return s.getsockname()[0]
    except Exception:
        return "127.0.0.1"


def detect_quick_tunnel_url() -> str | None:
    try:
        out = subprocess.check_output(
            ["journalctl", "--user", "-u", "cloudflared-mla.service", "-n", "120", "--no-pager"],
            text=True,
            stderr=subprocess.DEVNULL,
        )
    except Exception:
        return None
    matches = re.findall(r"https://[a-zA-Z0-9-]+\.trycloudflare\.com", out)
    return (matches[-1] + "/mcp") if matches else None


def load_credentials(cred_path: Path) -> tuple[str, str]:
    data = json.loads(cred_path.read_text(encoding="utf-8"))
    principal = data.get("principal")
    credential = data.get("credential")
    if not principal or not credential:
        raise ValueError("credential file must contain non-empty 'principal' and 'credential'")
    return str(principal), str(credential)


def load_state(state_path: Path) -> dict[str, Any]:
    if state_path.exists():
        try:
            return json.loads(state_path.read_text(encoding="utf-8"))
        except Exception:
            pass
    return {"boot_generation": 0, "source_generation": 0, "registered_instances": {}}


def save_state(state_path: Path, state: dict[str, Any]) -> None:
    state_path.parent.mkdir(parents=True, exist_ok=True)
    tmp = state_path.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(state, indent=2) + "\n", encoding="utf-8")
    os.chmod(tmp, 0o600)
    os.replace(tmp, state_path)


class MlaRelayRegistrar:
    def __init__(
        self,
        relay_url: str,
        principal: str,
        credential: str,
        state_path: Path,
        service_id: str = "MLA",
        ttl_secs: int = 300,
        instance_label: str = "mla-prod",
    ) -> None:
        self.relay_url = relay_url.rstrip("/")
        self.principal = principal
        self.credential = credential
        self.state_path = state_path
        self.service_id = service_id
        self.ttl_secs = ttl_secs
        self.instance_label = instance_label
        self._req_id = 1
        self.state = load_state(state_path)
        # Always bump boot_generation on new registrar process start (Contract §5.4.4).
        self.state["boot_generation"] = int(self.state.get("boot_generation", 0)) + 1
        self.state["source_generation"] = 0
        self.boot_generation = self.state["boot_generation"]
        self.source_generation = 0
        self.registered_instances: dict[str, str] = dict(self.state.get("registered_instances", {}))
        save_state(state_path, self.state)

    def _call_tool(self, name: str, args: dict[str, Any]) -> dict[str, Any]:
        payload = {
            "jsonrpc": "2.0",
            "id": self._req_id,
            "method": "tools/call",
            "params": {"name": name, "arguments": args},
        }
        self._req_id += 1
        req = urllib.request.Request(
            self.relay_url,
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=10) as r:
            body = json.loads(r.read().decode("utf-8"))
        if "error" in body:
            raise RuntimeError(f"Relay RPC error on {name}: {body['error']}")
        res = body.get("result", {})
        if "structuredContent" in res:
            return res["structuredContent"]
        return json.loads(res["content"][0]["text"])

    def _current_relay_instance_id(self) -> str:
        lst = self._call_tool("relay_service_list", {})
        inst = lst.get("relay_instance_id")
        if not inst:
            raise RuntimeError(f"missing relay_instance_id in list response: {lst}")
        return str(inst)

    def _next_source_generation(self) -> int:
        self.source_generation += 1
        self.state["source_generation"] = self.source_generation
        save_state(self.state_path, self.state)
        return self.source_generation

    def publish_endpoint(self, scope: str, url: str) -> dict[str, Any]:
        if scope not in ("lan_direct", "public_https"):
            raise ValueError(f"unsupported scope: {scope}")
        relay_inst = self._current_relay_instance_id()
        gen = self._next_source_generation()
        args = {
            "service_id": self.service_id,
            "scope": scope,
            "url": url,
            "transport": "streamable_http",
            "principal": self.principal,
            "credential": self.credential,
            "boot_generation": self.boot_generation,
            "source_generation": gen,
            "ttl_secs": self.ttl_secs,
            "instance_label": self.instance_label,
            "expected_relay_instance_id": relay_inst,
        }
        already_registered_for = self.registered_instances.get(scope)
        tool_name = "relay_service_update" if already_registered_for == relay_inst else "relay_service_register"
        resp = self._call_tool(tool_name, args)
        if not resp.get("ok") and resp.get("error") == "relay_instance_mismatch":
            # Relay restarted between list and register/update -> re-register against new instance!
            new_inst = resp.get("relay_instance_id") or self._current_relay_instance_id()
            args["expected_relay_instance_id"] = new_inst
            args["source_generation"] = self._next_source_generation()
            resp = self._call_tool("relay_service_register", args)
            relay_inst = new_inst
        if resp.get("ok"):
            self.registered_instances[scope] = relay_inst
            self.state["registered_instances"] = self.registered_instances
            save_state(self.state_path, self.state)
        return resp

    def sync_once(self, lan_url: str | None, public_url: str | None) -> list[dict[str, Any]]:
        results = []
        if lan_url:
            results.append(self.publish_endpoint("lan_direct", lan_url))
        if public_url:
            results.append(self.publish_endpoint("public_https", public_url))
        return results


def main() -> int:
    ap = argparse.ArgumentParser(description="Register MLA endpoints in COSM-Relay Service Directory")
    ap.add_argument("--relay-url", required=True, help="Relay MCP URL, e.g. http://<LAN_IP>:18100/mcp")
    ap.add_argument("--credential-file", default=str(Path.home() / ".config/mla/relay-credential.json"))
    ap.add_argument("--state-file", default=str(Path.home() / ".config/mla/relay-registrar-state.json"))
    ap.add_argument("--lan-url", default=None, help="Override MLA lan_direct URL (default auto-detected :18000/mcp)")
    ap.add_argument("--public-url", default=None, help="Override MLA public_https URL (default from cloudflared-mla journal)")
    ap.add_argument("--ttl-secs", type=int, default=300)
    ap.add_argument("--interval-secs", type=int, default=120)
    ap.add_argument("--once", action="store_true")
    args = ap.parse_args()

    principal, credential = load_credentials(Path(args.credential_file))
    registrar = MlaRelayRegistrar(
        relay_url=args.relay_url,
        principal=principal,
        credential=credential,
        state_path=Path(args.state_file),
        ttl_secs=args.ttl_secs,
    )
    while True:
        lan_url = args.lan_url or f"http://{detect_lan_ip()}:18000/mcp"
        public_url = args.public_url or detect_quick_tunnel_url()
        out = registrar.sync_once(lan_url, public_url)
        print(json.dumps({"ok": all(r.get("ok") for r in out), "scopes": [r.get("record", {}).get("scope") for r in out]}))
        if args.once:
            return 0
        time.sleep(max(10, args.interval_secs))


if __name__ == "__main__":
    sys.exit(main())
