use super::{MAX_ENTRIES, cargo, directory, index, read_manifest};
use crate::R;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

fn parse_raw(bytes: &[u8], name: &str) -> R<BTreeMap<String, Value>> {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut records = BTreeMap::new();
    for line in body.split(|b| *b == b'\n') {
        if records.len() >= MAX_ENTRIES {
            return Err("registros de índice Cargo demais".into());
        }
        let value: Value = serde_json::from_slice(line)?;
        let version = index::record_version(&value, name)?;
        if records.insert(version, value).is_some() {
            return Err("versão duplicada no índice Cargo de referência".into());
        }
    }
    Ok(records)
}

fn snapshot_entry(hash: &mut Sha256, name: &str, bytes: &[u8]) {
    hash.update(name.as_bytes());
    hash.update([0]);
    hash.update(Sha256::digest(bytes));
}

fn changed_fields(left: &Value, right: &Value) -> Vec<String> {
    let mut keys = BTreeSet::new();
    if let Some(object) = left.as_object() {
        keys.extend(object.keys().cloned());
    }
    if let Some(object) = right.as_object() {
        keys.extend(object.keys().cloned());
    }
    keys.into_iter()
        .filter(|key| left.get(key) != right.get(key))
        .collect()
}

pub(super) fn verify(root: &Path, reference: &Path, source: &Path) -> R<(Value, bool)> {
    let (_, local_matches) = index::verify(root, reference)?;
    if !local_matches {
        return Ok((
            json!({
                "schema": 1, "kind": "p35-cargo-index-source-comparison",
                "matches": false, "local_index_matches": false, "source_checked": false,
                "lab_acceptance": "not_assessed"
            }),
            false,
        ));
    }
    let bytes = read_manifest(reference)?;
    let (packages, _) = cargo::lock_packages(&bytes)?;
    directory(source)?;
    let mut wanted: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for package in packages.values() {
        wanted
            .entry(package.name.to_ascii_lowercase())
            .or_default()
            .insert(package.version.clone(), package.checksum.clone());
    }
    let mut snapshot = Sha256::new();
    let config = index::read_optional(source, Path::new("config.json"))?;
    let config_matches = if let Some(config) = config {
        snapshot_entry(&mut snapshot, "config.json", &config);
        let value: Value = serde_json::from_slice(&config)?;
        value == json!({"dl": "https://static.crates.io/crates", "api": "https://crates.io"})
    } else {
        false
    };
    let mut cache_root = PathBuf::new();
    for part in index::INDEX {
        cache_root.push(part);
    }
    cache_root.push(".cache");
    let mut missing_files = 0;
    let mut missing_versions = 0;
    let mut checksum_mismatches = 0;
    let mut differences = Vec::new();
    for (name, versions) in &wanted {
        let key = index::index_key(name);
        let Some(raw) = index::read_optional(source, &key)? else {
            missing_files += 1;
            continue;
        };
        snapshot_entry(&mut snapshot, name, &raw);
        let public = parse_raw(&raw, name)?;
        let cached = index::read_optional(root, &cache_root.join(key))?
            .ok_or("cache Cargo mudou durante a comparação")?;
        let cached = index::parse_cache(&cached, name)?;
        for (version, checksum) in versions {
            let Some(record) = public.get(version) else {
                missing_versions += 1;
                continue;
            };
            if record.get("cksum").and_then(Value::as_str) != Some(checksum) {
                checksum_mismatches += 1;
            }
            let local = cached.get(version).ok_or("versão Cargo local mudou")?;
            if local != record {
                differences.push(json!({
                    "name": name, "version": version, "fields": changed_fields(local, record)
                }));
            }
        }
    }
    let matches = config_matches
        && missing_files == 0
        && missing_versions == 0
        && checksum_mismatches == 0
        && differences.is_empty();
    let source_hash = if missing_files == 0 && config_matches {
        Some(format!("{:x}", snapshot.finalize()))
    } else {
        None
    };
    Ok((
        json!({
            "schema": 1, "kind": "p35-cargo-index-source-comparison",
            "matches": matches, "local_index_matches": true, "source_checked": true,
            "config_matches": config_matches, "index_files": wanted.len(),
            "registry_packages": packages.len(), "missing_files": missing_files,
            "missing_versions": missing_versions, "checksum_mismatches": checksum_mismatches,
            "metadata_differences": differences, "source_snapshot_sha256": source_hash,
            "reference_sha256": format!("{:x}", Sha256::digest(&bytes)),
            "lab_acceptance": "not_assessed"
        }),
        matches,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_records_validate_identity_and_duplicates() {
        let record = json!({"name": "example", "vers": "1.0.0", "cksum": "0".repeat(64)});
        let line = record.to_string();
        assert_eq!(
            parse_raw(line.as_bytes(), "example").unwrap()["1.0.0"],
            record
        );
        assert!(parse_raw(line.as_bytes(), "other").is_err());
        assert!(parse_raw(format!("{line}\n{line}\n").as_bytes(), "example").is_err());
    }

    #[test]
    fn reports_nested_metadata_changes_by_field() {
        let a = json!({"deps": [{"req": "^1"}], "yanked": false});
        let b = json!({"deps": [{"req": "^2"}], "yanked": false, "extra": true});
        assert_eq!(changed_fields(&a, &b), ["deps", "extra"]);
    }
}
