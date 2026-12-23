#!/usr/bin/env python3
"""FC-003 acceptance tests updated for FC-004 purpose-bound AuthBinding & relative paths."""
import hashlib
import json
import multiprocessing
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR))

import ethics_bootstrap as eb
import mcp_bootstrap_client as mbc


def _mp_worker(store_path: str, secret: str, idx: int) -> None:
    store = eb.SelfLawStore(store_path, keyring={"k1": secret})
    b = eb.AuthBinding.issue(secret, "bearer-mp", f"ai-{idx}", "pj-mp", purpose="declare", target_id=f"law.{idx}", key_id="k1")
    store.record_declaration(
        f"ai-{idx}", "pj-mp", eb.AdoptionState.ADOPTED,
        "ethics.canon", "2.0.0", "a" * 64, f"law-{idx}", self_law_id=f"law.{idx}", auth_binding=b
    )


def _load_live_token() -> str:
    env_tok = os.environ.get("MLA_HTTP_TOKEN", "")
    if env_tok:
        return env_tok
    env_path = Path.home() / ".config" / "mla" / "mla-mcp.env"
    if not env_path.is_file():
        return ""
    for line in env_path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line.startswith("MLA_HTTP_TOKEN="):
            return line.split("=", 1)[1].strip().strip('"').strip("'")
    return ""


class TestEthicsFC003(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="mla_fc003_")
        self.store_path = os.path.join(self.tmp, "self_laws.json")
        self.secret = "fc003-test-signing-key"
        self.sha = "a" * 64

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def _bind(self, principal: str, purpose: str, target_id: str = "", scope: str = "pj-a", key_id: str = "k1", nonce: str | None = None, secret: str | None = None):
        return eb.AuthBinding.issue(secret or self.secret, "bearer-x", principal, scope, purpose=purpose, target_id=target_id, key_id=key_id, nonce=nonce)

    def test_FC_03_01_fail_closed_auth_replay_and_key_revocation(self):
        unconfigured = eb.SelfLawStore(self.store_path)
        with self.assertRaises(PermissionError):
            unconfigured.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "x", self_law_id="law.1")
        inh = unconfigured.get_inherited("ai-1", "pj-a", "2.0.0", self.sha)
        self.assertFalse(inh["found"])
        self.assertEqual(inh["reason"], "UNAUTHENTICATED_PRINCIPAL")
        self.assertTrue(inh["can_use_mla"])

        store = eb.SelfLawStore(self.store_path, keyring={"k1": self.secret, "k2": "other"}, revoked_key_ids={"k-old"})
        b1 = self._bind("ai-1", "declare", "law.1", nonce="fixed-nonce-1")
        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "v1", self_law_id="law.1", auth_binding=b1)
        with self.assertRaises(PermissionError) as ctx:
            store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "v2", self_law_id="law.1", auth_binding=b1)
        self.assertIn("REPLAY", str(ctx.exception))

        b_rev = self._bind("ai-1", "declare", "law.2", key_id="k-old", secret="old")
        with self.assertRaises(PermissionError):
            store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "x", self_law_id="law.2", auth_binding=b_rev)

    def test_FC_03_02_explicit_active_pointer_no_fallback_to_A(self):
        store = eb.SelfLawStore(self.store_path, keyring={"k1": self.secret})
        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "law A", self_law_id="law.A", auth_binding=self._bind("ai-1", "declare", "law.A"))
        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "law B", self_law_id="law.B", auth_binding=self._bind("ai-1", "declare", "law.B"))
        store.withdraw("ai-1", "pj-a", "law.B", "pause B", auth_binding=self._bind("ai-1", "withdraw", "law.B"))
        after_w = store.get_inherited("ai-1", "pj-a", "2.0.0", self.sha, auth_binding=self._bind("ai-1", "inherit"))
        self.assertFalse(after_w["found"])
        self.assertEqual(after_w["reason"], "NO_ACTIVE_SELF_LAW")

        store.select_active("ai-1", "pj-a", "law.A", auth_binding=self._bind("ai-1", "select_active", "law.A"))
        back_a = store.get_inherited("ai-1", "pj-a", "2.0.0", self.sha, auth_binding=self._bind("ai-1", "inherit"))
        self.assertTrue(back_a["found"])
        self.assertEqual(back_a["self_law_id"], "law.A")

        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "law C", self_law_id="law.C", auth_binding=self._bind("ai-1", "declare", "law.C"))
        store.forget("ai-1", "pj-a", "law.C", "forget C", auth_binding=self._bind("ai-1", "forget", "law.C"))
        after_f = store.get_inherited("ai-1", "pj-a", "2.0.0", self.sha, auth_binding=self._bind("ai-1", "inherit"))
        self.assertFalse(after_f["found"])
        self.assertEqual(after_f["reason"], "NO_ACTIVE_SELF_LAW")
        with self.assertRaises(PermissionError):
            store.select_active("ai-1", "pj-a", "law.C", auth_binding=self._bind("ai-1", "select_active", "law.C"))

    def test_FC_03_03_restore_contract_gating_and_reconcile(self):
        store = eb.SelfLawStore(self.store_path, keyring={"k1": self.secret})
        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "law A", self_law_id="law.A", auth_binding=self._bind("ai-1", "declare", "law.A"))
        tomb = store.forget("ai-1", "pj-a", "law.A", "user forget", auth_binding=self._bind("ai-1", "forget", "law.A"))

        store.begin_restore("test_restore")
        # Stale backup overwriting self_laws.json must NOT clear independent restore gate (FC-04-02)
        stale = {
            "schema_version": 4,
            "last_tombstone_generation": 0,
            "active_pointer": {"ai-1::pj-a": "law.A"},
            "used_nonces": {},
            "records": {"ai-1::pj-a::law.A": {"principal_id": "ai-1", "scope_id": "pj-a", "self_law_id": "law.A", "adoption_state": "ADOPTED", "canon_ref": {"canon_version": "2.0.0", "canon_sha256": self.sha}, "withdrawn": False}},
            "tombstones": {},
        }
        with open(self.store_path, "w", encoding="utf-8") as f:
            json.dump(stale, f)

        restarted = eb.SelfLawStore(self.store_path, keyring={"k1": self.secret})
        during = restarted.get_inherited("ai-1", "pj-a", "2.0.0", self.sha, auth_binding=self._bind("ai-1", "inherit"))
        self.assertEqual(during["reason"], "RESTORE_IN_PROGRESS")

        ev = eb.sign_restore_evidence(self.secret, generation=5, tombstones={"ai-1::pj-a::law.A": tomb})
        ev_path = os.path.join(self.tmp, "evidence.json")
        with open(ev_path, "w", encoding="utf-8") as f:
            json.dump(ev, f)
        res = restarted.complete_restore_with_evidence(ev_path, self.secret, min_generation=1)
        self.assertEqual(res["removed_forgotten"], 1)
        self.assertEqual(res["cleared_pointers"], 1)
        after = restarted.get_inherited("ai-1", "pj-a", "2.0.0", self.sha, auth_binding=self._bind("ai-1", "inherit"))
        self.assertEqual(after["reason"], "NO_ACTIVE_SELF_LAW")

    def test_FC_03_05_multiprocess_contention(self):
        procs = [multiprocessing.Process(target=_mp_worker, args=(self.store_path, self.secret, i)) for i in range(6)]
        for p in procs:
            p.start()
        for p in procs:
            p.join(timeout=10)
            self.assertEqual(p.exitcode, 0)
        with open(self.store_path, encoding="utf-8") as f:
            data = json.load(f)
        self.assertEqual(len(data["records"]), 6)

    def test_FC_03_04_and_05_live_mcp_bootstrap_and_multichunk_raw(self):
        token = _load_live_token()
        if not token:
            self.skipTest("live MLA token env missing")
        live_url = os.environ.get("MLA_LIVE_URL", "http://127.0.0.1:18130")
        with open(BASE_DIR / "canon" / "canon_manifest.json", encoding="utf-8") as f:
            manifest = json.load(f)
        mcp = mbc.MlaMcpClient(f"{live_url}/mcp", token, timeout_secs=5.0)
        init_info, session = mbc.mcp_bootstrap_fetch_and_verify(mcp, manifest, scope_id="default")
        self.assertIn("protocolVersion", init_info)
        self.assertEqual(session.read_state, eb.ReadState.FETCHED_VERIFIED)
        self.assertTrue(session.verified)
        self.assertEqual(session.adoption_state, eb.AdoptionState.UNDECLARED)
        self.assertTrue(session.can_use_mla)

        rep_sha = "a9714df563ae5f3659a32c4139759b6095bd0859fca4d9b81bdb0356fcb22577"
        total = 7108
        assembled = bytearray()
        for start in range(0, total, 1024):
            end = min(total, start + 1024)
            rd = mcp.call_tool("mla_read", {
                "sha": rep_sha, "start": start, "end": end,
                "resolution": "RAW", "scope_id": "default", "memory_id": "ethics.report.001"
            })
            assembled.extend(bytes(rd["bytes"]))
        self.assertEqual(len(assembled), total)
        self.assertEqual(hashlib.sha256(bytes(assembled)).hexdigest(), rep_sha)


if __name__ == "__main__":
    unittest.main(verbosity=2)
