# Coding standards

Keep the routing decision in `src/config.rs`. UI and CLI should call it
without reimplementing hostname precedence. Treat TOML changes as a user-facing
contract and keep existing valid configurations readable.

Use the pinned toolchain, Rustfmt and Clippy. Keep unsafe code around AppKit FFI
calls, document the required thread, lifetime or Objective-C selector, and use
the typed bindings where they provide an equivalent operation. Runtime errors
need an actionable message and must preserve the last saved TOML.

Keep personal URLs and profiles out of logs, fixtures and release assets.
Ship changes to config semantics with a test or a specific manual acceptance
scenario. See [testing](TESTING.md).
