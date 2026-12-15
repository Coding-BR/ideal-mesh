#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

struct Directory(PathBuf);
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn reports_incomplete_evidence_and_rejects_unsafe_paths() {
    let path = std::env::temp_dir().join(format!(
        "mesh-dedicated-cli-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    let dir = Directory(path);
    let manifest = dir.0.join("manifest.json");
    fs::write(dir.0.join("physical.txt"), b"synthetic physical evidence").unwrap();
    let mut config =
        json!({"schema": 1, "physical_evidence": "physical.txt", "nodes": [], "pairs": []});
    fs::write(&manifest, serde_json::to_vec(&config).unwrap()).unwrap();
    let invoke = || {
        Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
            .arg("dedicated-review")
            .arg(&manifest)
            .output()
            .unwrap()
    };
    let result = invoke();
    assert_eq!(result.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["evidence_consistent"], false);
    assert_eq!(report["lab_acceptance"], "not_assessed");
    assert_eq!(report["issues"].as_array().unwrap().len(), 6);
    config["physical_evidence"] = json!("../outside.txt");
    fs::write(&manifest, serde_json::to_vec(&config).unwrap()).unwrap();
    let result = invoke();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
}
