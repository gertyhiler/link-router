# Link Router

**Open work links in your work Chrome profile automatically.** Link Router is a small macOS menu bar app that routes links from Mail, Slack, and other apps to the right Google Chrome profile. Edit rules in Settings or in a TOML file.

[![CI](https://github.com/gertyhiler/link-router/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gertyhiler/link-router/actions/workflows/ci.yml)
[![macOS: Apple Silicon and Intel](https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-262626)](#install)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

[Русский](README.ru.md) · [Install](#install) · [Configure](#configure) · [Contribute](CONTRIBUTING.md)

## See it in action

Follow a work link into Chrome’s `Profile 2`. See which rule matches, which profile opens unmatched links, and where to preview a URL.

![Link Router demo showing a work link, the matched Chrome profile, and the routing settings](docs/media/demo.gif)

[Watch or download the MP4](docs/media/demo.mp4)

## Install

Link Router requires macOS and Google Chrome.

1. Get the ZIP for your Mac from [GitHub Releases](https://github.com/gertyhiler/link-router/releases). Before the first release, use the build steps below or download an artifact from a successful [CI run](https://github.com/gertyhiler/link-router/actions/workflows/ci.yml) while signed in to GitHub.
2. Unzip the archive, move **Link Router.app** to **Applications**, and open it.
3. Click **Make Default Browser** in Link Router Settings and confirm the change in macOS. You can change the default again in System Settings.

The app lives in the menu bar. Click the chain-link icon and choose **Settings…** to reopen the window.

## Configure

1. Open `chrome://version` in the Chrome profile you want to use. The last component of **Profile Path** is the directory to enter in Link Router, for example `Default` or `Profile 2`.
2. In Link Router Settings, choose a default profile and add domain or host rules for other profiles.
3. Paste a URL into **Check URL** to preview the current draft. Click **Save Rules** to apply it.

Link Router stores rules in `~/Library/Application Support/Link Router/config.toml`. Click **Reload** after editing the file by hand to refresh the Settings window. Until a user config exists, the bundled config routes all links to Chrome’s `Default` profile.

Here is a rule that routes `work.example` and its subdomains to `Profile 2`:

```toml
[browser]
bundle_id = "com.google.Chrome"
default_profile_directory = "Default"

[[rules]]
profile_directory = "Profile 2"
domains = ["work.example"]
```

Link Router uses the first matching rule and falls back to the default profile. See [the example config](config.example.toml) for a full example.

| Match field | What it matches |
| --- | --- |
| `domains` | A domain and all of its subdomains |
| `exact_hosts` | A complete hostname |
| `host_patterns` | `*` matches one or more characters inside a segment. A leading `**.` matches zero or more subdomain segments. |

Hosts are compared case-insensitively and without a trailing dot. Use Punycode for internationalized domains.

## Build and test

On macOS, with [Rustup](https://rustup.rs/) installed:

```sh
make setup
make verify
make package package-check
```

The ZIP is written to `output/`. Build for a different architecture with `TARGET=aarch64-apple-darwin` or `TARGET=x86_64-apple-darwin` after adding the target to Rust. Packages use ad hoc signing.

Preview a routing decision without opening Chrome:

```sh
cargo run --locked -- --config config.example.toml check 'https://ca.test-work.example.net/'
```

See [Contributing](CONTRIBUTING.md), [Testing](docs/TESTING.md), and [Release workflow](docs/workflows/change-delivery.md).

## License

[MIT](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.md) for bundled agent skills.
