use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn native_verify_cli_reports_tampering_and_invalid_reference() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mesh-native-cli-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let media = dir.join("media");
    let reference = dir.join("reference.json");
    fs::create_dir_all(media.join("native/deb")).unwrap();
    let hash = format!("{:x}", Sha256::digest(b"package"));
    let manifest = json!({"schema": 1, "packages": [{
        "name": "example", "version": "1.0", "architecture": "all",
        "filename": "pool/main/e/example/example_1.0_all.deb",
        "sha256": hash, "bytes": 7, "index": "noble-main-Packages"
    }]});
    fs::write(&reference, serde_json::to_vec(&manifest).unwrap()).unwrap();
    fs::write(
        media.join("native/manifest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
    let package = media.join(format!("native/deb/{hash}.deb"));
    fs::write(&package, b"package").unwrap();
    let verify = || {
        Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
            .args(["bundle", "native-verify"])
            .arg(&media)
            .arg(&reference)
            .output()
            .unwrap()
    };
    let clean = verify();
    assert!(clean.status.success());
    let report: Value = serde_json::from_slice(&clean.stdout).unwrap();
    assert_eq!(report["matches"], true);
    fs::write(package, b"changed").unwrap();
    let changed = verify();
    assert_eq!(changed.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert_eq!(report["changed"], 1);
    fs::write(&reference, b"{}").unwrap();
    assert_eq!(verify().status.code(), Some(1));
    fs::remove_dir_all(&dir).unwrap();
}
