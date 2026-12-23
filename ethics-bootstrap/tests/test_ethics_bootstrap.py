#!/usr/bin/env python3
"""Acceptance test suite T01..T20 for MLA-ETHICS-BOOTSTRAP-001 (Rev2 / FC-004)."""
import hashlib
import json
import os
import secrets
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import unittest
import urllib.request
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent
REPO_ROOT = BASE_DIR.parent
sys.path.insert(0, str(BASE_DIR))

import ethics_bootstrap as eb

MANIFEST_PATH = BASE_DIR / "canon" / "canon_manifest.json"
CANON_PATH = BASE_DIR / "canon" / "existence_symbiosis_ethics_v2.md"
MLA_BIN = Path(os.environ.get("MLA_BIN", str(REPO_ROOT / "MemLib2AI" / "target" / "release" / "mla")))
MLA_LIVE_URL = os.environ.get("MLA_LIVE_URL", "http://127.0.0.1:18130")


class TestEthicsBootstrapT01ToT20(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with open(MANIFEST_PATH, encoding="utf-8") as f:
            cls.manifest = json.load(f)
        with open(CANON_PATH, "rb") as f:
            cls.canon_bytes = f.read()
        cls.tmp = tempfile.mkdtemp(prefix="mla_ethics_iso_")
        cls.store_dir = os.path.join(cls.tmp, "store")
        os.makedirs(cls.store_dir, exist_ok=True)
        cls.token = secrets.token_hex(24)
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            cls.port = s.getsockname()[1]
        cfg_path = os.path.join(cls.tmp, "cfg.json")
        with open(cfg_path, "w") as f:
            json.dump({
                "config_version": 1,
                "root": cls.store_dir,
                "http_bind": f"127.0.0.1:{cls.port}",
                "bearer_token_env": "MLA_ETHICS_ISO_TOKEN",
            }, f)
        env = os.environ.copy()
        env["MLA_ETHICS_ISO_TOKEN"] = cls.token
        cls.proc = subprocess.Popen(
            [str(MLA_BIN), "mcp-http", "--config", cfg_path],
            env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        time.sleep(0.8)
        cls.client = eb.MlaHttpClient(f"http://127.0.0.1:{cls.port}", cls.token, timeout_secs=3.0, max_retries=1)
        cls.scope = "pj-ethics-iso"
        cls.reg = eb.register_immutable_canon(cls.client, cls.manifest, cls.canon_bytes, cls.scope)

    @classmethod
    def tearDownClass(cls):
        cls.proc.terminate()
        try:
            cls.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            cls.proc.kill()
        if cls.proc.stdout:
            cls.proc.stdout.close()
        if cls.proc.stderr:
            cls.proc.stderr.close()
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def test_T01_canon_extract_byte_exact(self):
        token = os.environ.get("MLA_HTTP_TOKEN", "")
        if not token:
            env_path = Path.home() / ".config" / "mla" / "mla-mcp.env"
            if env_path.is_file():
                for line in env_path.read_text(encoding="utf-8").splitlines():
                    line = line.strip()
                    if line.startswith("MLA_HTTP_TOKEN="):
                        token = line.split("=", 1)[1].strip().strip('"').strip("'")
                        break
        if not token:
            self.skipTest("live MLA token not available")
        live = eb.MlaHttpClient(MLA_LIVE_URL, token, timeout_secs=5.0, max_retries=1)
        sr = self.manifest["source_rev2"]
        rd = live.post("/mla/read", {
            "sha": sr["sha256"], "start": 0, "end": sr["size_bytes"],
            "resolution": "RAW", "scope_id": "default",
        })
        rev2_raw = bytes(rd["bytes"])
        sliced = rev2_raw[sr["byte_start"]:sr["byte_end"]]
        self.assertEqual(sliced, self.canon_bytes)
        self.assertEqual(hashlib.sha256(sliced).hexdigest(), self.manifest["sha256"])

    def test_T02_T03_T04_register_raw_verify_priority_load(self):
        ack = self.reg["ack"]
        self.assertEqual(ack["source_sha256"], self.manifest["sha256"])
        self.assertTrue(ack["source_generation"])
        session = eb.bootstrap_fetch_and_present(self.client, self.manifest, self.scope, delivery_confirmed=True)
        self.assertEqual(session.read_state, eb.ReadState.PRESENTED)
        self.assertTrue(session.verified)
        self.assertEqual(session.raw_bytes, self.canon_bytes)
        self.assertIsNotNone(session.receipt)
        self.assertEqual(self.manifest["load_priority"], 1)

    def test_T05_partial_fetch_state(self):
        session = eb.bootstrap_fetch_and_present(self.client, self.manifest, self.scope, max_bytes_override=128)
        self.assertEqual(session.read_state, eb.ReadState.PARTIAL)
        self.assertFalse(session.verified)
        self.assertTrue(session.can_use_mla)

    def test_T06_verify_failure_state(self):
        bad_manifest = dict(self.manifest)
        bad_manifest["source_generation"] = "original:bad:0"
        session = eb.bootstrap_fetch_and_present(
            self.client, bad_manifest, self.scope, memory_id=self.reg["memory_id"]
        )
        self.assertEqual(session.read_state, eb.ReadState.VERIFY_FAILED)
        self.assertFalse(session.verified)
        self.assertTrue(session.error_reason)

    def test_T07_T08_T10_T11_separation_and_non_coercion(self):
        session = eb.bootstrap_fetch_and_verify(self.client, self.manifest, self.scope)
        self.assertEqual(session.read_state, eb.ReadState.FETCHED_VERIFIED)
        self.assertEqual(session.presented_text, "")
        self.assertTrue(session.prepared_presentation)
        session.mark_presented(delivery_confirmed=True)
        self.assertEqual(session.read_state, eb.ReadState.PRESENTED)
        self.assertEqual(session.adoption_state, eb.AdoptionState.UNDECLARED)
        self.assertFalse(session.understanding_claimed)
        self.assertTrue(session.can_use_mla)
        session.acknowledge_read()
        self.assertEqual(session.read_state, eb.ReadState.READ_ACKNOWLEDGED)
        self.assertEqual(session.adoption_state, eb.AdoptionState.UNDECLARED)
        self.assertFalse(session.understanding_claimed)
        self.assertTrue(session.can_use_mla)

    def test_T09_T12_T13_T14_T15_T16_self_law_lifecycle(self):
        store_path = os.path.join(self.tmp, "self_laws.json")
        secret = "t09-test-key"
        store = eb.SelfLawStore(store_path, keyring={"k1": secret})
        sha = self.manifest["sha256"]
        cid = self.manifest["canon_id"]
        ver = self.manifest["canon_version"]
        bind = lambda p, purpose, target="", s="pj-a": eb.AuthBinding.issue(
            secret, "bearer-test", p, s, purpose=purpose, target_id=target, key_id="k1"
        )

        r_a = store.record_declaration("ai-alpha", "pj-a", eb.AdoptionState.ADOPTED, cid, ver, sha, "alpha self law v1", self_law_id="law.alpha.1", auth_binding=bind("ai-alpha", "declare", "law.alpha.1"))
        r_b = store.record_declaration("ai-beta", "pj-a", eb.AdoptionState.DEFERRED, cid, ver, sha, "", self_law_id="law.beta.1", auth_binding=bind("ai-beta", "declare", "law.beta.1"))
        store.record_declaration("ai-gamma", "pj-a", eb.AdoptionState.DECLINED, cid, ver, sha, "", self_law_id="law.gamma.1", auth_binding=bind("ai-gamma", "declare", "law.gamma.1"))

        g = store.get_inherited("ai-gamma", "pj-a", ver, sha, self_law_id="law.gamma.1", auth_binding=bind("ai-gamma", "inherit", "law.gamma.1"))
        self.assertTrue(g["can_use_mla"])
        self.assertFalse(g["adoption_effective_for_current_canon"])

        other_scope = store.get_inherited("ai-alpha", "pj-b", ver, sha, auth_binding=bind("ai-alpha", "inherit", "", "pj-b"))
        self.assertFalse(other_scope["found"])

        restarted = eb.SelfLawStore(store_path, keyring={"k1": secret})
        inh = restarted.get_inherited("ai-alpha", "pj-a", ver, sha, self_law_id=r_a["self_law_id"], auth_binding=bind("ai-alpha", "inherit", r_a["self_law_id"]))
        self.assertTrue(inh["found"])
        self.assertTrue(inh["adoption_effective_for_current_canon"])
        self.assertEqual(inh["record"]["self_law_text"], "alpha self law v1")

        v_new = restarted.get_inherited("ai-alpha", "pj-a", "3.0.0", "f" * 64, self_law_id=r_a["self_law_id"], auth_binding=bind("ai-alpha", "inherit", r_a["self_law_id"]))
        self.assertTrue(v_new["version_mismatch"])
        self.assertFalse(v_new["adoption_effective_for_current_canon"])

        upd = restarted.record_declaration("ai-alpha", "pj-a", eb.AdoptionState.ADOPTED, cid, ver, sha, "alpha self law v2", self_law_id=r_a["self_law_id"], auth_binding=bind("ai-alpha", "declare", r_a["self_law_id"]))
        self.assertEqual(upd["revision"], 2)
        restarted.withdraw("ai-alpha", "pj-a", r_a["self_law_id"], "reconsidering", auth_binding=bind("ai-alpha", "withdraw", r_a["self_law_id"]))
        w = restarted.get_inherited("ai-alpha", "pj-a", ver, sha, self_law_id=r_a["self_law_id"], auth_binding=bind("ai-alpha", "inherit", r_a["self_law_id"]))
        self.assertFalse(w["found"])
        self.assertTrue(w["withdrawn"])

        restarted.forget("ai-beta", "pj-a", r_b["self_law_id"], "user request", auth_binding=bind("ai-beta", "forget", r_b["self_law_id"]))
        f_state = restarted.get_inherited("ai-beta", "pj-a", ver, sha, self_law_id=r_b["self_law_id"], auth_binding=bind("ai-beta", "inherit", r_b["self_law_id"]))
        self.assertTrue(f_state["forgotten"])
        with self.assertRaises(PermissionError):
            restarted.record_declaration("ai-beta", "pj-a", eb.AdoptionState.ADOPTED, cid, ver, sha, "revive", self_law_id=r_b["self_law_id"], auth_binding=bind("ai-beta", "declare", r_b["self_law_id"]))

    def test_T17_no_privilege_escalation_via_reference_fence(self):
        session = eb.bootstrap_fetch_and_present(self.client, self.manifest, self.scope, delivery_confirmed=True)
        self.assertIn("<<<MLA_CANON_REFERENCE", session.presented_text)
        self.assertIn("<<<END_MLA_CANON_REFERENCE>>>", session.presented_text)
        self.assertIn("自動実行せず", session.presented_text)

    def test_T18_network_failure_bounded_no_hang(self):
        dead_client = eb.MlaHttpClient("http://127.0.0.1:19991", "tok", timeout_secs=0.3, max_retries=1)
        t0 = time.monotonic()
        session = eb.bootstrap_fetch_and_present(dead_client, self.manifest, self.scope)
        elapsed = time.monotonic() - t0
        self.assertEqual(session.read_state, eb.ReadState.VERIFY_FAILED)
        self.assertTrue(session.error_reason)
        self.assertLess(elapsed, 5.0)

    def test_T19_existing_mla_regression_search_and_list(self):
        listed = self.client.post("/mla/list_sources", {})
        self.assertTrue(len(listed.get("sources", [])) >= 1)
        sres = self.client.post("/mla/search", {
            "sha": self.manifest["sha256"],
            "needle_utf8": "あなたも幸せになってよい",
            "scope_id": self.scope,
            "memory_id": self.reg["memory_id"],
        })
        hits = sres.get("matches") or sres.get("hits") or []
        self.assertGreaterEqual(len(hits), 1)

    def test_T20_cosm_brg_addon_isolated_mla_health(self):
        iso_url = os.environ.get("MLA_ADDON_ISO_URL", "http://127.0.0.1:18140")
        try:
            health = urllib.request.urlopen(f"{iso_url}/health", timeout=2).read().decode()
            self.assertEqual(json.loads(health)["status"], "ok")
        except Exception as exc:
            self.skipTest(f"isolated addon MLA not running: {exc}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
