# Worktrees

Create a worktree with Git from the authorized base. In the new checkout run
`make worktree-setup` and `make doctor`. Setup fetches Cargo dependencies for
that checkout's lockfile, verifies installed skills, and enables the repository
hooks. Cargo’s download cache is shared. Build outputs and Cargo compilation
targets stay in each worktree. The application’s user TOML remains outside Git.

Use explicit test configs or `make dev` in parallel checkouts. Release preparation
uses an exact tag, independently of any running local installation.
