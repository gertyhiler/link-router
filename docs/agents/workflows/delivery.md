# Delivery

<a id="production"></a>
## Production

The release candidate is an owner-approved commit on `main` with a matching tag.
Follow [the release runbook](../../workflows/change-delivery.md) and verify
[the checks](verification.md#checks). Creating a draft only stages packages.
Publishing and any repository settings change need explicit owner approval.

<a id="non-production"></a>
## Non-production

Use CI artifacts from the exact checkout or a local package for testing. The
project has no shared staging environment. Keep test config isolated and agree
on any change to a machine's system handler before running acceptance.

<a id="compatibility"></a>
## Compatibility

Review HTTP/HTTPS registration, Chrome profile arguments, configuration parsing,
the persisted user TOML and both artifact architectures. Test existing inputs
against the candidate. For updates, preserve the external user TOML and confirm
the intended handler path before evaluating profile selection.

<a id="evidence"></a>
## Evidence

Record the SHA, architecture, suite, exact package name or checksum, and each
observed result in the PR or local task. State which manual acceptance or
signing checks remain. For releases cite the tagged CI run and draft assets.
