use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("mesh-checkout-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn cli(command: &str, paths: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
        .args(["checkout", command])
        .args(paths)
        .output()
        .unwrap()
}

fn success(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn snapshots_detect_changes_and_reject_invalid_input() {
    let fixture = Fixture::new();
    let root = fixture.0.join("checkout");
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join(".git").join("index"), b"metadata").unwrap();
    fs::write(root.join("Cargo.lock"), b"old").unwrap();
    fs::write(root.join("removed"), b"old").unwrap();
    fs::write(root.join("unchanged with spaces"), b"same").unwrap();
    let before = fixture.0.join("before.json");
    let after = fixture.0.join("after.json");
    fs::write(&before, cli("snapshot", &[&root]).stdout).unwrap();
    fs::write(root.join(".git").join("index"), b"updated").unwrap();
    fs::write(root.join("Cargo.lock"), b"new").unwrap();
    fs::remove_file(root.join("removed")).unwrap();
    fs::write(root.join("added"), b"new").unwrap();
    let snapshot = cli("snapshot", &[&root]);
    assert!(snapshot.status.success());
    fs::write(&after, snapshot.stdout).unwrap();
    let diff = success(cli("diff", &[&before, &after]));
    assert_eq!(
        diff["changes"],
        json!([
            {"path": "Cargo.lock", "status": "modified"},
            {"path": "added", "status": "added"},
            {"path": "removed", "status": "deleted"}
        ])
    );
    assert_eq!(
        success(cli("diff", &[&after, &after]))["changes"],
        json!([])
    );
    let mut invalid: Value = serde_json::from_slice(&fs::read(&after).unwrap()).unwrap();
    invalid["files"][0]["path"] = json!("../escape");
    fs::write(&after, serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert_eq!(cli("diff", &[&before, &after]).status.code(), Some(1));
    fs::write(root.join("new name"), b"unsupported by P463").unwrap();
    let snapshot = cli("snapshot", &[&root]);
    assert!(snapshot.status.success());
    fs::write(&after, snapshot.stdout).unwrap();
    assert_eq!(cli("diff", &[&before, &after]).status.code(), Some(1));
}

#[cfg(unix)]
#[test]
fn refuses_symlinks_and_detects_permission_changes() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let fixture = Fixture::new();
    let root = fixture.0.join("checkout");
    fs::create_dir(&root).unwrap();
    let file = root.join("script");
    fs::write(&file, b"content").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    let before = fixture.0.join("before.json");
    let after = fixture.0.join("after.json");
    fs::write(&before, cli("snapshot", &[&root]).stdout).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(&after, cli("snapshot", &[&root]).stdout).unwrap();
    assert_eq!(
        success(cli("diff", &[&before, &after]))["changes"],
        json!([{"path": "script", "status": "modified"}])
    );
    symlink(&file, root.join("link")).unwrap();
    assert_eq!(cli("snapshot", &[&root]).status.code(), Some(1));
}
