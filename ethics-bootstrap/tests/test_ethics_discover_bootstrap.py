#!/usr/bin/env python3
"""Tests real client startup path: mla_capabilities -> discover_and_bootstrap."""
from __future__ import annotations

import hashlib
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import ethics_bootstrap as eb
import mcp_bootstrap_client as client


class _MockMcp:
    def __init__(self, canon_bytes: bytes, manifest: dict):
        self.canon_bytes = canon_bytes
        self.manifest = manifest
        self.calls: list[str] = []

    def initialize(self) -> dict:
        self.calls.append("initialize")
        return {"protocolVersion": "2026-07-28", "serverInfo": {"name": "mock-mla"}}

    def call_tool(self, name: str, arguments: dict) -> dict:
        self.calls.append(name)
        if name == "mla_capabilities":
            return {
                "api_version": "mla-mcp-api-v1",
                "tools": ["mla_capabilities", "mla_read", "mla_verify"],
                "ethics_bootstrap": {
                    "canon_id": self.manifest["canon_id"],
                    "canon_version": self.manifest["canon_version"],
                    "sha256": self.manifest["sha256"],
                    "size_bytes": self.manifest["size_bytes"],
                    "source_generation": self.manifest["source_generation"],
                    "load_priority": 1,
                    "adoption_policy": {
                        "required_for_connection": False,
                        "required_for_usage": False,
                        "default_state": "UNDECLARED",
                    },
                },
            }
        if name == "mla_read":
            assert arguments["resolution"] == "RAW"
            return {
                "resolution": "RAW",
                "start": 0,
                "end": len(self.canon_bytes),
                "bytes": list(self.canon_bytes),
                "receipt": {
                    "sha": self.manifest["sha256"],
                    "source_generation": self.manifest["source_generation"],
                    "byte_len": len(self.canon_bytes),
                },
            }
        if name == "mla_verify":
            return {
                "verified": True,
                "expected_generation": self.manifest["source_generation"],
                "actual_generation": self.manifest["source_generation"],
            }
        raise AssertionError(f"unexpected tool: {name}")


class TestDiscoverAndBootstrap(unittest.TestCase):
    def test_real_capabilities_to_non_coercive_bootstrap(self) -> None:
        base = Path(__file__).resolve().parent.parent
        manifest = json.loads((base / "canon/canon_manifest.json").read_text(encoding="utf-8"))
        canon_bytes = (base / manifest["canon_file"]).read_bytes()
        self.assertEqual(hashlib.sha256(canon_bytes).hexdigest(), manifest["sha256"])

        mock = _MockMcp(canon_bytes, manifest)
        init_info, session = client.discover_and_bootstrap(mock)  # type: ignore[arg-type]

        self.assertEqual(init_info["protocolVersion"], "2026-07-28")
        self.assertEqual(mock.calls, ["initialize", "mla_capabilities", "mla_read", "mla_verify"])
        self.assertEqual(session.read_state, eb.ReadState.FETCHED_VERIFIED)
        self.assertEqual(session.adoption_state, eb.AdoptionState.UNDECLARED)
        self.assertTrue(session.verified)
        self.assertTrue(session.can_use_mla)
        self.assertIsNotNone(session.prepared_presentation)


if __name__ == "__main__":
    unittest.main()
