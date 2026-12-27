# Release checklist

Pushing a branch runs [CI](.github/workflows/ci.yml). Pushing a tag matching
`v*` starts [publication to crates.io](.github/workflows/publish.yml) using the
repository secret `CRATES_IO_TOKEN`.

## Prepare the branch

1. Set the version in `Cargo.toml` and refresh `Cargo.lock`. Check the
   [migration notes](README.md#upgrade-from-01) and [examples](examples/README.md).
2. Run the checks below, commit the intended changes, and push the branch.

```bash
cargo fmt --check
cargo test --locked --all-targets
cargo test --locked --doc
```

## Publish an approved release

1. Confirm CI passed on the intended commit. From a clean checkout run
   `cargo package --locked` and `cargo publish --locked --dry-run`.
2. Create a tag named `v` followed by the exact package version. Push only
   that tag to `origin`.
3. Check the Publish workflow, the [crate](https://crates.io/crates/edidkit)
   and its [API reference](https://docs.rs/edidkit).
