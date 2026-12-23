# MeshSync Release Checklist

## Source and documentation

- [x] Root README describes the project and its current scope.
- [x] Workspace package READMEs are refreshed.
- [x] Node usage guide is available.
- [x] Architecture and release scope are documented.
- [ ] Verify all generated API docs after publishing crate versions.

## Engineering validation

- [x] Windows 7 compatibility check completed.
- [x] Windows 11 compatibility check completed.
- [x] Physical-device QUIC validation completed.
- [x] SQLite operation transfer checked.
- [x] Repeat synchronization and duplicate handling checked.
- [x] Security review completed.
- [x] GitHub Actions workflow added and previously confirmed green.

## Before publishing

- [ ] Confirm crate versions and dependency requirements.
- [ ] Run cargo package checks for every publishable crate.
- [ ] Review crates.io package contents.
- [ ] Publish crates in dependency order, only after explicit release approval.
- [ ] Confirm docs.rs successfully builds each newly published version.
- [ ] Create release notes and attach the appropriate binaries/checksums if releasing a binary version.

## Final repository checks

- [ ] Formatting check.
- [ ] Workspace tests.
- [ ] Clippy.
- [ ] Rustdoc build.
- [ ] Security audit.
- [ ] GitHub Actions green after push.
