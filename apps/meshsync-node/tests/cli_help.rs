use std::process::Command;

#[test]
fn cli_help_lists_discovery_daemon_and_sync_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_meshsync-node"))
        .arg("--help")
        .output()
        .expect("node CLI should start");
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("discover"));
    assert!(help.contains("daemon"));
    assert!(help.contains("sync"));
}
