use super::{cargo, hex, index_source, native, verify_pinned};
use crate::R;
use serde_json::{Value, json};
use std::path::Path;

fn result(profile: &Value, stage: &str, checks: Value, matches: bool) -> (Value, bool) {
    (
        json!({
            "schema": 1, "kind": "p35-media-preflight",
            "profile": profile, "stage": stage, "checks": checks,
            "matches": matches, "candidate_execution": "not_performed",
            "lab_acceptance": "not_assessed"
        }),
        matches,
    )
}

pub(super) struct Request<'a> {
    pub root: &'a Path,
    pub inventory: &'a Path,
    pub inventory_pin: &'a str,
    pub profile: &'a Value,
    pub native_manifest: &'a Path,
    pub lock: &'a Path,
    pub source: &'a Path,
    pub source_pin: &'a str,
}

pub(super) fn verify(request: Request<'_>) -> R<(Value, bool)> {
    let Request {
        root,
        inventory,
        inventory_pin,
        profile,
        native_manifest,
        lock,
        source,
        source_pin,
    } = request;
    if !hex(source_pin, 64) {
        return Err("SHA-256 da coleta deve ter 64 dígitos hexadecimais minúsculos".into());
    }
    let mut checks = json!({});
    let (report, matches) = verify_pinned(root, inventory, profile, inventory_pin)?;
    checks["inventory"] = report;
    if !matches {
        return Ok(result(profile, "inventory", checks, false));
    }
    let (report, matches) = native::verify(root, native_manifest)?;
    checks["native"] = report;
    if !matches {
        return Ok(result(profile, "native", checks, false));
    }
    let (report, matches) = cargo::verify(root, lock)?;
    checks["cargo"] = report;
    if !matches {
        return Ok(result(profile, "cargo", checks, false));
    }
    let (report, matches) = index_source::verify(root, lock, source)?;
    let source_matches = report["source_snapshot_sha256"].as_str() == Some(source_pin);
    checks["index_source"] = report;
    checks["source_pin_matches"] = json!(source_matches);
    if !matches || !source_matches {
        return Ok(result(profile, "index_source", checks, false));
    }
    Ok(result(profile, "complete", checks, true))
}
