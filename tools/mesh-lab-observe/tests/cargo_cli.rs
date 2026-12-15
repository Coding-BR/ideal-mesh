use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn cargo_verify_cli_reports_matches_mismatches_and_invalid_input() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mesh-cargo-cli-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let media = dir.join("media");
    let cache = media.join("cargo-home/registry/cache/index.crates.io-1949cf8c6b5b557f");
    fs::create_dir_all(&cache).unwrap();
    let hash = format!("{:x}", Sha256::digest(b"archive"));
    let lock = format!(
        "version = 4\n[[package]]\nname = \"example\"\nversion = \"1.0.0\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{hash}\"\n"
    );
    let reference = dir.join("reference.lock");
    fs::write(&reference, &lock).unwrap();
    fs::write(media.join("Cargo.lock"), lock).unwrap();
    let archive = cache.join("example-1.0.0.crate");
    fs::write(&archive, b"archive").unwrap();
    let verify = || {
        Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
            .args(["bundle", "cargo-verify"])
            .arg(&media)
            .arg(&reference)
            .output()
            .unwrap()
    };
    let clean = verify();
    assert!(clean.status.success());
    let report: Value = serde_json::from_slice(&clean.stdout).unwrap();
    assert_eq!(report["matches"], true);
    assert_eq!(report["registry_packages"], 1);
    fs::write(archive, b"modified").unwrap();
    let changed = verify();
    assert_eq!(changed.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert_eq!(report["changed"], 1);
    fs::write(&reference, b"invalid TOML = [").unwrap();
    assert_eq!(verify().status.code(), Some(1));
    fs::remove_dir_all(dir).unwrap();
}
