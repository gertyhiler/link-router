# Issue tracker

Use local Markdown under `.scratch/<feature>/` before publication. Keep one
file per issue and use the [canonical triage labels](triage-labels.md) in its
metadata. A draft PR is not an issue request surface by default. Hosted issues
can be used after an explicit owner decision and verification of the GitHub remote.

Use `.scratch/<feature>/spec.md` for the spec and one
`.scratch/<feature>/issues/<NN>-<slug>.md` per ticket. Record triage state
on a `Status:` line and append discussion under `## Comments`.
When a skill publishes a ticket, create its local Markdown file.
For wayfinding use `.scratch/<effort>/map.md`, `Type:`, `Status:` and
`Blocked by:` on child tickets. Claim by editing status, resolve with
`## Answer` and a pointer from the map.
