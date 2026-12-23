#!/usr/bin/env python3
"""FC-004 acceptance tests: purpose/target mismatch, inherit nonce replay,
stale/ambiguous/unsigned restore evidence rejection, MCP error handling."""
import json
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


class TestEthicsFC004(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="mla_fc004_")
        self.store_path = os.path.join(self.tmp, "self_laws.json")
        self.secret = "fc004-signing-key"
        self.sha = "b" * 64

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def _bind(self, purpose: str, target_id: str = "", nonce: str | None = None):
        return eb.AuthBinding.issue(self.secret, "bearer-1", "ai-1", "pj-a", purpose=purpose, target_id=target_id, key_id="k1", nonce=nonce)

    def test_FC_04_01_purpose_and_target_mismatch_and_inherit_nonce_replay(self):
        store = eb.SelfLawStore(self.store_path, keyring={"k1": self.secret})
        # Wrong purpose
        with self.assertRaises(PermissionError) as c1:
            store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "x", self_law_id="law.A", auth_binding=self._bind("withdraw", "law.A"))
        self.assertEqual(str(c1.exception), "PURPOSE_MISMATCH")

        # Wrong target_id
        with self.assertRaises(PermissionError) as c2:
            store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "x", self_law_id="law.A", auth_binding=self._bind("declare", "law.OTHER"))
        self.assertEqual(str(c2.exception), "TARGET_ID_MISMATCH")

        # Valid declare
        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.sha, "x", self_law_id="law.A", auth_binding=self._bind("declare", "law.A"))

        # Single-use nonce consumed on get_inherited()
        b_inh = self._bind("inherit", "", nonce="inh-nonce-once")
        r1 = store.get_inherited("ai-1", "pj-a", "2.0.0", self.sha, auth_binding=b_inh)
        self.assertTrue(r1["found"])
        r2 = store.get_inherited("ai-1", "pj-a", "2.0.0", self.sha, auth_binding=b_inh)
        self.assertFalse(r2["found"])
        self.assertEqual(r2["reason"], "BINDING_REPLAY_DETECTED")
        self.assertTrue(r2["can_use_mla"])

    def test_FC_04_03_restore_evidence_authenticity_freshness_empty_distinction(self):
        store = eb.SelfLawStore(self.store_path, keyring={"k1": self.secret})
        store.begin_restore("fc004")

        ev_path = os.path.join(self.tmp, "ev.json")

        # 1. Ambiguous empty tombstones (explicitly_empty=False) must fail
        with open(ev_path, "w", encoding="utf-8") as f:
            json.dump(eb.sign_restore_evidence(self.secret, generation=1, tombstones={}, explicitly_empty=False), f)
        with self.assertRaises(RuntimeError) as e1:
            store.complete_restore_with_evidence(ev_path, self.secret, min_generation=1)
        self.assertEqual(str(e1.exception), "RESTORE_EMPTY_NOT_EXPLICIT")

        # 2. Tampered signature must fail
        bad = eb.sign_restore_evidence(self.secret, generation=2, tombstones={}, explicitly_empty=True)
        bad["generation"] = 99
        with open(ev_path, "w", encoding="utf-8") as f:
            json.dump(bad, f)
        with self.assertRaises(RuntimeError) as e2:
            store.complete_restore_with_evidence(ev_path, self.secret, min_generation=1)
        self.assertEqual(str(e2.exception), "RESTORE_SIGNATURE_INVALID")

        # 3. Stale generation must fail
        with open(ev_path, "w", encoding="utf-8") as f:
            json.dump(eb.sign_restore_evidence(self.secret, generation=1, tombstones={}, explicitly_empty=True), f)
        with self.assertRaises(RuntimeError) as e3:
            store.complete_restore_with_evidence(ev_path, self.secret, min_generation=5)
        self.assertEqual(str(e3.exception), "RESTORE_EVIDENCE_STALE")

        # 4. Valid explicitly empty & fresh evidence clears restore gate
        with open(ev_path, "w", encoding="utf-8") as f:
            json.dump(eb.sign_restore_evidence(self.secret, generation=5, tombstones={}, explicitly_empty=True), f)
        ok = store.complete_restore_with_evidence(ev_path, self.secret, min_generation=5)
        self.assertEqual(ok["generation"], 5)
        self.assertFalse(os.path.exists(store.restore_gate_path))

    def test_FC_04_04_mcp_unreachable_sets_verify_failed_without_crash(self):
        with open(BASE_DIR / "canon" / "canon_manifest.json", encoding="utf-8") as f:
            manifest = json.load(f)
        mcp = mbc.MlaMcpClient("http://127.0.0.1:19992/mcp", "tok", timeout_secs=0.3)
        info, session = mbc.mcp_bootstrap_fetch_and_verify(mcp, manifest)
        self.assertEqual(info, {})
        self.assertEqual(session.read_state, eb.ReadState.VERIFY_FAILED)
        self.assertTrue(session.error_reason)
        self.assertTrue(session.can_use_mla)


if __name__ == "__main__":
    unittest.main(verbosity=2)
