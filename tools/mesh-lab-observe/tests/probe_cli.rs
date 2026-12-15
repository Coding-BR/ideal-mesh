use serde_json::Value;
use std::{net::TcpListener, process::Command};

#[test]
fn probe_cli_reports_loopback_without_address() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let output = Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
        .args(["probe", "peer", "control", "smoke01", &address, "1000"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["outcome"], "connected");
    assert_eq!(report["vantage_declared"], "control");
    assert_eq!(report["lab_acceptance"], "not_assessed");
    assert!(!String::from_utf8(output.stdout).unwrap().contains(&address));
    let _connection = listener.accept().unwrap();
}

#[test]
fn probe_cli_rejects_hostnames_without_resolving() {
    let output = Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
        .args([
            "probe",
            "external",
            "guest",
            "case01",
            "example.org:443",
            "1000",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}
