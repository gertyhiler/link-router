# ADR 0001 · TOML and native AppKit

Use TOML for routing rules and AppKit through Rust bindings for the native app.
The routing engine is shared by the CLI and GUI, and the editor writes the same
user config consumed by the background handler. Keep profile directories
explicit so routing needs no read access to Chrome's Local State.
