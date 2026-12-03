#!/usr/bin/env python3
"""Validate Link Router’s Conventional Commit and issue footer."""

import re
import subprocess
import sys
from pathlib import Path


SUBJECT = re.compile(r"[a-z][a-z0-9-]*(?:\([\w./-]+\))?!?: \S.*")
ISSUE_FOOTER = re.compile(r"refs: (?:local|#[1-9][0-9]*(?:, #[1-9][0-9]*)*)")


def has_issue_footer(lines):
    return (
        len(lines) >= 3
        and not lines[-2]
        and ISSUE_FOOTER.fullmatch(lines[-1]) is not None
    )


def main():
    if len(sys.argv) != 2:
        print("Usage: commit-message.py MESSAGE_FILE", file=sys.stderr)
        return 2

    try:
        source = Path(sys.argv[1]).read_bytes()
        cleaned = subprocess.check_output(["git", "stripspace", "--strip-comments"], input=source)
        lines = cleaned.decode("utf-8").strip().splitlines()
    except (OSError, UnicodeError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        return 1

    if not lines or not SUBJECT.fullmatch(lines[0]):
        print("Expected a Conventional Commit subject.", file=sys.stderr)
        return 1
    if not has_issue_footer(lines):
        print("Add an issue footer as the last paragraph: refs: #123 or refs: local.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
