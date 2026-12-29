# MeshSync Release Checklist

## Source and documentation

- [x] Root README describes the project and its current scope.
- [x] Workspace package READMEs are refreshed.
- [x] Node usage guide is available and its referenced path exists.
- [x] Architecture and release scope are documented.
- [ ] Verify all generated API docs after publishing crate versions.

## Engineering validation

- [x] GitHub Actions run 8 passed formatting, workspace check/tests, package checks, Clippy and dependency audit.
- [x] Run 8 passed Rust 1.89 MSRV check/tests and Windows x64 workspace check/tests plus node release build.
- [x] Run 8 compiled the Windows 7 target; this is not Windows 7 runtime validation.
- [x] Loopback QUIC, TLS identity, SQLite transfer and duplicate handling tests passed in run 8.
- [x] Physical-device QUIC transfer reported successful by the project owner; document test setup and results for reproducibility.
- [x] CI workflow includes workspace check/tests, Rust 1.89 MSRV checks, package checks for publishable crates, and explicit MSVC environment setup.
- [x] Local `cargo check`/`cargo test` are blocked by missing MSVC `link.exe`; equivalent Windows CI checks passed.
- [ ] Run and record the executable on Windows 7; target compilation alone is not runtime compatibility validation.
- [ ] Perform an independent security review if required by the release policy; automated dependency audit is not one.

## Before publishing

- [ ] Confirm crate versions and dependency requirements.
- [x] `cargo package --locked` checks passed for all three publishable crates in run 8.
- [ ] Review crates.io package contents.
- [ ] Publish crates in dependency order, only after explicit release approval.
- [ ] Confirm docs.rs successfully builds each newly published version.
- [ ] Create release notes and attach the appropriate binaries/checksums if releasing a binary version.

## Final repository checks

- [x] `cargo fmt --all -- --check` passed locally.
- [x] Workspace tests passed in run 8 on stable Linux, Rust 1.89, and Windows.
- [x] Clippy passed in run 8.
- [ ] Rustdoc build.
- [x] Security audit passed in run 8.
- [x] GitHub Actions run 8 green after push.
