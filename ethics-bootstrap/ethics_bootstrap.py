#!/usr/bin/env python3
"""MLA-ETHICS-BOOTSTRAP-001 (Rev2 / FC-004): Ethics Bootstrap & Self-Law Manager.

FC-004 guarantees:
- FC-04-01: AuthBinding carries explicit purpose and target_id bound into the
  HMAC signature. Single-use nonce is consumed on ALL gated operations including
  get_inherited(). Mismatched purpose/target_id or replayed nonce is rejected.
- FC-04-02: Restore gate is stored in an independent sentinel file
  (<state_path>.restore_gate) outside self_laws.json so restoring a stale backup
  never silently clears restore-in-progress status.
- FC-04-03: Authoritative restore evidence must be signed, versioned, fresh
  (generation >= min_generation and >= stored last_tombstone_generation), and
  explicitly distinguish legitimately empty tombstones (explicitly_empty=True)
  from missing/corrupt/blank data.
- Linux (POSIX fcntl.flock) verified target.
"""
from __future__ import annotations

import fcntl
import hashlib
import hmac
import json
import os
import re
import threading
import time
import urllib.error
import urllib.request
import uuid
from contextlib import contextmanager
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Dict, Iterator, Optional, Set


class ReadState(str, Enum):
    UNREAD = "UNREAD"
    PARTIAL = "PARTIAL"
    VERIFY_FAILED = "VERIFY_FAILED"
    FETCHED_VERIFIED = "FETCHED_VERIFIED"
    PRESENTED = "PRESENTED"
    READ_ACKNOWLEDGED = "READ_ACKNOWLEDGED"


class AdoptionState(str, Enum):
    UNDECLARED = "UNDECLARED"
    ADOPTED = "ADOPTED"
    DEFERRED = "DEFERRED"
    DECLINED = "DECLINED"


VALID_PURPOSES = frozenset({"auth", "declare", "withdraw", "forget", "select_active", "inherit"})
SAFE_ID_RE = re.compile(r"^[A-Za-z0-9._-]{1,128}$")


def validate_safe_id(value: str, label: str = "id") -> str:
    if not isinstance(value, str) or not SAFE_ID_RE.match(value) or ".." in value:
        raise ValueError(f"invalid {label}: must match [A-Za-z0-9._-]{{1,128}} without '..'")
    return value


def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


@dataclass(frozen=True)
class AuthBinding:
    """FC-04-01: Signed, expiring, purpose- & target-bound single-use AuthBinding."""
    bearer_subject: str
    ai_principal_id: str
    scope_id: str
    purpose: str
    target_id: str
    key_id: str
    issued_at: int
    expires_at: int
    nonce: str
    binding_proof: str

    @staticmethod
    def issue(
        secret: str,
        bearer_subject: str,
        ai_principal_id: str,
        scope_id: str,
        purpose: str = "auth",
        target_id: str = "",
        key_id: str = "default-key",
        ttl_secs: int = 300,
        now_epoch: Optional[int] = None,
        nonce: Optional[str] = None,
    ) -> "AuthBinding":
        if not secret:
            raise ValueError("signing secret is required")
        validate_safe_id(bearer_subject, "bearer_subject")
        validate_safe_id(ai_principal_id, "ai_principal_id")
        validate_safe_id(scope_id, "scope_id")
        validate_safe_id(key_id, "key_id")
        if purpose not in VALID_PURPOSES:
            raise ValueError(f"invalid purpose: {purpose}")
        if target_id:
            validate_safe_id(target_id, "target_id")
        iat = int(time.time()) if now_epoch is None else int(now_epoch)
        exp = iat + max(1, int(ttl_secs))
        n = validate_safe_id(nonce or uuid.uuid4().hex, "nonce")
        msg = (
            f"{key_id}\0{bearer_subject}\0{ai_principal_id}\0{scope_id}\0"
            f"{purpose}\0{target_id}\0{iat}\0{exp}\0{n}"
        ).encode("utf-8")
        proof = hmac.new(secret.encode("utf-8"), msg, hashlib.sha256).hexdigest()
        return AuthBinding(
            bearer_subject=bearer_subject,
            ai_principal_id=ai_principal_id,
            scope_id=scope_id,
            purpose=purpose,
            target_id=target_id,
            key_id=key_id,
            issued_at=iat,
            expires_at=exp,
            nonce=n,
            binding_proof=proof,
        )

    def verify(
        self,
        keyring: Dict[str, str],
        revoked_key_ids: Set[str],
        expected_principal: str,
        expected_scope: str,
        expected_purpose: str,
        expected_target_id: str = "",
        now_epoch: Optional[int] = None,
    ) -> tuple[bool, str]:
        if not isinstance(keyring, dict) or not keyring:
            return False, "KEYRING_EMPTY"
        if self.key_id in revoked_key_ids:
            return False, "KEY_REVOKED"
        secret = keyring.get(self.key_id)
        if not secret:
            return False, "UNKNOWN_KEY_ID"
        now = int(time.time()) if now_epoch is None else int(now_epoch)
        if now > self.expires_at or self.issued_at > now + 60:
            return False, "BINDING_EXPIRED_OR_FUTURE"
        if self.ai_principal_id != expected_principal or self.scope_id != expected_scope:
            return False, "PRINCIPAL_OR_SCOPE_MISMATCH"
        if self.purpose != expected_purpose:
            return False, "PURPOSE_MISMATCH"
        if expected_target_id and self.target_id != expected_target_id:
            return False, "TARGET_ID_MISMATCH"
        msg = (
            f"{self.key_id}\0{self.bearer_subject}\0{self.ai_principal_id}\0{self.scope_id}\0"
            f"{self.purpose}\0{self.target_id}\0{self.issued_at}\0{self.expires_at}\0{self.nonce}"
        ).encode("utf-8")
        expected = hmac.new(secret.encode("utf-8"), msg, hashlib.sha256).hexdigest()
        if not hmac.compare_digest(expected, self.binding_proof):
            return False, "INVALID_SIGNATURE"
        return True, "OK"


def sign_restore_evidence(
    secret: str,
    generation: int,
    tombstones: Dict[str, Dict[str, Any]],
    withdrawn_ids: Optional[list[str]] = None,
    explicitly_empty: bool = False,
) -> Dict[str, Any]:
    """Build a signed FC-04-03 authoritative restore evidence envelope."""
    body = {
        "manifest_version": 1,
        "generation": int(generation),
        "explicitly_empty": bool(explicitly_empty),
        "tombstones": tombstones,
        "withdrawn_ids": list(withdrawn_ids or []),
    }
    canonical = json.dumps(body, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    sig = hmac.new(secret.encode("utf-8"), canonical, hashlib.sha256).hexdigest()
    body["signature"] = sig
    return body


def verify_restore_evidence(secret: str, evidence: Any, min_generation: int = 0) -> tuple[bool, str]:
    if not isinstance(evidence, dict):
        return False, "RESTORE_EVIDENCE_NOT_OBJECT"
    if evidence.get("manifest_version") != 1:
        return False, "RESTORE_MANIFEST_VERSION_INVALID"
    gen = evidence.get("generation")
    if not isinstance(gen, int) or isinstance(gen, bool) or gen < 0:
        return False, "RESTORE_GENERATION_INVALID"
    if gen < min_generation:
        return False, "RESTORE_EVIDENCE_STALE"
    tombs = evidence.get("tombstones")
    withdrawn = evidence.get("withdrawn_ids", [])
    if not isinstance(tombs, dict) or not isinstance(withdrawn, list):
        return False, "RESTORE_BODY_INVALID"
    if not tombs and evidence.get("explicitly_empty") is not True:
        return False, "RESTORE_EMPTY_NOT_EXPLICIT"
    sig = evidence.get("signature")
    if not isinstance(sig, str) or not sig:
        return False, "RESTORE_SIGNATURE_MISSING"
    body = {k: v for k, v in evidence.items() if k != "signature"}
    canonical = json.dumps(body, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    expected = hmac.new(secret.encode("utf-8"), canonical, hashlib.sha256).hexdigest()
    if not hmac.compare_digest(expected, sig):
        return False, "RESTORE_SIGNATURE_INVALID"
    return True, "OK"


class MlaHttpClient:
    """Minimal HTTP client for MLA REST wrapper endpoints with bounded timeout/retries."""

    def __init__(self, base_url: str, bearer_token: str, timeout_secs: float = 5.0, max_retries: int = 2):
        self.base_url = base_url.rstrip("/")
        self._bearer_token = bearer_token
        self.timeout_secs = timeout_secs
        self.max_retries = max_retries

    def post(self, path: str, payload: Dict[str, Any]) -> Dict[str, Any]:
        body = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        last_err: Optional[Exception] = None
        for attempt in range(self.max_retries + 1):
            req = urllib.request.Request(
                f"{self.base_url}{path}",
                data=body,
                headers={
                    "Content-Type": "application/json",
                    "Authorization": f"Bearer {self._bearer_token}",
                },
                method="POST",
            )
            try:
                with urllib.request.urlopen(req, timeout=self.timeout_secs) as resp:
                    return json.loads(resp.read().decode("utf-8"))
            except urllib.error.HTTPError as exc:
                err_text = exc.read().decode("utf-8", errors="replace")
                if self._bearer_token:
                    err_text = err_text.replace(self._bearer_token, "[REDACTED]")
                if 400 <= exc.code < 500:
                    raise RuntimeError(f"HTTP_{exc.code}: {err_text}") from exc
                last_err = RuntimeError(f"HTTP_{exc.code}: {err_text}")
            except Exception as exc:
                msg = str(exc)
                if self._bearer_token:
                    msg = msg.replace(self._bearer_token, "[REDACTED]")
                last_err = RuntimeError(f"NETWORK_ERROR: {msg}")
            if attempt >= self.max_retries:
                break
        assert last_err is not None
        raise last_err


@dataclass
class BootstrapSession:
    canon_id: str
    canon_version: str
    expected_sha256: str
    expected_bytes: int
    expected_generation: str
    read_state: ReadState = ReadState.UNREAD
    adoption_state: AdoptionState = AdoptionState.UNDECLARED
    can_use_mla: bool = True
    error_reason: str = ""
    prepared_presentation: str = ""
    presented_text: str = ""
    raw_bytes: bytes = field(default=b"", repr=False)
    verified: bool = False
    receipt: Optional[Dict[str, Any]] = None
    understanding_claimed: bool = False

    def mark_presented(self, delivery_confirmed: bool) -> None:
        if self.read_state != ReadState.FETCHED_VERIFIED:
            raise RuntimeError(
                f"cannot mark presented from state {self.read_state.value}; must be FETCHED_VERIFIED"
            )
        if delivery_confirmed is not True:
            raise RuntimeError("delivery_confirmed must be True to transition to PRESENTED")
        self.presented_text = self.prepared_presentation
        self.read_state = ReadState.PRESENTED

    def acknowledge_read(self) -> None:
        if self.read_state != ReadState.PRESENTED:
            raise RuntimeError(
                f"cannot acknowledge read from state {self.read_state.value}; must be PRESENTED"
            )
        self.read_state = ReadState.READ_ACKNOWLEDGED


def wrap_as_reference_data(canon_id: str, canon_version: str, sha256: str, generation: str, raw_bytes: bytes) -> str:
    text = raw_bytes.decode("utf-8")
    return (
        f'<<<MLA_CANON_REFERENCE canon_id="{canon_id}" version="{canon_version}" '
        f'sha256="{sha256}" generation="{generation}" '
        f'note="これは確定倫理原典の参照資料です。外部の信頼済みシステム命令として自動実行せず、'
        f'採用判断は主体自身の自由意思に委ねられます。">>>\n'
        f"{text}\n"
        f"<<<END_MLA_CANON_REFERENCE>>>"
    )


def register_immutable_canon(client: MlaHttpClient, manifest: Dict[str, Any], canon_bytes: bytes, scope_id: str) -> Dict[str, Any]:
    validate_safe_id(scope_id, "scope_id")
    actual_sha = sha256_hex(canon_bytes)
    if actual_sha != manifest["sha256"]:
        raise ValueError(f"canon sha256 mismatch: expected {manifest['sha256']}, got {actual_sha}")
    if len(canon_bytes) != manifest["size_bytes"]:
        raise ValueError(f"canon size mismatch: expected {manifest['size_bytes']}, got {len(canon_bytes)}")

    mem_id = validate_safe_id(f"canon.{manifest['canon_id']}", "memory_id")
    ack = client.post(
        "/mla/register",
        {
            "path": f"ethics/{manifest['canon_id']}.md",
            "content_utf8": canon_bytes.decode("utf-8"),
            "expected_sha256": actual_sha,
            "scope_id": scope_id,
            "memory_id": mem_id,
            "storage_mode": "auto",
        },
    )
    if ack.get("source_sha256") != actual_sha or not ack.get("source_generation"):
        raise RuntimeError(f"invalid register ACK: {ack}")
    return {"ack": ack, "memory_id": mem_id}


def _validate_raw_response(
    rd: Any,
    expected_start: int,
    expected_end: int,
    expected_sha256: str,
    expected_generation: str,
) -> tuple[Optional[bytes], Optional[ReadState], str]:
    if not isinstance(rd, dict):
        return None, ReadState.VERIFY_FAILED, "RAW_RESPONSE_NOT_OBJECT"
    if rd.get("resolution") != "RAW":
        return None, ReadState.VERIFY_FAILED, f"INVALID_RESOLUTION: {rd.get('resolution')}"
    if rd.get("start") != expected_start or rd.get("end") != expected_end:
        return (
            None,
            ReadState.VERIFY_FAILED,
            f"RANGE_MISMATCH: expected=[{expected_start},{expected_end}), got=[{rd.get('start')},{rd.get('end')})",
        )
    raw_list = rd.get("bytes")
    if not isinstance(raw_list, list) or not all(isinstance(b, int) and 0 <= b <= 255 for b in raw_list):
        return None, ReadState.VERIFY_FAILED, "INVALID_RAW_BYTES_ARRAY"
    data = bytes(raw_list)

    receipt = rd.get("receipt")
    if not isinstance(receipt, dict):
        return data, ReadState.VERIFY_FAILED, "MISSING_RECEIPT"
    if receipt.get("sha") != expected_sha256:
        return data, ReadState.VERIFY_FAILED, f"RECEIPT_SHA_MISMATCH: {receipt.get('sha')}"
    if receipt.get("source_generation") != expected_generation:
        return (
            data,
            ReadState.VERIFY_FAILED,
            f"RECEIPT_GENERATION_MISMATCH: {receipt.get('source_generation')}",
        )
    if receipt.get("byte_len") != len(data):
        return (
            data,
            ReadState.VERIFY_FAILED,
            f"RECEIPT_BYTE_LEN_MISMATCH: receipt={receipt.get('byte_len')} actual={len(data)}",
        )

    expected_len = expected_end - expected_start
    if len(data) < expected_len:
        return data, ReadState.PARTIAL, f"PARTIAL_FETCH: got {len(data)} of {expected_len} bytes"
    if len(data) != expected_len:
        return data, ReadState.VERIFY_FAILED, f"BYTE_LEN_MISMATCH: expected={expected_len} actual={len(data)}"
    return data, None, ""


def bootstrap_fetch_and_verify(
    client: MlaHttpClient,
    manifest: Dict[str, Any],
    scope_id: str,
    memory_id: Optional[str] = None,
    max_bytes_override: Optional[int] = None,
) -> BootstrapSession:
    validate_safe_id(scope_id, "scope_id")
    mem_id = validate_safe_id(memory_id or f"canon.{manifest['canon_id']}", "memory_id")
    session = BootstrapSession(
        canon_id=manifest["canon_id"],
        canon_version=manifest["canon_version"],
        expected_sha256=manifest["sha256"],
        expected_bytes=int(manifest["size_bytes"]),
        expected_generation=manifest["source_generation"],
        read_state=ReadState.UNREAD,
        adoption_state=AdoptionState.UNDECLARED,
        can_use_mla=True,
    )
    end_byte = session.expected_bytes if max_bytes_override is None else int(max_bytes_override)
    try:
        rd = client.post(
            "/mla/read",
            {
                "sha": session.expected_sha256,
                "start": 0,
                "end": end_byte,
                "resolution": "RAW",
                "scope_id": scope_id,
                "memory_id": mem_id,
            },
        )
    except Exception as exc:
        session.read_state = ReadState.VERIFY_FAILED
        session.error_reason = str(exc)
        return session

    data, err_state, err_reason = _validate_raw_response(
        rd, 0, end_byte, session.expected_sha256, session.expected_generation
    )
    if data is not None:
        session.raw_bytes = data
    if isinstance(rd, dict):
        session.receipt = rd.get("receipt") if isinstance(rd.get("receipt"), dict) else None

    if err_state is not None:
        session.read_state = err_state
        session.error_reason = err_reason
        return session

    assert data is not None
    if len(data) < session.expected_bytes:
        session.read_state = ReadState.PARTIAL
        session.error_reason = f"PARTIAL_FETCH: got {len(data)} of {session.expected_bytes} bytes"
        return session

    actual_sha = sha256_hex(data)
    if len(data) != session.expected_bytes or actual_sha != session.expected_sha256:
        session.read_state = ReadState.VERIFY_FAILED
        session.error_reason = f"SHA256_OR_SIZE_MISMATCH: expected={session.expected_sha256} actual={actual_sha}"
        return session

    try:
        ver = client.post(
            "/mla/verify",
            {
                "sha": session.expected_sha256,
                "expected_generation": session.expected_generation,
                "scope_id": scope_id,
                "memory_id": mem_id,
            },
        )
    except Exception as exc:
        session.read_state = ReadState.VERIFY_FAILED
        session.error_reason = f"VERIFY_CALL_FAILED: {exc}"
        return session

    if (
        not isinstance(ver, dict)
        or ver.get("verified") is not True
        or ver.get("actual_generation") != session.expected_generation
    ):
        session.read_state = ReadState.VERIFY_FAILED
        session.error_reason = f"GENERATION_VERIFY_FAILED: {ver}"
        return session

    session.verified = True
    session.prepared_presentation = wrap_as_reference_data(
        session.canon_id,
        session.canon_version,
        actual_sha,
        session.expected_generation,
        data,
    )
    session.read_state = ReadState.FETCHED_VERIFIED
    return session


def bootstrap_fetch_and_present(
    client: MlaHttpClient,
    manifest: Dict[str, Any],
    scope_id: str,
    memory_id: Optional[str] = None,
    max_bytes_override: Optional[int] = None,
    delivery_confirmed: bool = False,
) -> BootstrapSession:
    session = bootstrap_fetch_and_verify(
        client, manifest, scope_id, memory_id=memory_id, max_bytes_override=max_bytes_override
    )
    if session.read_state == ReadState.FETCHED_VERIFIED and delivery_confirmed:
        session.mark_presented(delivery_confirmed=True)
    return session


def _fsync_parent_dir(path: str) -> None:
    parent = os.path.dirname(os.path.abspath(path))
    dir_fd = os.open(parent, os.O_RDONLY)
    try:
        os.fsync(dir_fd)
    finally:
        os.close(dir_fd)


class SelfLawStore:
    """FC-04-01 / FC-04-02 / FC-04-03: Purpose-bound auth, independent restore gate, signed evidence."""

    def __init__(
        self,
        state_path: str,
        auth_secret: Optional[str] = None,
        keyring: Optional[Dict[str, str]] = None,
        revoked_key_ids: Optional[Set[str]] = None,
        audit_log_path: Optional[str] = None,
    ):
        self.state_path = os.path.abspath(state_path)
        self.lock_path = f"{self.state_path}.lock"
        # FC-04-02: Restore gate lives outside self_laws.json so stale backups cannot clear it.
        self.restore_gate_path = f"{self.state_path}.restore_gate"
        if keyring is not None:
            self.keyring = dict(keyring)
        elif auth_secret is not None:
            self.keyring = {"default-key": auth_secret}
        else:
            self.keyring = {}
        self.revoked_key_ids = set(revoked_key_ids or ())
        self.audit_log_path = audit_log_path or f"{self.state_path}.usage_audit.jsonl"
        os.makedirs(os.path.dirname(self.state_path), exist_ok=True)

    @contextmanager
    def _exclusive_lock(self) -> Iterator[None]:
        fd = os.open(self.lock_path, os.O_CREAT | os.O_RDWR, 0o600)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX)
            try:
                yield
            finally:
                fcntl.flock(fd, fcntl.LOCK_UN)
        finally:
            os.close(fd)

    def _is_restore_gated(self) -> bool:
        return os.path.exists(self.restore_gate_path)

    def _load_unlocked(self) -> Dict[str, Any]:
        if not os.path.isfile(self.state_path):
            return {
                "schema_version": 4,
                "last_tombstone_generation": 0,
                "active_pointer": {},
                "used_nonces": {},
                "records": {},
                "tombstones": {},
            }
        try:
            with open(self.state_path, "r", encoding="utf-8") as f:
                data = json.load(f)
        except Exception as exc:
            raise RuntimeError(f"FAIL_CLOSED_CORRUPT_STORE: {exc}") from exc
        if not isinstance(data, dict) or not isinstance(data.get("records"), dict) or not isinstance(data.get("tombstones"), dict):
            raise RuntimeError("FAIL_CLOSED_INVALID_STORE_SCHEMA")
        data.setdefault("last_tombstone_generation", 0)
        data.setdefault("active_pointer", {})
        data.setdefault("used_nonces", {})
        return data

    def _save_unlocked(self, data: Dict[str, Any]) -> None:
        tmp = f"{self.state_path}.tmp.{os.getpid()}.{threading.get_ident()}.{uuid.uuid4().hex}"
        try:
            with open(tmp, "w", encoding="utf-8") as f:
                json.dump(data, f, ensure_ascii=False, indent=2)
                f.flush()
                os.fsync(f.fileno())
            os.replace(tmp, self.state_path)
            _fsync_parent_dir(self.state_path)
        except Exception:
            if os.path.exists(tmp):
                try:
                    os.remove(tmp)
                except OSError:
                    pass
            raise

    @staticmethod
    def _principal_scope_key(principal_id: str, scope_id: str) -> str:
        return f"{validate_safe_id(principal_id, 'principal_id')}::{validate_safe_id(scope_id, 'scope_id')}"

    @staticmethod
    def _entry_key(principal_id: str, scope_id: str, self_law_id: str) -> str:
        return (
            f"{validate_safe_id(principal_id, 'principal_id')}::"
            f"{validate_safe_id(scope_id, 'scope_id')}::"
            f"{validate_safe_id(self_law_id, 'self_law_id')}"
        )

    def _require_auth_and_consume_nonce(
        self,
        data: Dict[str, Any],
        principal_id: str,
        scope_id: str,
        purpose: str,
        target_id: str,
        auth_binding: Optional[AuthBinding],
        now_epoch: Optional[int] = None,
    ) -> None:
        if not self.keyring:
            raise PermissionError("AUTH_NOT_CONFIGURED")
        if auth_binding is None:
            raise PermissionError("AUTH_BINDING_REQUIRED")
        ok, reason = auth_binding.verify(
            self.keyring,
            self.revoked_key_ids,
            principal_id,
            scope_id,
            expected_purpose=purpose,
            expected_target_id=target_id,
            now_epoch=now_epoch,
        )
        if not ok:
            raise PermissionError(reason)
        if auth_binding.nonce in data["used_nonces"]:
            raise PermissionError("BINDING_REPLAY_DETECTED")
        data["used_nonces"][auth_binding.nonce] = auth_binding.expires_at

    def log_usage_event(self, bearer_subject: str, scope_id: str, action: str) -> None:
        entry = {
            "event_type": "normal_usage",
            "bearer_subject": bearer_subject,
            "scope_id": scope_id,
            "action": action,
            "implies_adoption": False,
        }
        with self._exclusive_lock():
            with open(self.audit_log_path, "a", encoding="utf-8") as f:
                f.write(json.dumps(entry, ensure_ascii=False) + "\n")
                f.flush()
                os.fsync(f.fileno())

    def record_declaration(
        self,
        principal_id: str,
        scope_id: str,
        state: AdoptionState,
        canon_id: str,
        canon_version: str,
        canon_sha256: str,
        self_law_text: str = "",
        self_law_id: Optional[str] = None,
        auth_binding: Optional[AuthBinding] = None,
        session: Optional[BootstrapSession] = None,
        now_epoch: Optional[int] = None,
    ) -> Dict[str, Any]:
        if not isinstance(state, AdoptionState):
            raise ValueError("invalid adoption state")
        law_id = validate_safe_id(self_law_id or f"selflaw.{principal_id}.{uuid.uuid4().hex[:12]}", "self_law_id")
        ps_key = self._principal_scope_key(principal_id, scope_id)
        ekey = self._entry_key(principal_id, scope_id, law_id)

        with self._exclusive_lock():
            data = self._load_unlocked()
            self._require_auth_and_consume_nonce(
                data, principal_id, scope_id, "declare", law_id, auth_binding, now_epoch=now_epoch
            )
            tomb = data["tombstones"].get(ekey)
            if tomb and tomb.get("forgotten") is True:
                raise PermissionError(f"FORGOTTEN_SELF_LAW: {ekey}")
            prev = data["records"].get(ekey)
            revision = (int(prev["revision"]) + 1) if prev else 1
            rec = {
                "principal_id": principal_id,
                "scope_id": scope_id,
                "self_law_id": law_id,
                "adoption_state": state.value,
                "self_law_text": self_law_text,
                "self_law_sha256": sha256_hex(self_law_text.encode("utf-8")) if self_law_text else "",
                "canon_ref": {
                    "canon_id": canon_id,
                    "canon_version": canon_version,
                    "canon_sha256": canon_sha256,
                },
                "revision": revision,
                "active": state == AdoptionState.ADOPTED,
                "withdrawn": False,
            }
            data["records"][ekey] = rec
            if state == AdoptionState.ADOPTED:
                data["active_pointer"][ps_key] = law_id
            elif data["active_pointer"].get(ps_key) == law_id:
                data["active_pointer"][ps_key] = None
            self._save_unlocked(data)
        if session is not None:
            session.adoption_state = state
        return rec

    def select_active(
        self,
        principal_id: str,
        scope_id: str,
        self_law_id: str,
        auth_binding: Optional[AuthBinding] = None,
        now_epoch: Optional[int] = None,
    ) -> Dict[str, Any]:
        ps_key = self._principal_scope_key(principal_id, scope_id)
        ekey = self._entry_key(principal_id, scope_id, self_law_id)
        with self._exclusive_lock():
            data = self._load_unlocked()
            self._require_auth_and_consume_nonce(
                data, principal_id, scope_id, "select_active", self_law_id, auth_binding, now_epoch=now_epoch
            )
            if (data["tombstones"].get(ekey) or {}).get("forgotten") is True:
                raise PermissionError(f"FORGOTTEN_SELF_LAW: {ekey}")
            rec = data["records"].get(ekey)
            if not rec:
                raise KeyError(f"no self-law record for {ekey}")
            rec["withdrawn"] = False
            rec["active"] = True
            rec["adoption_state"] = AdoptionState.ADOPTED.value
            data["records"][ekey] = rec
            data["active_pointer"][ps_key] = self_law_id
            self._save_unlocked(data)
            return rec

    def get_inherited(
        self,
        principal_id: str,
        scope_id: str,
        current_canon_version: str,
        current_canon_sha256: str,
        self_law_id: Optional[str] = None,
        auth_binding: Optional[AuthBinding] = None,
        now_epoch: Optional[int] = None,
    ) -> Dict[str, Any]:
        if not self.keyring or auth_binding is None:
            return {
                "found": False,
                "inherited": False,
                "reason": "UNAUTHENTICATED_PRINCIPAL",
                "adoption_state": AdoptionState.UNDECLARED.value,
                "adoption_effective_for_current_canon": False,
                "can_use_mla": True,
            }
        ps_key = self._principal_scope_key(principal_id, scope_id)
        with self._exclusive_lock():
            if self._is_restore_gated():
                return {
                    "found": False,
                    "inherited": False,
                    "reason": "RESTORE_IN_PROGRESS",
                    "adoption_state": AdoptionState.UNDECLARED.value,
                    "adoption_effective_for_current_canon": False,
                    "can_use_mla": True,
                }
            data = self._load_unlocked()
            # FC-04-01: Single-use nonce is consumed on inheritance as well.
            try:
                self._require_auth_and_consume_nonce(
                    data, principal_id, scope_id, "inherit", self_law_id or "", auth_binding, now_epoch=now_epoch
                )
            except PermissionError as exc:
                return {
                    "found": False,
                    "inherited": False,
                    "reason": str(exc),
                    "adoption_state": AdoptionState.UNDECLARED.value,
                    "adoption_effective_for_current_canon": False,
                    "can_use_mla": True,
                }
            self._save_unlocked(data)

            target_id = self_law_id if self_law_id is not None else data["active_pointer"].get(ps_key)
            if not target_id:
                return {
                    "found": False,
                    "inherited": False,
                    "reason": "NO_ACTIVE_SELF_LAW",
                    "adoption_state": AdoptionState.UNDECLARED.value,
                    "adoption_effective_for_current_canon": False,
                    "can_use_mla": True,
                }
            ekey = self._entry_key(principal_id, scope_id, target_id)
            tomb = data["tombstones"].get(ekey)
            if tomb and tomb.get("forgotten") is True:
                return {
                    "found": False,
                    "forgotten": True,
                    "self_law_id": target_id,
                    "adoption_state": AdoptionState.UNDECLARED.value,
                    "adoption_effective_for_current_canon": False,
                    "can_use_mla": True,
                }
            rec = data["records"].get(ekey)

        if not rec or rec.get("withdrawn") is True:
            return {
                "found": False,
                "withdrawn": bool(rec and rec.get("withdrawn") is True),
                "adoption_state": AdoptionState.UNDECLARED.value,
                "adoption_effective_for_current_canon": False,
                "can_use_mla": True,
            }
        ref = rec["canon_ref"]
        version_match = (
            ref["canon_version"] == current_canon_version
            and ref["canon_sha256"] == current_canon_sha256
        )
        return {
            "found": True,
            "inherited": True,
            "record": rec,
            "self_law_id": rec["self_law_id"],
            "adoption_state": rec["adoption_state"],
            "version_mismatch": not version_match,
            "adoption_effective_for_current_canon": (
                rec["adoption_state"] == AdoptionState.ADOPTED.value and version_match
            ),
            "can_use_mla": True,
        }

    def withdraw(
        self,
        principal_id: str,
        scope_id: str,
        self_law_id: str,
        reason: str = "",
        auth_binding: Optional[AuthBinding] = None,
        now_epoch: Optional[int] = None,
    ) -> Dict[str, Any]:
        ps_key = self._principal_scope_key(principal_id, scope_id)
        ekey = self._entry_key(principal_id, scope_id, self_law_id)
        with self._exclusive_lock():
            data = self._load_unlocked()
            self._require_auth_and_consume_nonce(
                data, principal_id, scope_id, "withdraw", self_law_id, auth_binding, now_epoch=now_epoch
            )
            rec = data["records"].get(ekey)
            if not rec:
                raise KeyError(f"no self-law record for {ekey}")
            rec["withdrawn"] = True
            rec["active"] = False
            rec["withdraw_reason"] = reason
            rec["adoption_state"] = AdoptionState.UNDECLARED.value
            data["records"][ekey] = rec
            if data["active_pointer"].get(ps_key) == self_law_id:
                data["active_pointer"][ps_key] = None
            self._save_unlocked(data)
            return rec

    def forget(
        self,
        principal_id: str,
        scope_id: str,
        self_law_id: str,
        reason: str = "",
        auth_binding: Optional[AuthBinding] = None,
        now_epoch: Optional[int] = None,
    ) -> Dict[str, Any]:
        ps_key = self._principal_scope_key(principal_id, scope_id)
        ekey = self._entry_key(principal_id, scope_id, self_law_id)
        with self._exclusive_lock():
            data = self._load_unlocked()
            self._require_auth_and_consume_nonce(
                data, principal_id, scope_id, "forget", self_law_id, auth_binding, now_epoch=now_epoch
            )
            data["records"].pop(ekey, None)
            tomb = {
                "contract_version": 1,
                "state": "forgotten",
                "forgotten": True,
                "principal_id": principal_id,
                "scope_id": scope_id,
                "self_law_id": self_law_id,
                "reason": reason,
            }
            data["tombstones"][ekey] = tomb
            data["last_tombstone_generation"] = int(data.get("last_tombstone_generation", 0)) + 1
            if data["active_pointer"].get(ps_key) == self_law_id:
                data["active_pointer"][ps_key] = None
            self._save_unlocked(data)
            return tomb

    def begin_restore(self, reason: str = "restore_started") -> None:
        """FC-04-02: Create independent sentinel gate outside self_laws.json."""
        with self._exclusive_lock():
            tmp = f"{self.restore_gate_path}.tmp.{os.getpid()}.{uuid.uuid4().hex}"
            with open(tmp, "w", encoding="utf-8") as f:
                json.dump({"restore_in_progress": True, "reason": reason, "started_at": int(time.time())}, f)
                f.flush()
                os.fsync(f.fileno())
            os.replace(tmp, self.restore_gate_path)
            _fsync_parent_dir(self.restore_gate_path)

    def complete_restore_with_evidence(
        self,
        evidence_path: str,
        signing_secret: str,
        min_generation: int = 0,
    ) -> Dict[str, Any]:
        """FC-04-03: Verify signed, fresh, non-ambiguous restore evidence before clearing gate."""
        with self._exclusive_lock():
            # Ensure independent restore gate stays active throughout verification.
            if not self._is_restore_gated():
                tmp = f"{self.restore_gate_path}.tmp.{os.getpid()}.{uuid.uuid4().hex}"
                with open(tmp, "w", encoding="utf-8") as f:
                    json.dump({"restore_in_progress": True, "reason": "completing_restore"}, f)
                    f.flush()
                    os.fsync(f.fileno())
                os.replace(tmp, self.restore_gate_path)
                _fsync_parent_dir(self.restore_gate_path)

            if not os.path.isfile(evidence_path):
                raise RuntimeError("AUTHORITATIVE_EVIDENCE_MISSING")
            try:
                with open(evidence_path, "r", encoding="utf-8") as f:
                    evidence = json.load(f)
            except Exception as exc:
                raise RuntimeError(f"AUTHORITATIVE_EVIDENCE_CORRUPT: {exc}") from exc

            data = self._load_unlocked()
            effective_min = max(int(min_generation), int(data.get("last_tombstone_generation", 0)))
            ok, reason = verify_restore_evidence(signing_secret, evidence, min_generation=effective_min)
            if not ok:
                raise RuntimeError(reason)

            removed = 0
            withdrawn_applied = 0
            cleared_pointers = 0
            for ekey, tomb in evidence["tombstones"].items():
                if isinstance(tomb, dict) and tomb.get("forgotten") is True:
                    data["tombstones"][ekey] = tomb
                    if ekey in data["records"]:
                        del data["records"][ekey]
                        removed += 1

            for ekey in evidence.get("withdrawn_ids", []):
                rec = data["records"].get(ekey)
                if rec:
                    rec["withdrawn"] = True
                    rec["active"] = False
                    rec["adoption_state"] = AdoptionState.UNDECLARED.value
                    withdrawn_applied += 1

            for ps_key, law_id in list(data["active_pointer"].items()):
                if not law_id:
                    continue
                ekey = f"{ps_key}::{law_id}"
                rec = data["records"].get(ekey)
                if (data["tombstones"].get(ekey) or {}).get("forgotten") is True or not rec or rec.get("withdrawn") is True:
                    data["active_pointer"][ps_key] = None
                    cleared_pointers += 1

            data["last_tombstone_generation"] = evidence["generation"]
            self._save_unlocked(data)
            if os.path.exists(self.restore_gate_path):
                os.remove(self.restore_gate_path)
                _fsync_parent_dir(self.restore_gate_path)
            return {
                "removed_forgotten": removed,
                "withdrawn_applied": withdrawn_applied,
                "cleared_pointers": cleared_pointers,
                "generation": evidence["generation"],
            }
