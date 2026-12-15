use serde_json::{Value, json};
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn cache(version: &str, checksum: &str) -> Vec<u8> {
    let mut data = b"\x03\x02\0\0\0etag: test\0".to_vec();
    data.extend_from_slice(version.as_bytes());
    data.push(0);
    data.extend_from_slice(
        json!({"name": "example", "vers": version, "cksum": checksum})
            .to_string()
            .as_bytes(),
    );
    data.push(0);
    data
}

#[test]
fn index_verify_cli_checks_selected_records_and_configuration() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mesh-index-cli-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let media = dir.join("media");
    let index = media.join("cargo-home/registry/index/index.crates.io-1949cf8c6b5b557f");
    let entry = index.join(".cache/ex/am/example");
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    let hash = "0".repeat(64);
    let lock = format!(
        "version = 4\n[[package]]\nname = \"example\"\nversion = \"1.0.0\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{hash}\"\n"
    );
    let reference = dir.join("reference.lock");
    fs::write(&reference, &lock).unwrap();
    fs::write(media.join("Cargo.lock"), lock).unwrap();
    fs::write(
        index.join("config.json"),
        br#"{"dl":"https://static.crates.io/crates","api":"https://crates.io"}"#,
    )
    .unwrap();
    fs::write(&entry, cache("1.0.0", &hash)).unwrap();
    let verify = || {
        Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
            .args(["bundle", "index-verify"])
            .arg(&media)
            .arg(&reference)
            .output()
            .unwrap()
    };
    let clean = verify();
    assert!(clean.status.success());
    let report: Value = serde_json::from_slice(&clean.stdout).unwrap();
    assert_eq!(report["matches"], true);
    let source = dir.join("source");
    let raw = source.join("ex/am/example");
    fs::create_dir_all(raw.parent().unwrap()).unwrap();
    fs::write(
        source.join("config.json"),
        br#"{"dl":"https://static.crates.io/crates","api":"https://crates.io"}"#,
    )
    .unwrap();
    let public_record = json!({"name": "example", "vers": "1.0.0", "cksum": hash});
    fs::write(&raw, format!("{public_record}\n")).unwrap();
    let compare = || {
        Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
            .args(["bundle", "index-compare"])
            .arg(&media)
            .arg(&reference)
            .arg(&source)
            .output()
            .unwrap()
    };
    let same = compare();
    assert!(same.status.success());
    let report: Value = serde_json::from_slice(&same.stdout).unwrap();
    assert_eq!(report["matches"], true);
    assert!(report["source_snapshot_sha256"].as_str().is_some());
    let mut altered = public_record.clone();
    altered["deps"] = json!([{"name": "dependency", "req": "^2"}]);
    fs::write(&raw, format!("{altered}\n")).unwrap();
    let different = compare();
    assert_eq!(different.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&different.stdout).unwrap();
    assert_eq!(report["metadata_differences"][0]["fields"][0], "deps");
    fs::remove_file(&raw).unwrap();
    let absent = compare();
    assert_eq!(absent.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&absent.stdout).unwrap();
    assert_eq!(report["missing_files"], 1);
    fs::write(&raw, b"not JSON").unwrap();
    assert_eq!(compare().status.code(), Some(1));
    fs::write(&entry, cache("1.0.0", &"1".repeat(64))).unwrap();
    let changed = verify();
    assert_eq!(changed.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert_eq!(report["changed"], 1);
    let local_invalid = compare();
    assert_eq!(local_invalid.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&local_invalid.stdout).unwrap();
    assert_eq!(report["source_checked"], false);
    fs::write(&entry, cache("2.0.0", &hash)).unwrap();
    let version = verify();
    assert_eq!(version.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&version.stdout).unwrap();
    assert_eq!(report["missing_versions"], 1);
    fs::write(&entry, cache("1.0.0", &hash)).unwrap();
    fs::write(
        index.join("config.json"),
        br#"{"dl":"https://example.org"}"#,
    )
    .unwrap();
    let config = verify();
    assert_eq!(config.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&config.stdout).unwrap();
    assert_eq!(report["config_matches"], false);
    fs::write(
        index.join("config.json"),
        br#"{"dl":"https://static.crates.io/crates","api":"https://crates.io"}"#,
    )
    .unwrap();
    fs::remove_file(&entry).unwrap();
    let missing = verify();
    assert_eq!(missing.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&missing.stdout).unwrap();
    assert_eq!(report["missing_files"], 1);
    fs::write(&entry, b"invalid cache").unwrap();
    assert_eq!(verify().status.code(), Some(1));
    fs::remove_dir_all(dir).unwrap();
}
