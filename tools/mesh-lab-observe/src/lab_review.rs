use super::{R, capacity, review};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const NODES: [&str; 3] = ["build", "peer-a", "peer-b"];
const PAIRS: [(&str, &str); 3] = [
    ("build", "peer-a"),
    ("build", "peer-b"),
    ("peer-a", "peer-b"),
];

fn capacity_matches(doc: &Value, profile: &str) -> bool {
    let Some(architecture) = doc["architecture"].as_str() else {
        return false;
    };
    if architecture.is_empty()
        || architecture.len() > 32
        || !architecture
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return false;
    }
    let Some(parallelism) = doc["logical_parallelism"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
    else {
        return false;
    };
    let (Some(total), Some(available), Some(disk)) = (
        doc["memory_total_bytes"].as_u64(),
        doc["memory_available_bytes"].as_u64(),
        doc["disk_available_bytes"].as_u64(),
    ) else {
        return false;
    };
    if parallelism == 0
        || total == 0
        || available > total
        || doc["profile"] != profile
        || !doc["tool"]
            .as_str()
            .is_some_and(|s| s.starts_with("mesh-lab-observe/"))
        || doc["observed_at_unix_seconds"].as_u64().is_none()
    {
        return false;
    }
    let Ok(expected) = capacity::report(profile, architecture, parallelism, total, available, disk)
    else {
        return false;
    };
    expected
        .as_object()
        .unwrap()
        .iter()
        .all(|(key, value)| doc.get(key) == Some(value))
}

pub(super) fn run(manifest: &Path) -> R<Value> {
    let bytes = review::read_regular(manifest)?;
    let config: Value = serde_json::from_slice(&bytes)?;
    if config["schema"] != 1 {
        return Err("schema de laboratório dedicado inválido".into());
    }
    let root = manifest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut issues = Vec::new();
    let mut times = Vec::new();
    let mut files = BTreeSet::new();
    let mut capacity_hashes = BTreeSet::new();
    let mut pair_hashes = BTreeSet::new();
    let mut capacities = BTreeMap::new();
    let mut pairs = BTreeMap::new();
    let mut planning_met = true;
    let physical = review::filename(&config["physical_evidence"])?;
    files.insert(physical.to_ascii_lowercase());
    let physical_hash = match review::read_regular(&root.join(physical)) {
        Ok(data) => Some(review::hash(&data)),
        Err(_) => {
            issues.push(json!({"item": "physical", "code": "file_unavailable"}));
            None
        }
    };
    let nodes = config["nodes"].as_array().ok_or("lista de nós inválida")?;
    let mut seen_nodes = BTreeSet::new();
    for node in nodes {
        let id = node["id"].as_str().ok_or("nó inválido")?;
        if !NODES.contains(&id) || !seen_nodes.insert(id) {
            return Err("nó desconhecido ou duplicado".into());
        }
        let name = review::filename(&node["capacity"])?;
        if !files.insert(name.to_ascii_lowercase()) {
            return Err("arquivo de capacidade reutilizado".into());
        }
        let data = match review::read_regular(&root.join(name)) {
            Ok(data) => data,
            Err(_) => {
                issues.push(json!({"item": id, "code": "capacity_unavailable"}));
                continue;
            }
        };
        let profile = if id == "build" { "build" } else { "peer" };
        let doc: Value = match serde_json::from_slice(&data) {
            Ok(doc) => doc,
            Err(_) => {
                issues.push(json!({"item": id, "code": "capacity_invalid_json"}));
                continue;
            }
        };
        if !capacity_matches(&doc, profile) {
            issues.push(json!({"item": id, "code": "capacity_inconsistent"}));
            continue;
        }
        times.push(doc["observed_at_unix_seconds"].as_u64().unwrap());
        let digest = review::hash(&data);
        if !capacity_hashes.insert(digest.clone()) {
            issues.push(json!({"item": id, "code": "duplicate_capacity_content"}));
        }
        let met = doc["planning_targets_met"] == true;
        planning_met &= met;
        capacities.insert(
            id.to_owned(),
            json!({"sha256": digest, "planning_targets_met": met}),
        );
    }
    for id in NODES {
        if !seen_nodes.contains(id) {
            issues.push(json!({"item": id, "code": "missing_node"}));
        }
    }
    let entries = config["pairs"]
        .as_array()
        .ok_or("lista de pares inválida")?;
    let mut seen_pairs = BTreeSet::new();
    for pair in entries {
        let left = pair["left"].as_str().ok_or("par inválido")?;
        let right = pair["right"].as_str().ok_or("par inválido")?;
        if !PAIRS.contains(&(left, right)) || !seen_pairs.insert((left, right)) {
            return Err("par desconhecido ou duplicado".into());
        }
        let id = format!("{left}-{right}");
        let directory = root.join(&id);
        if !fs::symlink_metadata(&directory).is_ok_and(|m| m.file_type().is_dir()) {
            issues.push(json!({"item": id, "code": "pair_directory_unavailable"}));
            continue;
        }
        let result = match review::run(&directory.join("manifest.json")) {
            Ok(result) => result,
            Err(_) => {
                issues.push(json!({"item": id, "code": "pair_review_invalid"}));
                continue;
            }
        };
        if result["evidence_consistent"] != true {
            issues.push(json!({"item": id, "code": "pair_review_needs_review"}));
        }
        if let Some(range) = result["observation_time_range_unix_seconds"].as_object() {
            for key in ["first", "last"] {
                if let Some(time) = range.get(key).and_then(Value::as_u64) {
                    times.push(time);
                }
            }
        }
        let digest = review::hash(&serde_json::to_vec(&result)?);
        if !pair_hashes.insert(digest.clone()) {
            issues.push(json!({"item": id, "code": "duplicate_pair_evidence"}));
        }
        pairs.insert(id, json!({"review_sha256": digest,
            "manifest_sha256": result["manifest_sha256"], "evidence_consistent": result["evidence_consistent"], "issues": result["issues"]}));
    }
    for (left, right) in PAIRS {
        if !seen_pairs.contains(&(left, right)) {
            issues.push(json!({"item": format!("{left}-{right}"), "code": "missing_pair"}));
        }
    }
    let range = times
        .iter()
        .min()
        .zip(times.iter().max())
        .map(|(a, b)| json!({"first": a, "last": b}));
    Ok(
        json!({"schema": 1, "kind": "p35-dedicated-lab-review", "manifest_sha256": review::hash(&bytes),
        "physical_evidence_sha256": physical_hash, "capacities": capacities, "pairs": pairs,
        "evidence_consistent": issues.is_empty(), "issues": issues,
        "capacity_planning_targets_met": capacities.len() == NODES.len() && planning_met,
        "observation_time_range_unix_seconds": range, "physical_identity_review": "required",
        "endpoint_and_time_review": "required", "independent_review_required": true, "lab_acceptance": "not_assessed"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    struct Fixture(PathBuf);
    impl Fixture {
        fn write(&self, path: &Path, doc: &Value) {
            fs::write(path, serde_json::to_vec(doc).unwrap()).unwrap();
        }
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "mesh-dedicated-test-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir(&root).unwrap();
            let fixture = Self(root);
            fs::write(
                fixture.0.join("physical.txt"),
                b"synthetic physical evidence",
            )
            .unwrap();
            let mut nodes = Vec::new();
            for (i, id) in NODES.into_iter().enumerate() {
                let profile = if id == "build" { "build" } else { "peer" };
                let mut doc = capacity::report(
                    profile,
                    "x86_64",
                    8,
                    32 * 1024u64.pow(3),
                    20 * 1024u64.pow(3),
                    220 * 1024u64.pow(3),
                )
                .unwrap();
                doc["tool"] = json!("mesh-lab-observe/test");
                doc["observed_at_unix_seconds"] = json!(100 + i);
                let name = format!("{id}.json");
                fixture.write(&fixture.0.join(&name), &doc);
                nodes.push(json!({"id": id, "capacity": name}));
            }
            let mut pairs = Vec::new();
            for (i, (left, right)) in PAIRS.into_iter().enumerate() {
                let dir = fixture.0.join(format!("{left}-{right}"));
                fs::create_dir(&dir).unwrap();
                fs::write(dir.join("host.txt"), b"synthetic host evidence").unwrap();
                let guest = json!({"schema": 2, "kind": "p35-guest-network-observation", "tool": "mesh-lab-observe/test",
                    "lab_acceptance": "not_assessed", "guest_configuration_checks_passed": true, "observed_at_unix_seconds": 110 + i,
                    "counts": {"non_loopback_interfaces": 1, "connected_interfaces": 1, "non_ethernet_interfaces": 0,
                        "private_ipv4_addresses": 1, "disallowed_addresses": 0, "default_routes": 0, "next_hop_routes": 0,
                        "nonlocal_routes": 0, "unexpected_route_interfaces": 0, "unknown_route_types": 0,
                        "direct_private_ipv4_routes": 1, "custom_rules": 0, "missing_standard_rules": 0}});
                fixture.write(&dir.join("build.json"), &guest);
                fixture.write(&dir.join("peer.json"), &guest);
                let mut cases = Vec::new();
                for (id, source, role, target) in [
                    ("build-peer", "build", "peer", Some("peer")),
                    ("peer-build", "peer", "peer", Some("build")),
                    ("build-host", "build", "host", None),
                    ("peer-host", "peer", "host", None),
                    ("build-external", "build", "external", None),
                    ("peer-external", "peer", "external", None),
                ] {
                    let probe = |vantage, outcome| {
                        json!({"schema": 1, "kind": "p35-tcp-probe", "tool": "mesh-lab-observe/test",
                        "lab_acceptance": "not_assessed", "role_declared": role, "vantage_declared": vantage,
                        "case_declared": id, "timeout_ms": 1000, "elapsed_ms": 5, "outcome": outcome,
                        "observed_at_unix_seconds": 120 + i})
                    };
                    let guest_name = format!("{id}-guest.json");
                    let control_name = format!("{id}-control.json");
                    fixture.write(
                        &dir.join(&guest_name),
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
                        fixture.write(&dir.join(&control_name), &probe("control", "connected"));
                    }
                    cases.push(json!({"id": id, "source": source, "role": role, "target_guest": target,
                        "guest_probe": guest_name, "control_probe": if role == "peer" { None } else { Some(control_name) }}));
                }
                fixture.write(&dir.join("manifest.json"), &json!({"schema": 1, "host_evidence": "host.txt",
                    "guests": [{"id": "build", "observation": "build.json"}, {"id": "peer", "observation": "peer.json"}], "cases": cases}));
                pairs.push(json!({"left": left, "right": right}));
            }
            fixture.write(&fixture.0.join("manifest.json"), &json!({"schema": 1, "physical_evidence": "physical.txt", "nodes": nodes, "pairs": pairs}));
            fixture
        }
        fn run(&self) -> Value {
            run(&self.0.join("manifest.json")).unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn consistent_evidence_still_requires_physical_review() {
        let fixture = Fixture::new();
        let result = fixture.run();
        assert_eq!(result["evidence_consistent"], true);
        assert_eq!(result["capacity_planning_targets_met"], true);
        assert_eq!(result["lab_acceptance"], "not_assessed");
        assert_eq!(result["independent_review_required"], true);
    }

    #[test]
    fn detects_tampering_and_missing_pair() {
        let fixture = Fixture::new();
        let path = fixture.0.join("peer-a.json");
        let mut capacity: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        capacity["checks"]["available_disk"] = json!(false);
        fixture.write(&path, &capacity);
        fs::remove_dir_all(fixture.0.join("build-peer-b")).unwrap();
        let result = fixture.run();
        assert_eq!(result["evidence_consistent"], false);
        let issues = result["issues"].to_string();
        assert!(
            issues.contains("capacity_inconsistent")
                && issues.contains("pair_directory_unavailable")
        );
    }

    #[test]
    fn rejects_reused_paths_and_duplicate_nodes() {
        let fixture = Fixture::new();
        let path = fixture.0.join("manifest.json");
        let mut manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        manifest["nodes"][1]["capacity"] = json!("../other.json");
        fixture.write(&path, &manifest);
        assert!(run(&path).is_err());
        manifest["nodes"][1]["capacity"] = json!("peer-a.json");
        manifest["nodes"][1]["id"] = json!("build");
        fixture.write(&path, &manifest);
        assert!(run(&path).is_err());
    }
}
