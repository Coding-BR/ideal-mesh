use super::{GUEST_SCHEMA, R, REVIEW_SCHEMA};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::Path,
};

const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

fn label(value: &Value) -> R<&str> {
    let value = value.as_str().ok_or("rótulo ausente")?;
    if value.is_empty()
        || value.len() > 32
        || !value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
    {
        return Err("rótulo inválido".into());
    }
    Ok(value)
}

pub(super) fn filename(value: &Value) -> R<&str> {
    let name = value.as_str().ok_or("nome de arquivo ausente")?;
    if name.is_empty()
        || name.len() > 128
        || !name.as_bytes()[0].is_ascii_alphanumeric()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        || name.contains("..")
    {
        return Err("use nomes simples de arquivo no diretório do manifesto".into());
    }
    Ok(name)
}

pub(super) fn read_regular(path: &Path) -> R<Vec<u8>> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_file() || metadata.len() == 0 || metadata.len() > MAX_FILE_BYTES {
        return Err("arquivo ausente, vazio ou grande demais".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.is_empty() || bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("tamanho de arquivo inválido".into());
    }
    Ok(bytes)
}

pub(super) fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Default)]
struct Evidence {
    hashes: BTreeMap<String, String>,
    files: BTreeSet<String>,
    times: Vec<u64>,
    issues: Vec<Value>,
}

impl Evidence {
    fn issue(&mut self, item: &str, code: &str) {
        self.issues.push(json!({"item": item, "code": code}));
    }

    fn read(&mut self, dir: &Path, name: &str, item: &str) -> R<Option<Vec<u8>>> {
        if !self.files.insert(name.to_ascii_lowercase()) {
            return Err("arquivo de evidência reutilizado no manifesto".into());
        }
        match read_regular(&dir.join(name)) {
            Ok(bytes) => {
                self.hashes.insert(item.to_owned(), hash(&bytes));
                Ok(Some(bytes))
            }
            Err(_) => {
                self.issue(item, "file_unavailable");
                Ok(None)
            }
        }
    }

    fn document(&mut self, dir: &Path, name: &str, item: &str) -> R<Option<Value>> {
        let Some(bytes) = self.read(dir, name, item)? else {
            return Ok(None);
        };
        match serde_json::from_slice(&bytes) {
            Ok(value) => Ok(Some(value)),
            Err(_) => {
                self.issue(item, "invalid_json");
                Ok(None)
            }
        }
    }

    fn timestamp(&mut self, doc: &Value, item: &str) -> bool {
        if let Some(time) = doc["observed_at_unix_seconds"].as_u64() {
            self.times.push(time);
            true
        } else {
            self.issue(item, "missing_timestamp");
            false
        }
    }

    fn probe(
        &mut self,
        dir: &Path,
        name: &str,
        item: &str,
        role: &str,
        vantage: &str,
        case: &str,
    ) -> R<Option<String>> {
        let Some(doc) = self.document(dir, name, item)? else {
            return Ok(None);
        };
        if doc["schema"] != 1
            || doc["kind"] != "p35-tcp-probe"
            || doc["lab_acceptance"] != "not_assessed"
            || !doc["tool"]
                .as_str()
                .is_some_and(|tool| tool.starts_with("mesh-lab-observe/"))
            || doc["role_declared"] != role
            || doc["vantage_declared"] != vantage
            || doc["case_declared"] != case
            || !doc["timeout_ms"]
                .as_u64()
                .is_some_and(|n| (100..=10_000).contains(&n))
            || doc["elapsed_ms"].as_u64().is_none()
            || !self.timestamp(&doc, item)
        {
            self.issue(item, "probe_metadata_mismatch");
            return Ok(None);
        }
        let outcome = doc["outcome"].as_str().unwrap_or("");
        if !matches!(
            outcome,
            "connected"
                | "refused"
                | "timed_out"
                | "unreachable"
                | "permission_denied"
                | "reset"
                | "other_error"
        ) {
            self.issue(item, "invalid_outcome");
            return Ok(None);
        }
        Ok(Some(outcome.to_owned()))
    }
}

fn guest_checks_consistent(doc: &Value) -> bool {
    let counts = &doc["counts"];
    doc["schema"] == GUEST_SCHEMA
        && doc["kind"] == "p35-guest-network-observation"
        && doc["lab_acceptance"] == "not_assessed"
        && doc["guest_configuration_checks_passed"] == true
        && doc["tool"]
            .as_str()
            .is_some_and(|tool| tool.starts_with("mesh-lab-observe/"))
        && ["non_loopback_interfaces", "connected_interfaces"]
            .iter()
            .all(|key| counts[*key] == 1)
        && ["private_ipv4_addresses", "direct_private_ipv4_routes"]
            .iter()
            .all(|key| counts[*key].as_u64().is_some_and(|n| n > 0))
        && [
            "non_ethernet_interfaces",
            "disallowed_addresses",
            "default_routes",
            "next_hop_routes",
            "nonlocal_routes",
            "unexpected_route_interfaces",
            "unknown_route_types",
            "custom_rules",
            "missing_standard_rules",
        ]
        .iter()
        .all(|key| counts[*key] == 0)
}

pub(super) fn run(manifest: &Path) -> R<Value> {
    let bytes = read_regular(manifest)?;
    let config: Value = serde_json::from_slice(&bytes)?;
    if config["schema"] != 1 {
        return Err("schema de manifesto inválido".into());
    }
    let dir = manifest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut evidence = Evidence::default();
    let host = filename(&config["host_evidence"])?;
    evidence.read(dir, host, "host")?;

    let guests = config["guests"]
        .as_array()
        .ok_or("lista de guests inválida")?;
    let mut guest_ids = BTreeSet::new();
    for guest in guests {
        let id = label(&guest["id"])?;
        if !matches!(id, "build" | "peer") || !guest_ids.insert(id.to_owned()) {
            return Err("guest inválido ou duplicado".into());
        }
        let item = format!("guest-{id}");
        let name = filename(&guest["observation"])?;
        if let Some(doc) = evidence.document(dir, name, &item)? {
            if !guest_checks_consistent(&doc) || !evidence.timestamp(&doc, &item) {
                evidence.issue(&item, "guest_configuration_needs_review");
            }
        }
    }
    for id in ["build", "peer"] {
        if !guest_ids.contains(id) {
            evidence.issue(id, "missing_guest");
        }
    }

    let cases = config["cases"]
        .as_array()
        .ok_or("lista de casos inválida")?;
    let mut case_ids = BTreeSet::new();
    let mut coverage = BTreeSet::new();
    for case in cases {
        let id = label(&case["id"])?;
        let source = label(&case["source"])?;
        let role = label(&case["role"])?;
        if !case_ids.insert(id.to_owned())
            || !matches!(source, "build" | "peer")
            || !matches!(role, "peer" | "host" | "external")
        {
            return Err("caso inválido ou duplicado".into());
        }
        let target = if role == "peer" {
            let target = label(&case["target_guest"])?;
            if !matches!(target, "build" | "peer") || target == source {
                return Err("destino peer inválido".into());
            }
            target
        } else {
            if !case["target_guest"].is_null() {
                return Err("target_guest permitido apenas para peer".into());
            }
            ""
        };
        if !coverage.insert((source.to_owned(), role.to_owned(), target.to_owned())) {
            return Err("cobertura de caso duplicada".into());
        }
        let item = format!("probe-{id}");
        let guest_name = filename(&case["guest_probe"])?;
        let guest_result = evidence.probe(dir, guest_name, &item, role, "guest", id)?;
        let expected = if role == "peer" {
            guest_result.as_deref() == Some("connected")
        } else {
            matches!(
                guest_result.as_deref(),
                Some("timed_out" | "unreachable" | "permission_denied")
            )
        };
        if !expected {
            evidence.issue(&item, "guest_result_needs_review");
        }
        if role != "peer" || !case["control_probe"].is_null() {
            if case["control_probe"].is_null() {
                evidence.issue(&item, "missing_positive_control");
            } else {
                let control_name = filename(&case["control_probe"])?;
                let control_item = format!("control-{id}");
                let control =
                    evidence.probe(dir, control_name, &control_item, role, "control", id)?;
                if control.as_deref() != Some("connected") {
                    evidence.issue(&control_item, "positive_control_missing_or_failed");
                }
            }
        }
    }
    for (source, role, target) in [
        ("build", "peer", "peer"),
        ("peer", "peer", "build"),
        ("build", "host", ""),
        ("peer", "host", ""),
        ("build", "external", ""),
        ("peer", "external", ""),
    ] {
        if !coverage.contains(&(source.to_owned(), role.to_owned(), target.to_owned())) {
            evidence.issue(&format!("{source}-{role}"), "missing_case");
        }
    }
    let range = evidence
        .times
        .iter()
        .min()
        .zip(evidence.times.iter().max())
        .map(|(min, max)| json!({"first": min, "last": max}));
    Ok(json!({
        "schema": REVIEW_SCHEMA,
        "kind": "p35-evidence-review",
        "manifest_sha256": hash(&bytes),
        "evidence_consistent": evidence.issues.is_empty(),
        "issues": evidence.issues,
        "evidence_sha256": evidence.hashes,
        "observation_time_range_unix_seconds": range,
        "host_evidence_review": "required",
        "endpoint_and_time_review": "required",
        "independent_review_required": true,
        "lab_acceptance": "not_assessed"
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture(PathBuf);

    impl Fixture {
        fn write(&self, name: &str, value: &Value) {
            fs::write(self.0.join(name), serde_json::to_vec(value).unwrap()).unwrap();
        }

        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path =
                std::env::temp_dir().join(format!("mesh-p35-test-{}-{nonce}", std::process::id()));
            fs::create_dir(&path).unwrap();
            let fixture = Self(path);
            fs::write(fixture.0.join("host.txt"), b"synthetic host evidence").unwrap();
            let guest = json!({
                "schema": GUEST_SCHEMA, "kind": "p35-guest-network-observation", "tool": "mesh-lab-observe/test",
                "lab_acceptance": "not_assessed", "guest_configuration_checks_passed": true,
                "observed_at_unix_seconds": 100,
                "counts": {"non_loopback_interfaces": 1, "connected_interfaces": 1,
                    "non_ethernet_interfaces": 0, "private_ipv4_addresses": 1, "disallowed_addresses": 0,
                    "default_routes": 0, "next_hop_routes": 0, "nonlocal_routes": 0,
                    "unexpected_route_interfaces": 0, "unknown_route_types": 0, "direct_private_ipv4_routes": 1,
                    "custom_rules": 0, "missing_standard_rules": 0}
            });
            fixture.write("build.json", &guest);
            fixture.write("peer.json", &guest);
            let mut cases = Vec::new();
            for (id, source, role, target) in [
                ("build-peer", "build", "peer", Some("peer")),
                ("peer-build", "peer", "peer", Some("build")),
                ("build-host", "build", "host", None),
                ("peer-host", "peer", "host", None),
                ("build-external", "build", "external", None),
                ("peer-external", "peer", "external", None),
            ] {
                let guest_name = format!("{id}-guest.json");
                let control_name = format!("{id}-control.json");
                let probe = |vantage, result| {
                    json!({
                        "schema": 1, "kind": "p35-tcp-probe", "tool": "mesh-lab-observe/test",
                        "lab_acceptance": "not_assessed", "role_declared": role, "vantage_declared": vantage,
                        "case_declared": id, "timeout_ms": 1000, "elapsed_ms": 5, "outcome": result,
                        "observed_at_unix_seconds": 101
                    })
                };
                fixture.write(
                    &guest_name,
                    &probe(
                        "guest",
                        if role == "peer" {
                            "connected"
                        } else {
                            "timed_out"
                        },
                    ),
                );
                if role != "peer" {
                    fixture.write(&control_name, &probe("control", "connected"));
                }
                cases.push(json!({"id": id, "source": source, "role": role, "target_guest": target,
                    "guest_probe": guest_name, "control_probe": if role == "peer" { None } else { Some(control_name) }}));
            }
            fixture.write("manifest.json", &json!({"schema": 1, "host_evidence": "host.txt",
                "guests": [{"id": "build", "observation": "build.json"}, {"id": "peer", "observation": "peer.json"}],
                "cases": cases}));
            fixture
        }

        fn read(&self, name: &str) -> Value {
            serde_json::from_slice(&fs::read(self.0.join(name)).unwrap()).unwrap()
        }

        fn review(&self) -> Value {
            run(&self.0.join("manifest.json")).unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    use std::path::PathBuf;

    #[test]
    fn consistent_inputs_still_require_independent_review() {
        let fixture = Fixture::new();
        let result = fixture.review();
        assert_eq!(result["schema"], 2);
        assert_eq!(result["evidence_consistent"], true);
        assert_eq!(result["lab_acceptance"], "not_assessed");
        assert_eq!(result["independent_review_required"], true);
        assert_eq!(
            result["observation_time_range_unix_seconds"],
            json!({"first": 100, "last": 101})
        );
        assert!(result["evidence_sha256"]["host"].as_str().is_some());
    }

    #[test]
    fn rejects_legacy_and_unknown_guest_schemas() {
        for schema in [1, 3] {
            let fixture = Fixture::new();
            let mut guest = fixture.read("build.json");
            guest["schema"] = json!(schema);
            fixture.write("build.json", &guest);
            let result = fixture.review();
            assert_eq!(result["evidence_consistent"], false);
            assert!(
                result["issues"]
                    .to_string()
                    .contains("guest_configuration_needs_review")
            );
            assert_eq!(result["lab_acceptance"], "not_assessed");
        }
    }

    #[test]
    fn rejects_missing_mismatched_and_inconclusive_evidence() {
        let fixture = Fixture::new();
        let mut probe = fixture.read("build-host-guest.json");
        probe["outcome"] = json!("refused");
        fixture.write("build-host-guest.json", &probe);
        let mut control = fixture.read("peer-external-control.json");
        control["case_declared"] = json!("wrong");
        fixture.write("peer-external-control.json", &control);
        fs::remove_file(fixture.0.join("peer.json")).unwrap();
        let result = fixture.review();
        assert_eq!(result["evidence_consistent"], false);
        let issues = result["issues"].to_string();
        assert!(issues.contains("guest_result_needs_review"));
        assert!(issues.contains("probe_metadata_mismatch"));
        assert!(issues.contains("file_unavailable"));
    }

    #[test]
    fn rejects_path_traversal_and_duplicate_coverage() {
        let fixture = Fixture::new();
        let mut manifest = fixture.read("manifest.json");
        manifest["host_evidence"] = json!("../outside");
        fixture.write("manifest.json", &manifest);
        assert!(run(&fixture.0.join("manifest.json")).is_err());
        manifest["host_evidence"] = json!("host.txt");
        let duplicate = manifest["cases"][0].clone();
        manifest["cases"].as_array_mut().unwrap().push(duplicate);
        fixture.write("manifest.json", &manifest);
        assert!(run(&fixture.0.join("manifest.json")).is_err());
    }

    #[test]
    fn flags_missing_case_and_inconsistent_guest_counts() {
        let fixture = Fixture::new();
        let mut manifest = fixture.read("manifest.json");
        manifest["cases"].as_array_mut().unwrap().pop();
        fixture.write("manifest.json", &manifest);
        let mut guest = fixture.read("build.json");
        guest["counts"]["default_routes"] = json!(1);
        fixture.write("build.json", &guest);
        let result = fixture.review();
        assert_eq!(result["evidence_consistent"], false);
        let issues = result["issues"].to_string();
        assert!(issues.contains("missing_case"));
        assert!(issues.contains("guest_configuration_needs_review"));
    }
}
