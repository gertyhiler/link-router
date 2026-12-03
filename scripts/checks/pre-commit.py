#!/usr/bin/env python3
"""Format staged Rust blobs; never mix staged and unstaged versions."""

import os
from pathlib import Path
import subprocess
import sys


def git(*args, **kwargs):
    return subprocess.check_output(["git", *args], **kwargs)


def main():
    staged = git(
        "diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z",
        "--", "*.rs", ":(exclude).agents/skills/**",
    )
    updates = []
    for raw_path in staged.split(b"\0"):
        if not raw_path:
            continue
        path = os.fsdecode(raw_path)
        entry = git("ls-files", "-s", "-z", "--", path)
        mode, blob, index_stage = entry.split(b"\t", 1)[0].split()
        if index_stage != b"0" or mode not in (b"100644", b"100755"):
            continue

        contents = git("cat-file", "blob", blob.decode("ascii"))
        formatted = subprocess.check_output(
            ["rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"],
            input=contents,
        )
        if formatted != contents:
            updates.append((raw_path, mode, contents, formatted))

    index_updates = []
    for raw_path, mode, _, formatted in updates:
        blob = git("hash-object", "-w", "--stdin", input=formatted).strip()
        index_updates.append(mode + b" " + blob + b"\t" + raw_path + b"\0")
    if index_updates:
        git("update-index", "-z", "--index-info", input=b"".join(index_updates))

    result = subprocess.run(
        ["git", "diff", "--cached", "--check", "--", ".", ":(exclude).agents/skills/**"],
        check=False,
    )
    if result.returncode:
        return result.returncode

    for raw_path, _, contents, formatted in updates:
        file = Path(os.fsdecode(raw_path))
        if file.is_file() and not file.is_symlink() and file.read_bytes() == contents:
            file.write_bytes(formatted)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except FileNotFoundError as error:
        sys.exit(f"{error}. Run make setup.")
    except (OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
