#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use serde_json::Value;
use std::process::Command;

#[test]
fn observes_capacity_without_accepting_the_lab() {
    let directory = std::env::temp_dir();
    for profile in ["build", "peer"] {
        let result = Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
            .args(["capacity", profile])
            .arg(&directory)
            .output()
            .unwrap();
        let report: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(report["kind"], "p35-capacity-observation");
        assert_eq!(report["profile"], profile);
        assert_eq!(report["lab_acceptance"], "not_assessed");
        assert_eq!(
            result.status.code(),
            Some(if report["planning_targets_met"] == true {
                0
            } else {
                2
            })
        );
        assert!(report["memory_total_bytes"].as_u64().unwrap() > 0);
        assert!(report["disk_available_bytes"].as_u64().is_some());
        assert!(!String::from_utf8_lossy(&result.stdout).contains(directory.to_str().unwrap()));
    }
}

#[test]
fn rejects_invalid_profile_and_directory() {
    for args in [
        ["unknown", "/tmp"],
        ["build", "/nonexistent-p35-capacity-directory"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
            .args(["capacity", args[0], args[1]])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
    }
}
