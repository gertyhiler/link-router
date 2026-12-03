# Git conventions

Use a Conventional Commit title in the contributor's working language. The last
paragraph is `refs: #123` or `refs: #123, #456` for tracked work. Use `refs: local`
for work that has no hosted issue, including repository bootstrap.

`make setup` activates `.githooks/`. Pre-commit formats staged Rust blobs
without staging other edits. Commit-msg checks the title and footer. Pre-push
verifies outgoing paths on a snapshot of the exact commit. Push or release only
within the owner's authorization. See [delivery](../workflows/change-delivery.md).
