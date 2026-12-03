# Architecture for agents

Read [architecture](../ARCHITECTURE.md) before changing module boundaries.
Routing and validation are pure Rust. Keep OS integration in the macOS modules
and user config persistence in the config editor. Verify both CLI and AppKit
consumers when changing routing.
