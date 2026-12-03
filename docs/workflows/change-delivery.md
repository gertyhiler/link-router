# Change delivery

1. Implement the agreed scope and verify the exact candidate with `make verify`.
2. Prepare a draft PR when a repository exists. Review code and record the
   candidate SHA, checks, package evidence, and any outstanding manual acceptance.
3. After explicit owner approval, merge through the repository review path.
4. For a release, align Cargo and plist versions and create a matching SemVer tag
   from the approved commit. Dispatch **Draft release** on that existing tag.
   The workflow runs CI again on the tag and attaches Apple Silicon and Intel ZIPs
   plus SHA-256 checksums to an unpublished release.
5. Inspect the draft and test the install/update path. The current automation
   builds ad hoc–signed candidates. Decide and verify Developer ID signing,
   notarization, and binary dependency notices before a distribution release.
   Publish through GitHub only after explicit owner approval.

Local CI-equivalent commands, GitHub Actions results and macOS acceptance are
separate evidence. Follow the [agent delivery workflow](../agents/workflows/delivery.md).
