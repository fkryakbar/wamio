//! Wamio must not accept ZapFast's update handoff or change user data when
//! reporting its own version.

use std::path::Path;
use std::process::{Command, Output};

fn wamio(home: &Path, arguments: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_wamio"));
    command.args(arguments).env_remove("RUST_LOG");
    for variable in [
        "HOME",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_STATE_HOME",
        "XDG_CACHE_HOME",
        "XDG_RUNTIME_DIR",
    ] {
        command.env(variable, home);
    }
    command.output().expect("the Wamio executable runs")
}

#[test]
fn upstream_update_helper_flags_are_rejected_without_writing_data() {
    let home = tempfile::tempdir().unwrap();
    for flag in ["--apply-update", "--update-receipt", "--update-error"] {
        let output = wamio(home.path(), &[flag, "unused"]);
        assert_eq!(output.status.code(), Some(2), "{flag}: {output:?}");
    }
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
}

#[test]
fn version_names_wamio_without_writing_data() {
    let home = tempfile::tempdir().unwrap();
    let output = wamio(home.path(), &["--version"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("wamio {}", env!("CARGO_PKG_VERSION")),
    );
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
}
