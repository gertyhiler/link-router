# Contributing

Use macOS, Rustup, GNU Make, Git, Python 3.11+ and Node.js 22+ for the agent
tooling. From a checkout run `make doctor`, then `make setup` and
`make verify`. `make help` lists the read and write effects of each command.

Use the neutral [example TOML](config.example.toml) for reproductions. Keep
personal hosts and profile data in your OS user configuration. Discuss product
changes in the [issue tracker](docs/agents/issue-tracker.md), keep contributions
focused, and include commands and outcomes for the checked revision.

Read the [architecture](docs/ARCHITECTURE.md), [coding standards](docs/CODING_STANDARDS.md),
[testing policy](docs/TESTING.md), [commit conventions](docs/agents/git.md), and
[delivery workflow](docs/workflows/change-delivery.md).
