#!/usr/bin/env python3
"""Fail if a required Rust test is absent before running the suite."""

import os
import platform
import subprocess
import sys

cargo = os.environ.get("CARGO", "cargo")
required = {
    "config::tests::routes_hostname_boundaries",
    "config::tests::checks_rule_order_and_single_label_wildcards",
    "config::tests::rejects_invalid_configuration",
}
if platform.system() == "Darwin":
    required.update({
        "config_editor::tests::saves_only_valid_edits_and_protects_external_updates",
        "config_editor::tests::saves_a_symlinked_config_at_its_target",
    })
command = [cargo, "test", "--locked"]
result = subprocess.check_output([*command, "--", "--list"], text=True)
discovered = {name for line in result.splitlines() if (name := line.removesuffix(": test")) != line}
if missing := sorted(required - discovered):
    sys.exit("Required tests not discovered:\n" + "\n".join(missing))
sys.exit(subprocess.call(command))
