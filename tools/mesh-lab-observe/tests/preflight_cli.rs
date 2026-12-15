use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

const PROFILE: [&str; 4] = [
    "fips",
    "0123456789abcdef0123456789abcdef01234567",
    "x86_64-unknown-linux-gnu",
    "1.94.1",
];

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[test]
fn preflight_checks_all_stages_and_stops_at_untrusted_inventory() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("mesh-preflight-cli-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let media = dir.join("media");
    let index = media.join("cargo-home/registry/index/index.crates.io-1949cf8c6b5b557f");
    let cached = index.join(".cache/ex/am/example");
    let crates = media.join("cargo-home/registry/cache/index.crates.io-1949cf8c6b5b557f");
    let deb = media.join("native/deb");
    let source = dir.join("source");
    fs::create_dir_all(cached.parent().unwrap()).unwrap();
    fs::create_dir_all(&crates).unwrap();
    fs::create_dir_all(&deb).unwrap();
    fs::create_dir_all(source.join("ex/am")).unwrap();
    let checksum = hash(b"crate");
    let lock = format!(
        "version = 4\n[[package]]\nname = \"example\"\nversion = \"1.0.0\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{checksum}\"\n"
    );
    let lock_ref = dir.join("reference.lock");
    fs::write(&lock_ref, &lock).unwrap();
    fs::write(media.join("Cargo.lock"), lock).unwrap();
    fs::write(crates.join("example-1.0.0.crate"), b"crate").unwrap();
    let config = br#"{"dl":"https://static.crates.io/crates","api":"https://crates.io"}"#;
    fs::write(index.join("config.json"), config).unwrap();
    fs::write(source.join("config.json"), config).unwrap();
    let record = json!({"name": "example", "vers": "1.0.0", "cksum": checksum});
    fs::write(source.join("ex/am/example"), format!("{record}\n")).unwrap();
    let mut cache = b"\x03\x02\0\0\0etag: test\0".to_vec();
    cache.extend_from_slice(b"1.0.0\0");
    cache.extend_from_slice(record.to_string().as_bytes());
    cache.push(0);
    fs::write(cached, cache).unwrap();
    let deb_hash = hash(b"deb");
    let native = json!({"schema": 1, "packages": [{
        "name": "example", "version": "1.0", "architecture": "amd64",
        "filename": "pool/main/e/example/example.deb", "sha256": deb_hash,
        "bytes": 3, "index": "noble-main-Packages"
    }]});
    let native_ref = dir.join("native.json");
    let native_bytes = serde_json::to_vec(&native).unwrap();
    fs::write(&native_ref, &native_bytes).unwrap();
    fs::write(media.join("native/manifest.json"), native_bytes).unwrap();
    fs::write(deb.join(format!("{deb_hash}.deb")), b"deb").unwrap();
    let exe = env!("CARGO_BIN_EXE_mesh-lab-observe");
    let inventory = Command::new(exe)
        .args(["bundle", "inventory"])
        .arg(&media)
        .args(PROFILE)
        .output()
        .unwrap();
    assert!(inventory.status.success());
    let inv_hash = hash(&inventory.stdout);
    let inv = dir.join("inventory.json");
    fs::write(&inv, inventory.stdout).unwrap();
    let compare = Command::new(exe)
        .args(["bundle", "index-compare"])
        .arg(&media)
        .arg(&lock_ref)
        .arg(&source)
        .output()
        .unwrap();
    assert!(compare.status.success());
    let source_pin =
        serde_json::from_slice::<Value>(&compare.stdout).unwrap()["source_snapshot_sha256"]
            .as_str()
            .unwrap()
            .to_owned();
    let run = |root: &std::path::Path, pin: &str, source_pin: &str| -> Output {
        Command::new(exe)
            .args(["bundle", "preflight"])
            .arg(root)
            .arg(&inv)
            .arg(pin)
            .args(PROFILE)
            .arg(&native_ref)
            .arg(&lock_ref)
            .arg(&source)
            .arg(source_pin)
            .output()
            .unwrap()
    };
    let clean = run(&media, &inv_hash, &source_pin);
    assert!(clean.status.success());
    let report: Value = serde_json::from_slice(&clean.stdout).unwrap();
    assert_eq!(report["stage"], "complete");
    assert_eq!(report["lab_acceptance"], "not_assessed");
    let round = dir.join("round");
    fs::create_dir(&round).unwrap();
    let write = |name: &str, bytes: &[u8]| {
        fs::write(round.join(name), bytes).unwrap();
        hash(bytes)
    };
    let write_json = |name: &str, value: &Value| write(name, &serde_json::to_vec(value).unwrap());
    let preflight_hash = write("preflight.json", &clean.stdout);
    let h = "a".repeat(64);
    let lab_hash = write_json(
        "lab-review.json",
        &json!({"schema": 1, "kind": "p35-dedicated-lab-review",
        "evidence_consistent": true, "lab_acceptance": "not_assessed", "independent_review_required": true,
        "physical_evidence_sha256": h, "issues": [],
        "capacities": {"build": {"sha256": h}, "peer-a": {"sha256": h}, "peer-b": {"sha256": h}},
        "pairs": {"build-peer-a": {"review_sha256": h, "manifest_sha256": h, "evidence_consistent": true},
            "build-peer-b": {"review_sha256": h, "manifest_sha256": h, "evidence_consistent": true},
            "peer-a-peer-b": {"review_sha256": h, "manifest_sha256": h, "evidence_consistent": true}}}),
    );
    let authorization = write("authorization.txt", b"synthetic approval record");
    let tools = json!({"rustc": {"version": "test", "sha256": h}, "cargo": {"version": "test", "sha256": h}});
    let environment = json!({"CARGO_NET_OFFLINE": "true"});
    let argv = json!(["cargo", "build", "--frozen"]);
    let plan_hash = write_json(
        "plan.json",
        &json!({"schema": 1, "kind": "p35-run-plan", "profile": report["profile"],
        "preflight_sha256": preflight_hash, "lab_review_sha256": lab_hash, "authorization_sha256": authorization,
        "tools": tools, "environment": environment, "steps": [{"id": "build", "argv": argv}],
        "artifacts": ["output.bin"], "allowed_checkout_changes": []}),
    );
    let diff_hash = write_json(
        "checkout-diff.json",
        &json!({"schema": 1, "kind": "p35-checkout-diff", "changes": []}),
    );
    let log_hash = write("build.log", b"synthetic log");
    let output_hash = write("output.bin", b"synthetic output");
    write_json(
        "receipt.json",
        &json!({"schema": 1, "kind": "p35-run-receipt", "plan_sha256": plan_hash,
        "profile": report["profile"], "tools": tools, "environment": environment,
        "started_at_unix_seconds": 100, "finished_at_unix_seconds": 101, "checkout_diff_sha256": diff_hash,
        "steps": [{"id": "build", "argv": argv, "exit_code": 0, "log": {"file": "build.log", "size": 13, "sha256": log_hash}}],
        "artifacts": [{"file": "output.bin", "size": 16, "sha256": output_hash}]}),
    );
    let reviewed = Command::new(exe)
        .args(["run-review"])
        .arg(&round)
        .arg(&plan_hash)
        .output()
        .unwrap();
    assert!(
        reviewed.status.success(),
        "{}",
        String::from_utf8_lossy(&reviewed.stderr)
    );
    let reviewed: Value = serde_json::from_slice(&reviewed.stdout).unwrap();
    assert_eq!(reviewed["reported_execution_status"], "passed");
    let wrong = run(&dir.join("absent"), &"0".repeat(64), &source_pin);
    assert_eq!(wrong.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&wrong.stdout).unwrap();
    assert_eq!(report["checks"]["inventory"]["media_checked"], false);
    assert!(report["checks"].get("native").is_none());
    let mut wrong_native = native.clone();
    wrong_native["scope"] = json!("different");
    fs::write(&native_ref, serde_json::to_vec(&wrong_native).unwrap()).unwrap();
    let native_failure = run(&media, &inv_hash, &source_pin);
    assert_eq!(native_failure.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&native_failure.stdout).unwrap();
    assert_eq!(report["stage"], "native");
    assert!(report["checks"].get("cargo").is_none());
    fs::write(&native_ref, serde_json::to_vec(&native).unwrap()).unwrap();
    let original_lock = fs::read(&lock_ref).unwrap();
    let mut wrong_lock = original_lock.clone();
    wrong_lock.push(b'\n');
    fs::write(&lock_ref, wrong_lock).unwrap();
    let lock_failure = run(&media, &inv_hash, &source_pin);
    assert_eq!(lock_failure.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&lock_failure.stdout).unwrap();
    assert_eq!(report["stage"], "cargo");
    assert!(report["checks"].get("index_source").is_none());
    fs::write(&lock_ref, original_lock).unwrap();
    let wrong_source = run(&media, &inv_hash, &"0".repeat(64));
    assert_eq!(wrong_source.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&wrong_source.stdout).unwrap();
    assert_eq!(report["checks"]["source_pin_matches"], false);
    assert_eq!(run(&media, &inv_hash, "invalid").status.code(), Some(1));
    fs::write(media.join("extra"), b"unexpected").unwrap();
    let changed = run(&media, &inv_hash, &source_pin);
    assert_eq!(changed.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert_eq!(report["stage"], "inventory");
    fs::remove_dir_all(dir).unwrap();
}
