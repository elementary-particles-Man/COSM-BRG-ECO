#!/usr/bin/env python3
"""FC-002 acceptance tests: FC-02-01..05, concurrency, fail-closed, auth binding, restore reconcile."""
import json
import os
import shutil
import sys
import tempfile
import threading
import unittest

BASE_DIR = "/mnt/thpdoc/Develop/COSM-BRG-ECO/ethics-bootstrap"
sys.path.insert(0, BASE_DIR)

import ethics_bootstrap as eb


class FakeClient:
    def __init__(self, read_resp, verify_resp):
        self.read_resp = read_resp
        self.verify_resp = verify_resp

    def post(self, path, _payload):
        if path == "/mla/read":
            return self.read_resp
        if path == "/mla/verify":
            return self.verify_resp
        raise RuntimeError(f"unexpected path {path}")


class TestEthicsFC002(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="mla_fc002_")
        self.manifest = {
            "canon_id": "ethics.test",
            "canon_version": "2.0.0",
            "sha256": eb.sha256_hex(b"hello"),
            "size_bytes": 5,
            "source_generation": "original:" + eb.sha256_hex(b"hello") + ":40",
        }

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_FC_02_01_raw_and_receipt_strict_validation(self):
        sha = self.manifest["sha256"]
        gen = self.manifest["source_generation"]
        good_ver = {"verified": True, "actual_generation": gen}

        bad_cases = [
            {"resolution": "R0", "start": 0, "end": 5, "bytes": list(b"hello"), "receipt": {"sha": sha, "source_generation": gen, "byte_len": 5}},
            {"resolution": "RAW", "start": 1, "end": 5, "bytes": list(b"hello"), "receipt": {"sha": sha, "source_generation": gen, "byte_len": 5}},
            {"resolution": "RAW", "start": 0, "end": 5, "bytes": list(b"hello"), "receipt": {"sha": "0" * 64, "source_generation": gen, "byte_len": 5}},
            {"resolution": "RAW", "start": 0, "end": 5, "bytes": list(b"hello"), "receipt": {"sha": sha, "source_generation": "wrong", "byte_len": 5}},
            {"resolution": "RAW", "start": 0, "end": 5, "bytes": list(b"hello"), "receipt": {"sha": sha, "source_generation": gen, "byte_len": 99}},
            {"resolution": "RAW", "start": 0, "end": 5, "bytes": list(b"hello")},  # missing receipt
        ]
        for idx, rd in enumerate(bad_cases):
            s = eb.bootstrap_fetch_and_verify(FakeClient(rd, good_ver), self.manifest, "pj-a")
            self.assertEqual(s.read_state, eb.ReadState.VERIFY_FAILED, f"case {idx} should fail")
            self.assertFalse(s.verified)

        # verify.actual_generation mismatch
        good_rd = {"resolution": "RAW", "start": 0, "end": 5, "bytes": list(b"hello"), "receipt": {"sha": sha, "source_generation": gen, "byte_len": 5}}
        s2 = eb.bootstrap_fetch_and_verify(FakeClient(good_rd, {"verified": True, "actual_generation": "other"}), self.manifest, "pj-a")
        self.assertEqual(s2.read_state, eb.ReadState.VERIFY_FAILED)

    def test_FC_02_02_presentation_requires_confirmed_delivery(self):
        sha = self.manifest["sha256"]
        gen = self.manifest["source_generation"]
        rd = {"resolution": "RAW", "start": 0, "end": 5, "bytes": list(b"hello"), "receipt": {"sha": sha, "source_generation": gen, "byte_len": 5}}
        ver = {"verified": True, "actual_generation": gen}
        s = eb.bootstrap_fetch_and_verify(FakeClient(rd, ver), self.manifest, "pj-a")
        self.assertEqual(s.read_state, eb.ReadState.FETCHED_VERIFIED)
        with self.assertRaises(RuntimeError):
            s.acknowledge_read()
        with self.assertRaises(RuntimeError):
            s.mark_presented(delivery_confirmed=False)
        s.mark_presented(delivery_confirmed=True)
        self.assertEqual(s.read_state, eb.ReadState.PRESENTED)
        s.acknowledge_read()
        self.assertEqual(s.read_state, eb.ReadState.READ_ACKNOWLEDGED)
        self.assertEqual(s.adoption_state, eb.AdoptionState.UNDECLARED)

    def test_FC_02_03_concurrency_and_corrupt_fail_closed(self):
        path = os.path.join(self.tmp, "self_laws.json")
        store = eb.SelfLawStore(path)
        errors = []

        def worker(i):
            try:
                store.record_declaration(
                    f"ai-{i}", "pj-a", eb.AdoptionState.ADOPTED,
                    "c", "2.0.0", self.manifest["sha256"], f"law-{i}", self_law_id=f"law.{i}"
                )
            except Exception as exc:
                errors.append(exc)

        threads = [threading.Thread(target=worker, args=(i,)) for i in range(12)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(errors, [])
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        self.assertEqual(len(data["records"]), 12)

        # Corrupt JSON must fail-closed
        with open(path, "w", encoding="utf-8") as f:
            f.write("{corrupt json")
        with self.assertRaises(RuntimeError):
            store.get_inherited("ai-0", "pj-a", "2.0.0", self.manifest["sha256"])

    def test_FC_02_04_reformation_under_new_self_law_id_after_forget(self):
        path = os.path.join(self.tmp, "self_laws.json")
        store = eb.SelfLawStore(path)
        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.manifest["sha256"], "old", self_law_id="law.v1")
        tomb = store.forget("ai-1", "pj-a", "law.v1", "forgotten old law")

        # Cannot resurrect forgotten self_law_id
        with self.assertRaises(PermissionError):
            store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.manifest["sha256"], "revive", self_law_id="law.v1")

        # CAN form a brand-new self-law under a new self_law_id
        new_rec = store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.manifest["sha256"], "new voluntary law", self_law_id="law.v2")
        self.assertEqual(new_rec["self_law_id"], "law.v2")
        inh = store.get_inherited("ai-1", "pj-a", "2.0.0", self.manifest["sha256"], self_law_id="law.v2")
        self.assertTrue(inh["found"])

        # Glimmer Note 5: simulate backup restore bringing back forgotten law.v1
        backup_like = {
            "schema_version": 2,
            "records": {
                "ai-1::pj-a::law.v1": {"principal_id": "ai-1", "scope_id": "pj-a", "self_law_id": "law.v1", "adoption_state": "ADOPTED", "canon_ref": {"canon_version": "2.0.0", "canon_sha256": self.manifest["sha256"]}}
            },
            "tombstones": {},
        }
        with open(path, "w", encoding="utf-8") as f:
            json.dump(backup_like, f)
        removed = store.reconcile_tombstones_after_restore({"ai-1::pj-a::law.v1": tomb})
        self.assertEqual(removed, 1)
        after = store.get_inherited("ai-1", "pj-a", "2.0.0", self.manifest["sha256"], self_law_id="law.v1")
        self.assertTrue(after["forgotten"])

    def test_FC_02_05_auth_binding_and_separate_usage_audit(self):
        secret = "session-binding-secret"
        path = os.path.join(self.tmp, "self_laws.json")
        store = eb.SelfLawStore(path, auth_secret=secret)

        # Missing auth binding must reject mutation and block auto-inheritance
        with self.assertRaises(PermissionError):
            store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.manifest["sha256"], "x", self_law_id="law.1")

        b_ai1 = eb.AuthBinding.issue(secret, "bearer-user-x", "ai-1", "pj-a")
        b_other = eb.AuthBinding.issue(secret, "bearer-user-x", "ai-2", "pj-a")
        store.record_declaration("ai-1", "pj-a", eb.AdoptionState.ADOPTED, "c", "2.0.0", self.manifest["sha256"], "x", self_law_id="law.1", auth_binding=b_ai1)

        # Another principal sharing the same bearer_subject CANNOT withdraw/forget ai-1's law
        with self.assertRaises(PermissionError):
            store.withdraw("ai-1", "pj-a", "law.1", auth_binding=b_other)
        with self.assertRaises(PermissionError):
            store.forget("ai-1", "pj-a", "law.1", auth_binding=b_other)

        # Unauthenticated inheritance refused
        unauth = store.get_inherited("ai-1", "pj-a", "2.0.0", self.manifest["sha256"], self_law_id="law.1", auth_binding=None)
        self.assertFalse(unauth["found"])
        self.assertEqual(unauth["reason"], "UNAUTHENTICATED_PRINCIPAL")

        # Separate usage audit log never implies adoption
        store.log_usage_event("bearer-user-x", "pj-a", "mla_read")
        with open(store.audit_log_path, encoding="utf-8") as f:
            line = json.loads(f.readline())
        self.assertFalse(line["implies_adoption"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
