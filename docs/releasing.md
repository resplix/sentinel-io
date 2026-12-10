# Release validation

The [release workflow](../.github/workflows/release.yml) verifies the crate
on Ubuntu. The regular test workflow also covers Linux, macOS, and Windows.
It runs independently of registry publication, so a queued macOS runner
does not delay a release.

Release verification runs the tests and doctests, builds the API docs with
warnings treated as errors, and verifies the package with a Cargo publish
dry run. The tracked `Cargo.lock` keeps verification and publishing on the
same dependency versions.

To publish `resplix-sentinel-io`, push a `vX.Y.Z` tag that matches the
version in `Cargo.toml`. GitHub Actions uses the
`CARGO_REGISTRY_TOKEN` Actions secret in the publish job. If the secret is
set at the organization level, grant this repository access to it.
After crates.io accepts the package, the workflow creates the matching
GitHub Release.

Use the manual workflow with `dry_run` enabled for verification only. To
retry publication for an existing tag, select that tag and turn off
`dry_run`.

- [Cargo publishing guide](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [GitHub Actions secrets](https://docs.github.com/en/actions/security-for-github-actions/security-guides/using-secrets-in-github-actions)
