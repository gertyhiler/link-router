#!/usr/bin/env python3
"""Treat missing documentation contracts as failed checks."""

import json
import subprocess
import sys

audit = ".agents/skills/external/setup-workflows/scripts/audit.py"
raw = subprocess.check_output([sys.executable, audit, "--root", "."], text=True)
result = json.loads(raw)
if result.get("status") != "ready" or result.get("findings"):
    print(raw, file=sys.stderr)
    sys.exit(1)
print(f"Skills documentation: {len(result['documents'])} contracts verified.")
