use serde_json::Value;
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn review_cli_reports_missing_evidence_without_accepting_lab() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mesh-review-cli-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let manifest = dir.join("manifest.json");
    fs::write(&manifest, include_str!("../p35-manifest.example.json")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
        .arg("review")
        .arg(&manifest)
        .output()
        .unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(output.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["evidence_consistent"], false);
    assert_eq!(report["lab_acceptance"], "not_assessed");
    assert!(report["issues"].as_array().unwrap().len() >= 2);
}
