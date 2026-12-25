#!/usr/bin/env bash
# Deterministic pre-stop / pre-deploy check for mla-mcp.service.
# Run BEFORE stopping production. Fails closed on any check.
set -eu
FAIL=0
check() { if ! "$@"; then echo "FAIL: $*"; FAIL=1; fi; }
# 1. Unit exists and is enabled (user scope)
systemctl --user is-enabled mla-mcp.service >/dev/null 2>&1 || { echo "FAIL: unit not enabled"; FAIL=1; }
# 2. EnvironmentFile exists and contains MLA_HTTP_TOKEN (value not printed)
[ -s "$HOME/.config/mla/mla-mcp.env" ] || { echo "FAIL: env file missing"; FAIL=1; }
grep -q '^MLA_HTTP_TOKEN=.\+' "$HOME/.config/mla/mla-mcp.env" || { echo "FAIL: token empty"; FAIL=1; }
# 3. Config exists and parses
python3 -c "import json; json.load(open('/mnt/thpdoc/Develop/SUPPORT/LOCAL-LLM/mla-config.json'))" || { echo "FAIL: config invalid"; FAIL=1; }
# 4. Binary exists and is executable
[ -x /mnt/thpdoc/Develop/COSM-BRG-ECO/MemLib2AI/target/release/mla ] || { echo "FAIL: binary missing"; FAIL=1; }
# 5. Health endpoint responds (if running)
curl -s -m 5 http://127.0.0.1:18130/health >/dev/null 2>&1 || echo "NOTE: 18130 not yet responding (expected before start)"
exit $FAIL
