# Worktrees for agents

Use a worktree rooted in an explicitly selected branch or commit when isolation
is needed. Follow the [setup runbook](../../runbooks/worktree.md). Keep local
config and artifacts outside tracked files, and preserve active or unpublished
changes before cleanup. Confirm the exact target and ownership of any worktree
before removing it. The installed macOS app is outside these checkouts.
