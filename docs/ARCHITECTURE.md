# Architecture

Link Router is a single Rust binary packaged as a macOS app. The same binary
supports a read-only `check <URL>` CLI.

- [`src/config.rs`](../src/config.rs) owns TOML validation, hostname matching,
  precedence, and the routing result.
- [`src/config_editor.rs`](../src/config_editor.rs) owns the settings draft and
  atomic user-config writes.
- [`src/macos.rs`](../src/macos.rs) handles AppKit URL events and opens the
  chosen Chrome profile. The [settings window](../src/macos/settings.rs) uses the
  same validation and routing code as the CLI.
- [`src/main.rs`](../src/main.rs) resolves the active TOML and selects the CLI or app.

```mermaid
flowchart LR
  A["macOS HTTP(S) event"] --> B["Router"]
  C["CLI or settings preview"] --> B
  D["User or bundled TOML"] --> B
  B --> E["Chrome profile"]
```

See [routing semantics](domain/routing.md) and the [AppKit boundary](modules/appkit.md).
