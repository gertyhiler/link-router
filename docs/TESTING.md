# Testing

Run `make verify` from the repository root. `make check` runs Rustfmt, Clippy
with warnings as errors, shell syntax checks, and agreement of the app and Cargo
versions. `make test` runs the Rust tests and disposable Git-hook fixtures.

Rust tests live next to their implementation. The shared routing tests exercise
domain boundaries, precedence and validation. The macOS editor tests cover
failed edits, externally changed files and symlinked config. The Rust gate
checks that these required tests are discovered before running the full crate.
For this small single crate, source or config changes run the full related suite.

`make package package-check` builds and verifies a ZIP. Verification unpacks the
actual artifact and checks the architecture, signature, plist, neutral TOML,
and a CLI route. The CI runner for each architecture executes that same binary.
`make audit` covers RustSec, yanked crates, licenses and package sources.

Manual macOS acceptance covers the menu bar, URL delivery while idle and active,
settings keyboard interaction, assignment of both schemes and Chrome profile
selection. Use a disposable config and avoid changing the usual system browser
while testing unless explicitly authorized.
