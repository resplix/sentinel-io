# Release validation

Build and test the candidate on Linux, macOS, and Windows. The CI matrix
uses the standard `macos-15` Apple Silicon image alongside Linux and Windows.
It runs actual socket and filesystem probes on each OS, and runs Unix
signal delivery in child processes. The Windows unit test checks the
console handler mapping. A Windows console smoke test should confirm
Ctrl+C and Ctrl+Break delivery on the release candidate.

The package job runs after the platform matrix and checks the generated
crate. For a local preflight without uploading anything, run these from the
candidate checkout.

```sh
cargo fmt --all -- --check
cargo test --all-targets
cargo test --doc
cargo clippy --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo publish --dry-run
```

Once the candidate passes native validation, set the stable version in
`Cargo.toml`, check the package again, and publish from a clean checkout.
Publish the `resplix-sentinel-io` package. Its Rust library target is
`sentinel_io`. Use a crates.io account authorized to create or publish the package. For a
first release, authenticate through Cargo and publish the crate manually.
Create the matching Git tag for the published commit. Configure crates.io
Trusted Publishing for subsequent releases after the crate exists.

- [Cargo publishing guide](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [Trusted Publishing](https://forge.rust-lang.org/infra/docs/trusted-publishing.html)
