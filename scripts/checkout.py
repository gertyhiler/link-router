#!/usr/bin/env python3
"""Prepare or diagnose the Rust checkout without touching user routing rules."""

import os
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parent.parent
TOOLCHAIN = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]
CARGO = os.environ.get("CARGO", "cargo")


def run(*args, **kwargs):
    return subprocess.run(args, cwd=ROOT, check=True, **kwargs)


def hooks_path():
    result = subprocess.run(
        ["git", "config", "--get", "core.hooksPath"], cwd=ROOT, text=True, capture_output=True,
    )
    if result.returncode == 1:
        return ""
    result.check_returncode()
    return result.stdout.strip()


def prepare():
    channel = TOOLCHAIN["channel"]
    run("rustup", "toolchain", "install", channel, "--no-self-update", "--profile", TOOLCHAIN["profile"],
        "--component", ",".join(TOOLCHAIN["components"]))
    run(CARGO, "fetch", "--locked")
    run(str(ROOT / ".agents/scripts/skillsx"), "verify")
    if hooks := hooks_path():
        if hooks != ".githooks":
            sys.exit("Another core.hooksPath is configured. Connect .githooks to your existing hook chain.")
    else:
        run("git", "config", "--local", "core.hooksPath", ".githooks")
    print("Checkout ready. Routing rules live in the user's Application Support directory.")


def doctor():
    healthy = True
    for name in ("git", "make", "python3", "rustup", CARGO, "node", "npm"):
        found = shutil.which(name) is not None
        print(f"{name}: {'available' if found else 'missing'}")
        healthy &= found
    if shutil.which("rustup"):
        result = run("rustup", "toolchain", "list", capture_output=True, text=True)
        channel = TOOLCHAIN["channel"]
        complete = any(line.startswith(channel + "-") for line in result.stdout.splitlines())
        if complete:
            installed = run("rustup", "component", "list", "--installed", "--toolchain", channel,
                            capture_output=True, text=True).stdout.splitlines()
            complete = all(any(line.startswith(component + "-") for line in installed)
                           for component in TOOLCHAIN["components"])
        print(f"Rust {channel} with rustfmt and Clippy: {'ready' if complete else 'run make setup'}")
        healthy &= complete
    hooks_ready = shutil.which("git") is not None and hooks_path() == ".githooks"
    print(f"Git hooks: {'.githooks' if hooks_ready else 'run make setup'}")
    healthy &= hooks_ready
    macos = platform.system() == "Darwin"
    print(f"AppKit builds: {'available on macOS' if macos else 'require macOS'}")
    return 0 if healthy else 1


def clean():
    output = ROOT / "output"
    if output.is_symlink():
        sys.exit("Cannot clean a symlinked output directory.")
    for arch in ("arm64", "x86_64"):
        folder = output / arch
        app = folder / "Link Router.app"
        if folder.is_symlink() or app.is_symlink():
            sys.exit("Cannot clean a symlinked app directory.")
        if app.exists():
            info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
            if info.get("CFBundleIdentifier") != "local.link-router.app":
                sys.exit(f"Cannot clean an unrelated app bundle: {app}")
            shutil.rmtree(app)
        archive = output / f"Link-Router-macos-{arch}.zip"
        if archive.is_file() and not archive.is_symlink():
            archive.unlink()
    target = ROOT / "target"
    if target.is_symlink():
        sys.exit("Cannot clean a symlinked Cargo target directory.")
    if target.exists():
        shutil.rmtree(target)


if __name__ == "__main__":
    commands = {"setup": prepare, "worktree-setup": prepare, "doctor": doctor, "clean": clean}
    if len(sys.argv) != 2 or sys.argv[1] not in commands:
        sys.exit("Usage: checkout.py {setup|worktree-setup|doctor|clean}")
    try:
        sys.exit(commands[sys.argv[1]]())
    except (OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
