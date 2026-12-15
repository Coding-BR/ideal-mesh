use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn inventory_and_verify_cli_detect_tampering() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mesh-bundle-cli-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let media = dir.join("media");
    let manifest = dir.join("inventory.json");
    fs::create_dir(&media).unwrap();
    fs::write(media.join("source.tar"), b"synthetic source").unwrap();
    let profile = [
        "fips",
        "0123456789abcdef0123456789abcdef01234567",
        "x86_64-unknown-linux-gnu",
        "1.94.1",
    ];
    let exe = env!("CARGO_BIN_EXE_mesh-lab-observe");
    let inventory = Command::new(exe)
        .args(["bundle", "inventory"])
        .arg(&media)
        .args(profile)
        .output()
        .unwrap();
    assert!(inventory.status.success());
    let doc: Value = serde_json::from_slice(&inventory.stdout).unwrap();
    assert_eq!(doc["kind"], "p35-media-inventory");
    fs::write(&manifest, inventory.stdout).unwrap();
    let hash = format!("{:x}", Sha256::digest(fs::read(&manifest).unwrap()));
    let pinned = |root: &std::path::Path, pin: &str| {
        Command::new(exe)
            .args(["bundle", "verify-pinned"])
            .arg(root)
            .arg(&manifest)
            .arg(pin)
            .args(profile)
            .output()
            .unwrap()
    };
    let verified = pinned(&media, &hash);
    assert!(verified.status.success());
    let report: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(report["manifest_hash_matches"], true);
    let wrong = pinned(&dir.join("missing"), &"0".repeat(64));
    assert_eq!(wrong.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&wrong.stdout).unwrap();
    assert_eq!(report["media_checked"], false);
    assert_eq!(pinned(&media, "invalid").status.code(), Some(1));
    let verify = || {
        Command::new(exe)
            .args(["bundle", "verify"])
            .arg(&media)
            .arg(&manifest)
            .args(profile)
            .output()
            .unwrap()
    };
    let clean = verify();
    assert!(clean.status.success());
    fs::write(media.join("source.tar"), b"modified").unwrap();
    let changed = verify();
    assert_eq!(changed.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert_eq!(report["changed"], 1);
    assert_eq!(report["lab_acceptance"], "not_assessed");
    fs::remove_dir_all(&dir).unwrap();
}
