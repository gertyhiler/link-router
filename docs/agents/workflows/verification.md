# Verification

<a id="checks"></a>
## Checks

From the repository root run `make verify`. Use `make package package-check`
on each native macOS target affected by a release or packaging change, and
`make audit workflow-lint skills-verify` for affected dependencies, workflows or
managed skills. [Testing](../../TESTING.md) defines the test and manual coverage.

For pre-push scope use the actual outgoing Git input. In manual investigations
replay with `git diff --name-only --no-renames -z BASE HEAD | scripts/checks/check-outgoing HEAD`.
Rust causes full single-crate format, Clippy and related tests. Tooling causes
hook fixtures. Managed skills are verified by SkillsX. Docs-only changes receive
a whitespace check and skip Rust. Missing prepared dependencies block the push.

Report the checked SHA or diff and the command, result, and observed limitation.
Reuse evidence only when the relevant sources, config, toolchain and environment
match. Compare a failure with the base where feasible. GitHub CI, local tests,
package verification and actual macOS behavior are separate observations.
