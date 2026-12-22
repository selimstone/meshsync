# MeshSync v0.1.0 Release Checklist

- [ ] Review all source changes and backups.
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo check --workspace`
- [ ] `cargo test --workspace`
- [ ] Inspect CLI behavior and help output.
- [ ] Run `cargo package --workspace --list` and resolve packaging errors.
- [ ] Review each crate README, license inclusion, metadata, and package contents.
- [ ] Confirm repository URL, authors, description, keywords, and categories in manifests.
- [ ] Review public API and known limitations.
- [ ] Verify no secrets, tokens, local paths, or `.env` files are committed.
- [ ] Commit the release candidate.
- [ ] Push to GitHub and create tag `v0.1.0`.
- [ ] Publish only crates that are genuinely useful, compile, and have valid metadata.
- [ ] Verify docs.rs build after crates.io publication.
- [ ] Update portfolio only after the release is publicly accessible.
- [ ] Product Hunt launch is a separate marketing step, not part of the code release.
