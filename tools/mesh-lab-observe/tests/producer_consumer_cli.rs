use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn path_str(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
        .args(args)
        .output()
        .unwrap()
}

fn report(output: Output, code: i32) -> Value {
    assert_eq!(
        output.status.code(),
        Some(code),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("mesh-pipeline-{}-{nonce}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, bytes: &[u8]) -> String {
        let dest = self.0.join(path);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(dest, bytes).unwrap();
        digest(bytes)
    }

    fn json(&self, path: &str, value: &Value) -> String {
        self.write(path, &serde_json::to_vec(value).unwrap())
    }

    fn record(&self, path: &str, bytes: &[u8]) -> Value {
        let hash = self.write(&format!("run/{path}"), bytes);
        json!({"file": path, "sha256": hash, "size": bytes.len()})
    }

    fn media(&self) -> (String, String) {
        let archive_hash = digest(b"synthetic crate");
        let lock = format!(
            "version = 4\n[[package]]\nname = \"example\"\nversion = \"1.0.0\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{archive_hash}\"\n"
        );
        self.write("reference.lock", lock.as_bytes());
        self.write("media/Cargo.lock", lock.as_bytes());
        let registry = "media/cargo-home/registry";
        self.write(
            &format!("{registry}/cache/index.crates.io-1949cf8c6b5b557f/example-1.0.0.crate"),
            b"synthetic crate",
        );
        let index = format!("{registry}/index/index.crates.io-1949cf8c6b5b557f");
        let config = br#"{"dl":"https://static.crates.io/crates","api":"https://crates.io"}"#;
        self.write(&format!("{index}/config.json"), config);
        self.write("source/config.json", config);
        let entry = json!({"name": "example", "vers": "1.0.0", "cksum": archive_hash});
        let mut cached = b"\x03\x02\0\0\0etag: test\0".to_vec();
        cached.extend_from_slice(b"1.0.0\0");
        cached.extend_from_slice(entry.to_string().as_bytes());
        cached.push(0);
        self.write(&format!("{index}/.cache/ex/am/example"), &cached);
        self.write("source/ex/am/example", format!("{entry}\n").as_bytes());
        let native_hash = self.write("media/native/deb/placeholder", b"synthetic package");
        fs::rename(
            self.0.join("media/native/deb/placeholder"),
            self.0.join(format!("media/native/deb/{native_hash}.deb")),
        )
        .unwrap();
        let native = json!({"schema": 1, "packages": [{"name": "example", "version": "1.0",
            "architecture": "all", "filename": "pool/main/e/example/example_1.0_all.deb",
            "sha256": native_hash, "bytes": 17, "index": "noble-main-Packages"}]});
        self.json("native-reference.json", &native);
        self.json("media/native/manifest.json", &native);
        let media = self.0.join("media");
        let lock = self.0.join("reference.lock");
        let source = self.0.join("source");
        let comparison = report(
            cli(&[
                "bundle",
                "index-compare",
                path_str(&media),
                path_str(&lock),
                path_str(&source),
            ]),
            0,
        );
        let source_pin = comparison["source_snapshot_sha256"]
            .as_str()
            .unwrap()
            .to_owned();
        let inventory = cli(&[
            "bundle",
            "inventory",
            path_str(&media),
            "fips",
            "0123456789abcdef0123456789abcdef01234567",
            "x86_64-unknown-linux-gnu",
            "1.94.1",
        ]);
        assert!(inventory.status.success());
        let inventory_pin = self.write("inventory.json", &inventory.stdout);
        (inventory_pin, source_pin)
    }

    fn lab(&self) -> String {
        self.write("lab/physical.txt", b"synthetic physical evidence");
        let mut nodes = Vec::new();
        for (i, id) in ["build", "peer-a", "peer-b"].into_iter().enumerate() {
            let (profile, parallelism, memory, disk) = if id == "build" {
                ("build", 4, 16, 200)
            } else {
                ("peer", 2, 8, 60)
            };
            let gib = 1024u64.pow(3);
            let capacity = json!({"schema": 1, "kind": "p35-capacity-observation", "profile": profile,
                "architecture": "x86_64", "logical_parallelism": 1, "memory_total_bytes": 2 * gib,
                "memory_available_bytes": gib, "disk_available_bytes": 2 * gib,
                "planning_targets": {"logical_parallelism": parallelism, "memory_available_bytes": memory * gib,
                    "disk_available_bytes": disk * gib},
                "checks": {"architecture": true, "parallelism": false, "available_memory": false, "available_disk": false},
                "planning_targets_met": false, "lab_acceptance": "not_assessed",
                "tool": "mesh-lab-observe/test", "observed_at_unix_seconds": 100 + i});
            let name = format!("{id}.json");
            self.json(&format!("lab/{name}"), &capacity);
            nodes.push(json!({"id": id, "capacity": name}));
        }
        let mut pairs = Vec::new();
        for (i, (left, right)) in [
            ("build", "peer-a"),
            ("build", "peer-b"),
            ("peer-a", "peer-b"),
        ]
        .into_iter()
        .enumerate()
        {
            let dir = format!("lab/{left}-{right}");
            self.write(&format!("{dir}/host.txt"), b"synthetic host evidence");
            let guest = json!({"schema": 2, "kind": "p35-guest-network-observation",
                "tool": "mesh-lab-observe/test", "lab_acceptance": "not_assessed",
                "guest_configuration_checks_passed": true, "observed_at_unix_seconds": 110 + i,
                "counts": {"non_loopback_interfaces": 1, "connected_interfaces": 1, "non_ethernet_interfaces": 0,
                    "private_ipv4_addresses": 1, "disallowed_addresses": 0, "default_routes": 0, "next_hop_routes": 0,
                    "nonlocal_routes": 0, "unexpected_route_interfaces": 0, "unknown_route_types": 0,
                    "direct_private_ipv4_routes": 1, "custom_rules": 0, "missing_standard_rules": 0}});
            self.json(&format!("{dir}/build.json"), &guest);
            self.json(&format!("{dir}/peer.json"), &guest);
            let mut cases = Vec::new();
            for (id, source, role, target) in [
                ("build-peer", "build", "peer", Some("peer")),
                ("peer-build", "peer", "peer", Some("build")),
                ("build-host", "build", "host", None),
                ("peer-host", "peer", "host", None),
                ("build-external", "build", "external", None),
                ("peer-external", "peer", "external", None),
            ] {
                let probe = |vantage: &str, outcome: &str| {
                    json!({"schema": 1, "kind": "p35-tcp-probe",
                    "tool": "mesh-lab-observe/test", "lab_acceptance": "not_assessed",
                    "role_declared": role, "vantage_declared": vantage, "case_declared": id,
                    "timeout_ms": 1000, "elapsed_ms": 5, "outcome": outcome, "observed_at_unix_seconds": 120 + i})
                };
                let guest_name = format!("{id}-guest.json");
                let control_name = format!("{id}-control.json");
                self.json(
                    &format!("{dir}/{guest_name}"),
                    &probe(
                        "guest",
                        if role == "peer" {
                            "connected"
                        } else {
                            "unreachable"
                        },
                    ),
                );
                if role != "peer" {
                    self.json(
                        &format!("{dir}/{control_name}"),
                        &probe("control", "connected"),
                    );
                }
                cases.push(json!({"id": id, "source": source, "role": role, "target_guest": target,
                    "guest_probe": guest_name, "control_probe": if role == "peer" { None } else { Some(control_name) }}));
            }
            self.json(&format!("{dir}/manifest.json"), &json!({"schema": 1, "host_evidence": "host.txt",
                "guests": [{"id": "build", "observation": "build.json"}, {"id": "peer", "observation": "peer.json"}],
                "cases": cases}));
            pairs.push(json!({"left": left, "right": right}));
        }
        self.json("lab/manifest.json", &json!({"schema": 1, "physical_evidence": "physical.txt", "nodes": nodes, "pairs": pairs}));
        let manifest = self.0.join("lab/manifest.json");
        let output = cli(&["dedicated-review", path_str(&manifest)]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let lab: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(lab["evidence_consistent"], true, "{lab}");
        assert_eq!(lab["capacity_planning_targets_met"], false);
        assert_eq!(lab["lab_acceptance"], "not_assessed");
        self.write("run/lab-review.json", &output.stdout)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn real_reports_flow_into_receipt_review_without_executing_the_plan() {
    let f = Fixture::new();
    let (inventory_pin, source_pin) = f.media();
    let preflight = |source_pin: &str| {
        let media = f.0.join("media");
        let inventory = f.0.join("inventory.json");
        let native = f.0.join("native-reference.json");
        let lock = f.0.join("reference.lock");
        let source = f.0.join("source");
        cli(&[
            "bundle",
            "preflight",
            path_str(&media),
            path_str(&inventory),
            &inventory_pin,
            "fips",
            "0123456789abcdef0123456789abcdef01234567",
            "x86_64-unknown-linux-gnu",
            "1.94.1",
            path_str(&native),
            path_str(&lock),
            path_str(&source),
            source_pin,
        ])
    };
    let output = preflight(&source_pin);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let preflight_doc: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(preflight_doc["stage"], "complete");
    assert_eq!(preflight_doc["candidate_execution"], "not_performed");
    let preflight_pin = f.write("run/preflight.json", &output.stdout);
    let wrong_source = report(preflight(&"0".repeat(64)), 2);
    assert_eq!(wrong_source["stage"], "index_source");
    f.write("media/Cargo.lock", b"altered");
    let altered_media = report(preflight(&source_pin), 2);
    assert_eq!(altered_media["stage"], "inventory");

    let lab_pin = f.lab();
    let auth_pin = f.write(
        "run/authorization.txt",
        b"synthetic fixture; no authorization granted",
    );
    let profile = preflight_doc["profile"].clone();
    let environment = json!({"CARGO_NET_OFFLINE": "true"});
    let tools = json!({"rustc": {"version": "synthetic rustc", "sha256": "1".repeat(64)},
        "cargo": {"version": "synthetic cargo", "sha256": "2".repeat(64)}});
    let steps = json!([{"id": "build", "argv": ["cargo", "build", "--frozen"]},
        {"id": "test", "argv": ["cargo", "test", "--frozen"]}]);
    let cases = json!({"P292-COM-01": ["build"], "P292-COM-02": ["test"],
        "P292-FIP-01": ["test"], "P292-FIP-02": ["test"], "P292-FIP-03": ["build", "test"], "P292-FIP-04": ["test"]});
    let plan = json!({"schema": 3, "kind": "p35-run-plan", "profile": profile,
        "preflight_sha256": preflight_pin, "lab_review_sha256": lab_pin, "authorization_sha256": auth_pin,
        "environment": environment, "tools": tools, "steps": steps, "case_steps": cases,
        "artifacts": ["output.bin"], "allowed_checkout_changes": ["Cargo.lock"]});
    let plan_pin = f.json("run/plan.json", &plan);
    f.write("checkout/Cargo.lock", b"original lock");
    let checkout = f.0.join("checkout");
    let before = cli(&["checkout", "snapshot", path_str(&checkout)]);
    assert!(before.status.success());
    f.write("before.json", &before.stdout);
    f.write("checkout/Cargo.lock", b"changed lock");
    let after = cli(&["checkout", "snapshot", path_str(&checkout)]);
    assert!(after.status.success());
    f.write("after.json", &after.stdout);
    let difference = cli(&[
        "checkout",
        "diff",
        path_str(&f.0.join("before.json")),
        path_str(&f.0.join("after.json")),
    ]);
    let difference_doc = report(difference, 0);
    assert_eq!(
        difference_doc["changes"],
        json!([{"path": "Cargo.lock", "status": "modified"}])
    );
    let diff = f.json("run/checkout-diff.json", &difference_doc);
    let build_log = f.record("build.log", b"synthetic build log");
    let test_log = f.record("test.log", b"synthetic test log");
    let artifact = f.record("output.bin", b"synthetic artifact");
    let mut receipt = json!({"schema": 3, "kind": "p35-run-receipt", "plan_sha256": plan_pin,
        "profile": profile, "environment": environment, "tools": tools, "case_steps": cases,
        "started_at_unix_seconds": 100, "finished_at_unix_seconds": 101, "checkout_diff_sha256": diff,
        "steps": [{"id": "build", "argv": steps[0]["argv"], "exit_code": 0, "log": build_log},
            {"id": "test", "argv": steps[1]["argv"], "exit_code": 0, "log": test_log}], "artifacts": [artifact]});
    f.json("run/receipt.json", &receipt);
    let run = || cli(&["run-review", path_str(&f.0.join("run")), &plan_pin]);
    let passed = report(run(), 0);
    assert_eq!(passed["evidence_consistent"], true);
    assert_eq!(passed["reported_execution_status"], "passed");
    assert_eq!(passed["case_coverage"]["status"], "reported_passed");
    assert_eq!(passed["lab_acceptance"], "not_assessed");
    assert_eq!(passed["independent_review_required"], true);

    receipt["steps"][1]["exit_code"] = json!(1);
    f.json("run/receipt.json", &receipt);
    let failed = report(run(), 0);
    assert_eq!(failed["reported_execution_status"], "failed");
    assert_eq!(failed["case_coverage"]["status"], "failed");
    f.write("run/preflight.json", b"altered report");
    let altered = report(run(), 2);
    assert_eq!(altered["evidence_consistent"], false);
    assert_eq!(altered["reported_execution_status"], "inconsistent");
    assert_eq!(altered["case_coverage"]["status"], "inconsistent");
}
