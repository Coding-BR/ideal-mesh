use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn native_atlas_views_history_and_exports_without_overwriting() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("mesh-native-atlas-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let svg = dir.join("map.svg");
    let binary = env!("CARGO_BIN_EXE_mesh-architecture");
    let mut viewer = Command::new(binary)
        .args(["atlas", "view", "0.9", "0.8"])
        .env("COLUMNS", "64")
        .env("LINES", "20")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let commands = format!(
        "+\nright\nnodes\nselect audit\nhistory\ncompare none\ncompare 0.8\nexport {}\nversion 9.9\nfit\nquit\n",
        svg.display()
    );
    viewer
        .stdin
        .take()
        .unwrap()
        .write_all(commands.as_bytes())
        .unwrap();
    let output = viewer.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("zoom 125%"));
    assert!(text.contains("Evidência:"));
    assert!(text.contains("audit ·"));
    assert!(text.contains("v0.8 ·"));
    assert!(text.contains("SVG exportado."));
    assert!(text.contains("versão não encontrada"));
    assert!(!text.contains('\x1b'));
    let exported = fs::read_to_string(&svg).unwrap();
    assert!(exported.starts_with("<svg "));
    assert!(exported.contains("Ideal Mesh v0.9"));
    let duplicate = Command::new(binary)
        .args(["atlas", "svg", "0.9"])
        .arg(&svg)
        .arg("0.8")
        .output()
        .unwrap();
    assert!(!duplicate.status.success());
    assert_eq!(fs::read_to_string(&svg).unwrap(), exported);
    let second = dir.join("comparison.svg");
    let fresh = Command::new(binary)
        .args(["atlas", "svg", "0.9"])
        .arg(&second)
        .arg("0.8")
        .output()
        .unwrap();
    assert!(
        fresh.status.success(),
        "{}",
        String::from_utf8_lossy(&fresh.stderr)
    );
    assert!(fs::read_to_string(second).unwrap().contains("#16775b"));
    fs::remove_dir_all(dir).unwrap();
}
