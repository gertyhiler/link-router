#!/usr/bin/env python3
"""Verify a release ZIP with its actual executable, configuration, and signature."""

from pathlib import Path
import plistlib
import subprocess
import sys
import tempfile
import tomllib
import zipfile


def run(*args):
    return subprocess.check_output(args, text=True).strip()


def main():
    if len(sys.argv) != 3 or sys.argv[2] not in {"arm64", "x86_64"}:
        sys.exit("Usage: package.py ARCHIVE {arm64|x86_64}")
    archive = Path(sys.argv[1]).resolve()
    architecture = sys.argv[2]
    with zipfile.ZipFile(archive) as file:
        assert file.testzip() is None, "ZIP CRC verification failed"

    with tempfile.TemporaryDirectory(prefix="link-router-package-") as directory:
        run("/usr/bin/ditto", "--noextattr", "--norsrc", "-x", "-k", str(archive), directory)
        app = Path(directory) / "Link Router.app"
        binary = app / "Contents/MacOS/link-router"
        info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
        manifest = tomllib.loads(Path("Cargo.toml").read_text())
        assert info["CFBundleShortVersionString"] == manifest["package"]["version"], "version mismatch"
        assert info["LSUIElement"], "menu-bar app requires LSUIElement"
        assert {scheme for entry in info["CFBundleURLTypes"] for scheme in entry["CFBundleURLSchemes"]} == {"http", "https"}
        assert run("/usr/bin/lipo", "-archs", str(binary)) == architecture, "unexpected architecture"
        run("/usr/bin/codesign", "--verify", "--strict", str(app))

        # Explicit path isolates verification from the developer's personal routing file.
        config = app / "Contents/Resources/config.toml"
        assert tomllib.loads(config.read_text()) == {
            "browser": {"bundle_id": "com.google.Chrome", "default_profile_directory": "Default"},
        }, "the distributed configuration should have neutral defaults"
        assert (app / "Contents/Resources/LICENSE").read_bytes() == Path("LICENSE").read_bytes()
        notices = app / "Contents/Resources/BINARY_NOTICES.txt"
        assert notices.read_bytes() == Path("BINARY_NOTICES.txt").read_bytes()
        route = run(str(binary), "--config", str(config), "check", "https://example.org/")
        assert "Profile directory: Default" in route
    print(f"Verified {archive.name} ({architecture}).")


if __name__ == "__main__":
    main()
