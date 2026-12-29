# MeshSync Release Checklist

## Source and documentation

- [x] Root README describes the project and its current scope.
- [x] Workspace package READMEs are refreshed.
- [x] Node usage guide is available and its referenced path exists.
- [x] Architecture and release scope are documented.
- [ ] Verify all generated API docs after publishing crate versions.

## Engineering validation

- [x] Last recorded CI run passed workspace formatting, tests, Clippy and dependency audit.
- [x] Last recorded CI run compiled the Windows x64 node and Windows 7 target.
- [x] Loopback QUIC, TLS identity, SQLite transfer and duplicate handling tests are present and passed in the last recorded CI run.
- [x] Physical-device QUIC transfer reported successful by the project owner; document test setup and results for reproducibility.
- [x] CI workflow includes workspace check/tests, Rust 1.89 MSRV checks, package checks for publishable crates, and explicit MSVC environment setup.
- [ ] Current local `cargo check` and `cargo test` blocked by missing MSVC `link.exe`; install Build Tools and rerun.
- [ ] Run and record the executable on Windows 7; target compilation alone is not runtime compatibility validation.
- [ ] Run updated CI against the release candidate commit; the latest green run predates current uncommitted changes.
- [ ] Perform an independent security review if required by the release policy; automated dependency audit is not one.

## Before publishing

- [ ] Confirm crate versions and dependency requirements.
- [ ] Run cargo package checks for every publishable crate.
- [ ] Review crates.io package contents.
- [ ] Publish crates in dependency order, only after explicit release approval.
- [ ] Confirm docs.rs successfully builds each newly published version.
- [ ] Create release notes and attach the appropriate binaries/checksums if releasing a binary version.

## Final repository checks

- [x] `cargo fmt --all -- --check` passed locally.
- [ ] Workspace tests.
- [ ] Clippy.
- [ ] Rustdoc build.
- [ ] Security audit.
- [ ] GitHub Actions green after push.
