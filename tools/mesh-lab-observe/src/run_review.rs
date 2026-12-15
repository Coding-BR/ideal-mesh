use super::{R, bundle, review};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, io::Read, path::Path};

mod case_coverage;

const FIXED: [&str; 6] = [
    "plan.json",
    "receipt.json",
    "preflight.json",
    "lab-review.json",
    "authorization.txt",
    "checkout-diff.json",
];

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
}

fn string<'a>(doc: &'a Value, key: &str) -> R<&'a str> {
    doc[key]
        .as_str()
        .ok_or_else(|| "campo de recibo inválido".into())
}

fn file_digest(path: &Path) -> R<(String, u64)> {
    let metadata = fs::symlink_metadata(path)?;
    if !bundle::plain(&metadata) || !metadata.is_file() {
        return Err("arquivo inválido".into());
    }
    let mut file = fs::File::open(path)?;
    let mut hash = Sha256::new();
    let mut size = 0u64;
    let mut buffer = [0; 64 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        size = size.checked_add(n as u64).ok_or("arquivo grande demais")?;
        hash.update(&buffer[..n]);
    }
    if size != metadata.len() {
        return Err("arquivo mudou durante a leitura".into());
    }
    Ok((format!("{:x}", hash.finalize()), size))
}

fn issue(issues: &mut Vec<Value>, item: &str, code: &str) {
    issues.push(json!({"item": item, "code": code}));
}

fn pinned_json(root: &Path, name: &str, pin: &str, issues: &mut Vec<Value>) -> Option<Value> {
    let data = review::read_regular(&root.join(name)).ok();
    match data {
        Some(data) if review::hash(&data) == pin => match serde_json::from_slice(&data) {
            Ok(value) => Some(value),
            Err(_) => {
                issue(issues, name, "invalid_json");
                None
            }
        },
        _ => {
            issue(issues, name, "file_missing_or_hash_mismatch");
            None
        }
    }
}

fn check_pin(value: &Value, key: &str) -> R<()> {
    if !bundle::hex(string(value, key)?, 64) {
        return Err("SHA-256 inválido".into());
    }
    Ok(())
}

fn hash_field(doc: &Value, key: &str) -> bool {
    doc[key].as_str().is_some_and(|s| bundle::hex(s, 64))
}

fn verification(doc: &Value, kind: &str) -> bool {
    doc["schema"] == 1
        && doc["kind"] == kind
        && doc["matches"] == true
        && doc["lab_acceptance"] == "not_assessed"
}

fn preflight_matches(doc: &Value, profile: &Value) -> bool {
    let checks = &doc["checks"];
    let inventory = &checks["inventory"];
    let native = &checks["native"];
    let cargo = &checks["cargo"];
    let index = &checks["index_source"];
    let zero = |value: &Value, fields: &[&str]| fields.iter().all(|key| value[*key] == 0);
    doc["schema"] == 1
        && doc["kind"] == "p35-media-preflight"
        && doc["stage"] == "complete"
        && doc["matches"] == true
        && doc["candidate_execution"] == "not_performed"
        && doc["lab_acceptance"] == "not_assessed"
        && doc["profile"] == *profile
        && verification(inventory, "p35-media-verification")
        && inventory["profile_matches"] == true
        && inventory["manifest_hash_matches"] == true
        && inventory["media_checked"] == true
        && hash_field(inventory, "manifest_sha256")
        && zero(inventory, &["missing", "unexpected", "changed"])
        && verification(native, "p35-native-package-verification")
        && native["manifest_matches"] == true
        && hash_field(native, "reference_sha256")
        && zero(native, &["missing", "unexpected", "changed"])
        && verification(cargo, "p35-cargo-cache-verification")
        && cargo["lock_matches"] == true
        && hash_field(cargo, "reference_sha256")
        && zero(cargo, &["missing", "unexpected", "changed"])
        && verification(index, "p35-cargo-index-source-comparison")
        && index["local_index_matches"] == true
        && index["source_checked"] == true
        && index["config_matches"] == true
        && hash_field(index, "source_snapshot_sha256")
        && index["reference_sha256"] == cargo["reference_sha256"]
        && zero(
            index,
            &["missing_files", "missing_versions", "checksum_mismatches"],
        )
        && index["metadata_differences"]
            .as_array()
            .is_some_and(Vec::is_empty)
        && checks["source_pin_matches"] == true
}

fn lab_matches(doc: &Value) -> bool {
    let capacities = &doc["capacities"];
    let pairs = &doc["pairs"];
    doc["schema"] == 1
        && doc["kind"] == "p35-dedicated-lab-review"
        && doc["evidence_consistent"] == true
        && doc["lab_acceptance"] == "not_assessed"
        && doc["independent_review_required"] == true
        && hash_field(doc, "physical_evidence_sha256")
        && capacities.as_object().is_some_and(|m| {
            m.len() == 3
                && ["build", "peer-a", "peer-b"]
                    .iter()
                    .all(|id| hash_field(&capacities[*id], "sha256"))
        })
        && pairs.as_object().is_some_and(|m| {
            m.len() == 3
                && ["build-peer-a", "build-peer-b", "peer-a-peer-b"]
                    .iter()
                    .all(|id| {
                        let pair = &pairs[*id];
                        pair["evidence_consistent"] == true
                            && hash_field(pair, "review_sha256")
                            && hash_field(pair, "manifest_sha256")
                    })
        })
        && doc["issues"].as_array().is_some_and(Vec::is_empty)
}

fn valid_command(value: &Value) -> bool {
    value.as_array().is_some_and(|args| {
        !args.is_empty()
            && args.len() <= 256
            && args.iter().all(|v| {
                v.as_str()
                    .is_some_and(|s| !s.is_empty() && s.len() <= 4096 && !s.contains('\0'))
            })
    })
}

fn check_plan(plan: &Value) -> R<()> {
    if !matches!(plan["schema"].as_u64(), Some(1..=3)) || plan["kind"] != "p35-run-plan" {
        return Err("plano inválido".into());
    }
    let p = &plan["profile"];
    let profile = bundle::profile(
        string(p, "candidate")?,
        string(p, "commit")?,
        string(p, "target")?,
        string(p, "toolchain")?,
    )?;
    if *p != profile
        || !matches!(
            p["candidate"].as_str(),
            Some("fips" | "freenet" | "rust-libp2p")
        )
    {
        return Err("perfil inválido".into());
    }
    for key in [
        "preflight_sha256",
        "lab_review_sha256",
        "authorization_sha256",
    ] {
        check_pin(plan, key)?;
    }
    let env = plan["environment"].as_object().ok_or("ambiente inválido")?;
    if env.get("CARGO_NET_OFFLINE") != Some(&json!("true"))
        || env.iter().any(|(k, v)| {
            let upper = k.to_ascii_uppercase();
            ["TOKEN", "PASSWORD", "SECRET", "CREDENTIAL", "PRIVATE_KEY"]
                .iter()
                .any(|s| upper.contains(s))
                || !v
                    .as_str()
                    .is_some_and(|s| s.len() <= 4096 && !s.contains('\0'))
        })
    {
        return Err("ambiente offline inválido ou contém nome sensível".into());
    }
    let tools = plan["tools"].as_object().ok_or("ferramentas inválidas")?;
    if !tools.contains_key("rustc") || !tools.contains_key("cargo") {
        return Err("rustc e cargo devem ser registrados".into());
    }
    for (name, tool) in tools {
        if !identifier(name)
            || !tool["version"]
                .as_str()
                .is_some_and(|s| !s.is_empty() && s.len() <= 512)
        {
            return Err("identidade de ferramenta inválida".into());
        }
        check_pin(tool, "sha256")?;
    }
    let steps = plan["steps"].as_array().ok_or("etapas inválidas")?;
    if steps.is_empty() || steps.len() > 100 {
        return Err("quantidade de etapas inválida".into());
    }
    let mut ids = BTreeSet::new();
    for step in steps {
        let id = string(step, "id")?;
        if !identifier(id) || !ids.insert(id) || !valid_command(&step["argv"]) {
            return Err("etapa inválida ou duplicada".into());
        }
    }
    case_coverage::validate(plan)?;
    let mut names: BTreeSet<String> = FIXED.iter().map(|s| s.to_string()).collect();
    let artifacts = plan["artifacts"].as_array().ok_or("artefatos inválidos")?;
    for value in artifacts {
        let name = review::filename(value)?;
        if !names.insert(name.to_ascii_lowercase()) {
            return Err("nome de artefato duplicado".into());
        }
    }
    let mut paths = BTreeSet::new();
    for value in plan["allowed_checkout_changes"]
        .as_array()
        .ok_or("política de alterações inválida")?
    {
        let path = value.as_str().ok_or("caminho inválido")?;
        if !bundle::relative_path(path) || !paths.insert(path.to_ascii_lowercase()) {
            return Err("caminho permitido inválido ou duplicado".into());
        }
    }
    Ok(())
}

fn record(
    root: &Path,
    item: &Value,
    names: &mut BTreeSet<String>,
    issues: &mut Vec<Value>,
) -> R<()> {
    let name = review::filename(&item["file"])?;
    check_pin(item, "sha256")?;
    let size = item["size"].as_u64().ok_or("tamanho inválido")?;
    if !names.insert(name.to_ascii_lowercase()) {
        return Err("arquivo de evidência reutilizado".into());
    }
    match file_digest(&root.join(name)) {
        Ok((hash, actual)) if hash == item["sha256"].as_str().unwrap() && actual == size => (),
        _ => issue(issues, "record", "file_missing_or_hash_mismatch"),
    }
    Ok(())
}

pub(super) fn run(root: &Path, pin: &str) -> R<Value> {
    if !bundle::hex(pin, 64) {
        return Err("SHA-256 do plano inválido".into());
    }
    let meta = fs::symlink_metadata(root)?;
    if !bundle::plain(&meta) || !meta.is_dir() {
        return Err("diretório inválido".into());
    }
    let data = review::read_regular(&root.join("plan.json"))?;
    if review::hash(&data) != pin {
        return Ok(
            json!({"schema": 1, "kind": "p35-run-review", "stage": "plan_pin", "evidence_consistent": false,
            "reported_execution_status": "not_assessed", "lab_acceptance": "not_assessed", "independent_review_required": true}),
        );
    }
    let plan: Value = serde_json::from_slice(&data)?;
    check_plan(&plan)?;
    let mut issues = Vec::new();
    let preflight = pinned_json(
        root,
        "preflight.json",
        string(&plan, "preflight_sha256")?,
        &mut issues,
    );
    if let Some(doc) = preflight
        && !preflight_matches(&doc, &plan["profile"])
    {
        issue(&mut issues, "preflight", "preflight_inconsistent");
    }
    if let Some(doc) = pinned_json(
        root,
        "lab-review.json",
        string(&plan, "lab_review_sha256")?,
        &mut issues,
    ) && !lab_matches(&doc)
    {
        issue(&mut issues, "lab-review", "lab_review_inconsistent");
    }
    match review::read_regular(&root.join("authorization.txt")) {
        Ok(bytes) if review::hash(&bytes) == plan["authorization_sha256"].as_str().unwrap() => (),
        _ => issue(
            &mut issues,
            "authorization",
            "file_missing_or_hash_mismatch",
        ),
    }
    let receipt: Value =
        serde_json::from_slice(&review::read_regular(&root.join("receipt.json"))?)?;
    if receipt["schema"] != plan["schema"] || receipt["kind"] != "p35-run-receipt" {
        return Err("recibo inválido".into());
    }
    if receipt.get("case_steps") != plan.get("case_steps") {
        issue(&mut issues, "case_steps", "plan_mismatch");
    }
    for (key, expected) in [
        ("plan_sha256", json!(pin)),
        ("profile", plan["profile"].clone()),
        ("environment", plan["environment"].clone()),
        ("tools", plan["tools"].clone()),
    ] {
        if receipt[key] != expected {
            issue(&mut issues, key, "plan_mismatch");
        }
    }
    let (Some(start), Some(end)) = (
        receipt["started_at_unix_seconds"].as_u64(),
        receipt["finished_at_unix_seconds"].as_u64(),
    ) else {
        return Err("intervalo do recibo inválido".into());
    };
    if end < start {
        issue(&mut issues, "time", "invalid_interval");
    }
    check_pin(&receipt, "checkout_diff_sha256")?;
    if let Some(diff) = pinned_json(
        root,
        "checkout-diff.json",
        string(&receipt, "checkout_diff_sha256")?,
        &mut issues,
    ) {
        if diff["schema"] != 1 || diff["kind"] != "p35-checkout-diff" {
            issue(&mut issues, "checkout", "invalid_diff");
        }
        let changes = diff["changes"].as_array().ok_or("diferenças inválidas")?;
        let allowed: BTreeSet<&str> = plan["allowed_checkout_changes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let mut seen = BTreeSet::new();
        for change in changes {
            let path = string(change, "path")?;
            if !bundle::relative_path(path)
                || !seen.insert(path.to_ascii_lowercase())
                || !allowed.contains(path)
                || !matches!(
                    change["status"].as_str(),
                    Some("added" | "modified" | "deleted")
                )
            {
                issue(&mut issues, "checkout", "unexpected_change");
            }
        }
    }
    let planned = plan["steps"].as_array().unwrap();
    let steps = receipt["steps"]
        .as_array()
        .ok_or("etapas do recibo inválidas")?;
    let mut names: BTreeSet<String> = FIXED.iter().map(|s| s.to_string()).collect();
    let expected_artifacts: BTreeSet<&str> = plan["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for name in &expected_artifacts {
        names.insert(name.to_ascii_lowercase());
    }
    let mut failed = false;
    if steps.len() > planned.len() {
        issue(&mut issues, "steps", "extra_steps");
    }
    for (i, step) in steps.iter().enumerate() {
        if planned
            .get(i)
            .is_none_or(|p| step["id"] != p["id"] || step["argv"] != p["argv"])
        {
            issue(&mut issues, "steps", "command_mismatch");
        }
        let code = step["exit_code"]
            .as_i64()
            .ok_or("código de saída inválido")?;
        failed |= code != 0;
        record(root, &step["log"], &mut names, &mut issues)?;
    }
    let artifacts = receipt["artifacts"]
        .as_array()
        .ok_or("artefatos do recibo inválidos")?;
    let mut found = BTreeSet::new();
    for artifact in artifacts {
        let name = review::filename(&artifact["file"])?;
        if !expected_artifacts.contains(name) || !found.insert(name) {
            issue(&mut issues, "artifacts", "unexpected_or_duplicate");
            continue;
        }
        names.remove(&name.to_ascii_lowercase());
        record(root, artifact, &mut names, &mut issues)?;
    }
    let complete = steps.len() == planned.len() && found == expected_artifacts;
    let status = if !issues.is_empty() {
        "inconsistent"
    } else if failed {
        "failed"
    } else if complete {
        "passed"
    } else {
        "incomplete"
    };
    Ok(
        json!({"schema": 1, "kind": "p35-run-review", "stage": "complete", "plan_sha256": pin,
        "profile": plan["profile"], "evidence_consistent": issues.is_empty(), "issues": issues,
        "reported_execution_status": status, "case_coverage": case_coverage::report(&plan, steps, issues.is_empty()),
        "lab_acceptance": "not_assessed", "independent_review_required": true}),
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
        fn write(&self, name: &str, value: &Value) -> String {
            let bytes = serde_json::to_vec(value).unwrap();
            fs::write(self.0.join(name), &bytes).unwrap();
            review::hash(&bytes)
        }
        fn read(&self, name: &str) -> Value {
            serde_json::from_slice(&fs::read(self.0.join(name)).unwrap()).unwrap()
        }
        fn record(&self, name: &str, bytes: &[u8]) -> Value {
            fs::write(self.0.join(name), bytes).unwrap();
            json!({"file": name, "sha256": review::hash(bytes), "size": bytes.len()})
        }
        fn pin(&self) -> String {
            review::hash(&fs::read(self.0.join("plan.json")).unwrap())
        }
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "mesh-run-review-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir(&path).unwrap();
            let f = Self(path);
            let profile = json!({"candidate": "fips", "commit": "0".repeat(40), "target": "x86_64-unknown-linux-gnu", "toolchain": "1.94.1"});
            let hash = "a".repeat(64);
            let preflight = f.write("preflight.json", &json!({"schema": 1, "kind": "p35-media-preflight", "stage": "complete", "matches": true,
                "candidate_execution": "not_performed", "lab_acceptance": "not_assessed", "profile": profile,
                "checks": {"source_pin_matches": true,
                    "inventory": {"schema": 1, "kind": "p35-media-verification", "matches": true, "lab_acceptance": "not_assessed",
                        "profile_matches": true, "manifest_hash_matches": true, "media_checked": true, "manifest_sha256": hash,
                        "missing": 0, "unexpected": 0, "changed": 0},
                    "native": {"schema": 1, "kind": "p35-native-package-verification", "matches": true, "lab_acceptance": "not_assessed",
                        "manifest_matches": true, "reference_sha256": hash, "missing": 0, "unexpected": 0, "changed": 0},
                    "cargo": {"schema": 1, "kind": "p35-cargo-cache-verification", "matches": true, "lab_acceptance": "not_assessed",
                        "lock_matches": true, "reference_sha256": hash, "missing": 0, "unexpected": 0, "changed": 0},
                    "index_source": {"schema": 1, "kind": "p35-cargo-index-source-comparison", "matches": true, "lab_acceptance": "not_assessed",
                        "local_index_matches": true, "source_checked": true, "config_matches": true, "source_snapshot_sha256": hash,
                        "reference_sha256": hash, "missing_files": 0, "missing_versions": 0, "checksum_mismatches": 0, "metadata_differences": []}}}));
            let lab = f.write("lab-review.json", &json!({"schema": 1, "kind": "p35-dedicated-lab-review", "evidence_consistent": true,
                "lab_acceptance": "not_assessed", "independent_review_required": true, "physical_evidence_sha256": hash, "issues": [],
                "capacities": {"build": {"sha256": hash}, "peer-a": {"sha256": hash}, "peer-b": {"sha256": hash}},
                "pairs": {"build-peer-a": {"review_sha256": hash, "manifest_sha256": hash, "evidence_consistent": true},
                    "build-peer-b": {"review_sha256": hash, "manifest_sha256": hash, "evidence_consistent": true},
                    "peer-a-peer-b": {"review_sha256": hash, "manifest_sha256": hash, "evidence_consistent": true}}}));
            let auth = b"synthetic authorization record";
            fs::write(f.0.join("authorization.txt"), auth).unwrap();
            let tools = json!({"rustc": {"version": "rustc 1.94.1", "sha256": "1".repeat(64)},
                "cargo": {"version": "cargo 1.94.1", "sha256": "2".repeat(64)}});
            let environment = json!({"CARGO_NET_OFFLINE": "true"});
            let argv = json!(["cargo", "build", "--frozen"]);
            let plan = json!({"schema": 1, "kind": "p35-run-plan", "profile": profile, "preflight_sha256": preflight,
                "lab_review_sha256": lab, "authorization_sha256": review::hash(auth), "environment": environment, "tools": tools,
                "steps": [{"id": "build", "argv": argv}], "artifacts": ["output.bin"], "allowed_checkout_changes": []});
            let pin = f.write("plan.json", &plan);
            let diff = f.write(
                "checkout-diff.json",
                &json!({"schema": 1, "kind": "p35-checkout-diff", "changes": []}),
            );
            let log = f.record("build.log", b"synthetic log");
            let artifact = f.record("output.bin", b"synthetic output");
            f.write("receipt.json", &json!({"schema": 1, "kind": "p35-run-receipt", "plan_sha256": pin, "profile": profile,
                "environment": environment, "tools": tools, "started_at_unix_seconds": 100, "finished_at_unix_seconds": 101,
                "checkout_diff_sha256": diff, "steps": [{"id": "build", "argv": argv, "exit_code": 0, "log": log}], "artifacts": [artifact]}));
            f
        }
        fn run(&self) -> Value {
            run(&self.0, &self.pin()).unwrap()
        }
        fn with_case_coverage(&self) {
            let cases = json!({"P292-COM-01": ["build"], "P292-COM-02": ["test"],
                "P292-FIP-01": ["test"], "P292-FIP-02": ["test"], "P292-FIP-03": ["build", "test"], "P292-FIP-04": ["test"]});
            let mut plan = self.read("plan.json");
            plan["schema"] = json!(3);
            plan["case_steps"] = cases.clone();
            plan["steps"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id": "test", "argv": ["cargo", "test", "--frozen"]}));
            let pin = self.write("plan.json", &plan);
            let mut receipt = self.read("receipt.json");
            receipt["schema"] = json!(3);
            receipt["case_steps"] = cases;
            receipt["plan_sha256"] = json!(pin);
            receipt["steps"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id": "test", "argv": ["cargo", "test", "--frozen"],
                "exit_code": 0, "log": self.record("test.log", b"synthetic test log")}));
            self.write("receipt.json", &receipt);
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn verifies_consistency_without_claiming_acceptance() {
        let f = Fixture::new();
        let result = f.run();
        assert_eq!(result["evidence_consistent"], true);
        assert_eq!(result["reported_execution_status"], "passed");
        assert_eq!(result["case_coverage"]["status"], "not_assessed");
        assert_eq!(result["lab_acceptance"], "not_assessed");
        assert_eq!(result["independent_review_required"], true);
    }

    #[test]
    fn reviews_case_steps_and_reports_partial_or_failed_runs() {
        let f = Fixture::new();
        f.with_case_coverage();
        let result = f.run();
        assert_eq!(result["reported_execution_status"], "passed");
        assert_eq!(result["case_coverage"]["status"], "reported_passed");
        assert_eq!(
            result["case_coverage"]["cases"]["P292-FIP-03"]["status"],
            "reported_passed"
        );

        let original = f.read("receipt.json");
        let mut receipt = original.clone();
        receipt["steps"].as_array_mut().unwrap().pop();
        f.write("receipt.json", &receipt);
        let result = f.run();
        assert_eq!(result["reported_execution_status"], "incomplete");
        assert_eq!(
            result["case_coverage"]["cases"]["P292-COM-01"]["status"],
            "reported_passed"
        );
        assert_eq!(
            result["case_coverage"]["cases"]["P292-FIP-03"]["status"],
            "incomplete"
        );

        receipt = original.clone();
        receipt["steps"][1]["exit_code"] = json!(1);
        f.write("receipt.json", &receipt);
        let result = f.run();
        assert_eq!(result["reported_execution_status"], "failed");
        assert_eq!(result["case_coverage"]["status"], "failed");

        receipt = original;
        receipt["case_steps"]["P292-FIP-03"] = json!(["build"]);
        f.write("receipt.json", &receipt);
        let result = f.run();
        assert_eq!(result["evidence_consistent"], false);
        assert_eq!(result["case_coverage"]["status"], "inconsistent");
    }

    #[test]
    fn reads_legacy_fips_receipts_with_epoch_coverage_missing() {
        let f = Fixture::new();
        f.with_case_coverage();
        let mut plan = f.read("plan.json");
        let mut receipt = f.read("receipt.json");
        plan["schema"] = json!(2);
        receipt["schema"] = json!(2);
        plan["case_steps"]
            .as_object_mut()
            .unwrap()
            .remove("P292-FIP-04");
        receipt["case_steps"]
            .as_object_mut()
            .unwrap()
            .remove("P292-FIP-04");
        receipt["plan_sha256"] = json!(f.write("plan.json", &plan));
        f.write("receipt.json", &receipt);
        let result = f.run();
        assert_eq!(result["evidence_consistent"], true);
        assert_eq!(result["case_coverage"]["status"], "incomplete");
        assert_eq!(
            result["case_coverage"]["cases"]["P292-FIP-04"]["status"],
            "not_assessed"
        );
        assert_eq!(result["lab_acceptance"], "not_assessed");
    }

    #[test]
    fn rejects_missing_unknown_and_invalid_case_mappings() {
        let f = Fixture::new();
        f.with_case_coverage();
        let plan = f.read("plan.json");
        for replacement in [
            json!([]),
            json!(["absent"]),
            json!(["test", "test"]),
            json!("test"),
        ] {
            let mut invalid = plan.clone();
            invalid["case_steps"]["P292-FIP-01"] = replacement;
            assert!(check_plan(&invalid).is_err());
        }
        let mut invalid = plan.clone();
        invalid["case_steps"]
            .as_object_mut()
            .unwrap()
            .remove("P292-FIP-01");
        assert!(check_plan(&invalid).is_err());
        invalid["case_steps"]["P292-FRE-01"] = json!(["test"]);
        assert!(check_plan(&invalid).is_err());
        let mut old = plan;
        old["schema"] = json!(1);
        assert!(check_plan(&old).is_err());
    }
    #[test]
    fn detects_tampering_commands_and_checkout_changes() {
        let f = Fixture::new();
        fs::write(f.0.join("output.bin"), b"changed").unwrap();
        let mut receipt = f.read("receipt.json");
        receipt["steps"][0]["argv"] = json!(["cargo", "test"]);
        receipt["checkout_diff_sha256"] = json!(f.write(
            "checkout-diff.json",
            &json!({"schema": 1, "kind": "p35-checkout-diff",
            "changes": [{"path": "Cargo.lock", "status": "modified"}]})
        ));
        f.write("receipt.json", &receipt);
        let result = f.run();
        assert_eq!(result["evidence_consistent"], false);
        let issues = result["issues"].to_string();
        assert!(
            issues.contains("file_missing_or_hash_mismatch")
                && issues.contains("command_mismatch")
                && issues.contains("unexpected_change")
        );
    }
    #[test]
    fn distinguishes_failure_and_incomplete_from_consistency() {
        let f = Fixture::new();
        let mut receipt = f.read("receipt.json");
        receipt["steps"][0]["exit_code"] = json!(1);
        receipt["artifacts"] = json!([]);
        f.write("receipt.json", &receipt);
        let result = f.run();
        assert_eq!(result["evidence_consistent"], true);
        assert_eq!(result["reported_execution_status"], "failed");
        receipt["steps"][0]["exit_code"] = json!(0);
        f.write("receipt.json", &receipt);
        assert_eq!(f.run()["reported_execution_status"], "incomplete");
    }
    #[test]
    fn checks_plan_pin_before_reading_evidence() {
        let f = Fixture::new();
        fs::remove_file(f.0.join("receipt.json")).unwrap();
        let result = run(&f.0, &"f".repeat(64)).unwrap();
        assert_eq!(result["stage"], "plan_pin");
        assert_eq!(result["evidence_consistent"], false);
    }

    #[test]
    fn rejects_success_flags_without_nested_evidence() {
        let f = Fixture::new();
        let profile = f.read("plan.json")["profile"].clone();
        let mut preflight = f.read("preflight.json");
        assert!(preflight_matches(&preflight, &profile));
        preflight["checks"]["cargo"]["changed"] = json!(1);
        assert!(!preflight_matches(&preflight, &profile));
        preflight["checks"]["cargo"] = Value::Null;
        assert!(!preflight_matches(&preflight, &profile));
        let mut lab = f.read("lab-review.json");
        assert!(lab_matches(&lab));
        lab["pairs"]["peer-a-peer-b"] = Value::Null;
        assert!(!lab_matches(&lab));
    }
}
