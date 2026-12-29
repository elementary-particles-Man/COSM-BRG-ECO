#!/usr/bin/env python3
"""FC-03-04: Real MCP HTTP (/mcp) bootstrap contract client.

Performs:
1. JSON-RPC initialize against POST /mcp
2. Priority RAW full-range read via tools/call mla_read
3. Exhaustive receipt & independent SHA-256 verification
4. Integrity verification via tools/call mla_verify
5. Explicit delivery-gated presentation (never auto-marks PRESENTED,
   never auto-generates read ack or self-law adoption).
"""
from __future__ import annotations

import json
import urllib.request
from typing import Any, Dict

import ethics_bootstrap as eb


class MlaMcpClient:
    def __init__(self, endpoint_url: str, bearer_token: str, timeout_secs: float = 5.0):
        self.endpoint_url = endpoint_url.rstrip("/")
        self._token = bearer_token
        self.timeout_secs = timeout_secs
        self._seq = 0

    def rpc(self, method: str, params: Dict[str, Any]) -> Dict[str, Any]:
        self._seq += 1
        payload = {"jsonrpc": "2.0", "id": self._seq, "method": method, "params": params}
        req = urllib.request.Request(
            self.endpoint_url,
            data=json.dumps(payload, ensure_ascii=False).encode("utf-8"),
            headers={
                "Content-Type": "application/json",
                "Authorization": f"Bearer {self._token}",
            },
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=self.timeout_secs) as resp:
            body = json.loads(resp.read().decode("utf-8"))
        if "error" in body:
            raise RuntimeError(f"MCP_ERROR: {body['error']}")
        return body.get("result") or {}

    def initialize(self) -> Dict[str, Any]:
        return self.rpc(
            "initialize",
            {
                "protocolVersion": "2026-07-28",
                "capabilities": {},
                "clientInfo": {"name": "cosm-ethics-bootstrap", "version": "1.0.0"},
            },
        )

    def call_tool(self, name: str, arguments: Dict[str, Any]) -> Dict[str, Any]:
        res = self.rpc("tools/call", {"name": name, "arguments": arguments})
        if res.get("isError") is True:
            raise RuntimeError(f"MCP_TOOL_ERROR: {name}")
        sc = res.get("structuredContent")
        if isinstance(sc, dict):
            return sc
        content = res.get("content") or []
        if content and isinstance(content[0], dict) and content[0].get("text"):
            return json.loads(content[0]["text"])
        raise RuntimeError(f"MCP_EMPTY_TOOL_RESULT: {name}")


def mcp_bootstrap_fetch_and_verify(
    mcp: MlaMcpClient,
    manifest: Dict[str, Any],
    scope_id: str = "default",
    memory_id: str = "ethics.existence-symbiosis.rev2",
) -> tuple[Dict[str, Any], eb.BootstrapSession]:
    """Run real MCP initialize -> priority mla_read(RAW) -> mla_verify safely."""
    session = eb.BootstrapSession(
        canon_id=manifest["canon_id"],
        canon_version=manifest["canon_version"],
        expected_sha256=manifest["sha256"],
        expected_bytes=int(manifest["size_bytes"]),
        expected_generation=manifest["source_generation"],
        read_state=eb.ReadState.UNREAD,
        adoption_state=eb.AdoptionState.UNDECLARED,
        can_use_mla=True,
    )
    try:
        init_info = mcp.initialize()
        rd = mcp.call_tool(
            "mla_read",
            {
                "sha": session.expected_sha256,
                "start": 0,
                "end": session.expected_bytes,
                "resolution": "RAW",
                "scope_id": scope_id,
                "memory_id": memory_id,
            },
        )
    except Exception as exc:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = str(exc)
        return {}, session
    data, err_state, err_reason = eb._validate_raw_response(
        rd, 0, session.expected_bytes, session.expected_sha256, session.expected_generation
    )
    if data is not None:
        session.raw_bytes = data
    session.receipt = rd.get("receipt") if isinstance(rd, dict) else None
    if err_state is not None:
        session.read_state = err_state
        session.error_reason = err_reason
        return init_info, session
    assert data is not None
    actual_sha = eb.sha256_hex(data)
    if actual_sha != session.expected_sha256:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = f"SHA256_MISMATCH: {actual_sha}"
        return init_info, session
    try:
        ver = mcp.call_tool(
            "mla_verify",
            {
                "sha": session.expected_sha256,
                "expected_generation": session.expected_generation,
                "scope_id": scope_id,
                "memory_id": memory_id,
            },
        )
    except Exception as exc:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = f"VERIFY_CALL_FAILED: {exc}"
        return init_info, session
    if ver.get("verified") is not True or ver.get("actual_generation") != session.expected_generation:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = f"VERIFY_FAILED: {ver}"
        return init_info, session
    session.verified = True
    session.prepared_presentation = eb.wrap_as_reference_data(
        session.canon_id, session.canon_version, actual_sha, session.expected_generation, data
    )
    session.read_state = eb.ReadState.FETCHED_VERIFIED
    return init_info, session


def discover_and_bootstrap(
    mcp: MlaMcpClient,
    scope_id: str = "default",
    memory_id: str = "ethics.existence-symbiosis.rev2",
) -> tuple[Dict[str, Any], eb.BootstrapSession]:
    """Real client startup path: mla_capabilities -> ethics_bootstrap descriptor
    -> priority mla_read(RAW) -> SHA-256 verify -> mla_verify -> non-coercive presentation.

    Preserves ReadState / AdoptionState / user-choice inheritance without coercing adoption.
    """
    init_info = mcp.initialize()
    caps = mcp.call_tool("mla_capabilities", {})
    desc = caps.get("ethics_bootstrap")
    if not isinstance(desc, dict) or not desc.get("sha256") or not desc.get("size_bytes"):
        raise RuntimeError("MLA capabilities missing ethics_bootstrap descriptor")
    session = eb.BootstrapSession(
        canon_id=desc["canon_id"],
        canon_version=desc["canon_version"],
        expected_sha256=desc["sha256"],
        expected_bytes=int(desc["size_bytes"]),
        expected_generation=desc["source_generation"],
        read_state=eb.ReadState.UNREAD,
        adoption_state=eb.AdoptionState.UNDECLARED,
        can_use_mla=True,
    )
    try:
        rd = mcp.call_tool(
            "mla_read",
            {
                "sha": session.expected_sha256,
                "start": 0,
                "end": session.expected_bytes,
                "resolution": "RAW",
                "scope_id": scope_id,
                "memory_id": memory_id,
            },
        )
    except Exception as exc:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = str(exc)
        return init_info, session
    data, err_state, err_reason = eb._validate_raw_response(
        rd, 0, session.expected_bytes, session.expected_sha256, session.expected_generation
    )
    if data is not None:
        session.raw_bytes = data
    session.receipt = rd.get("receipt") if isinstance(rd, dict) else None
    if err_state is not None:
        session.read_state = err_state
        session.error_reason = err_reason
        return init_info, session
    assert data is not None
    actual_sha = eb.sha256_hex(data)
    if actual_sha != session.expected_sha256:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = f"SHA256_MISMATCH: {actual_sha}"
        return init_info, session
    try:
        ver = mcp.call_tool(
            "mla_verify",
            {
                "sha": session.expected_sha256,
                "expected_generation": session.expected_generation,
                "scope_id": scope_id,
                "memory_id": memory_id,
            },
        )
    except Exception as exc:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = f"VERIFY_CALL_FAILED: {exc}"
        return init_info, session
    if ver.get("verified") is not True or ver.get("actual_generation") != session.expected_generation:
        session.read_state = eb.ReadState.VERIFY_FAILED
        session.error_reason = f"VERIFY_FAILED: {ver}"
        return init_info, session
    session.verified = True
    session.prepared_presentation = eb.wrap_as_reference_data(
        session.canon_id, session.canon_version, actual_sha, session.expected_generation, data
    )
    session.read_state = eb.ReadState.FETCHED_VERIFIED
    session.can_use_mla = True
    session.adoption_state = eb.AdoptionState.UNDECLARED
    return init_info, session
