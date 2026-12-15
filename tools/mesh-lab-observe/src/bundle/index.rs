use super::{MAX_ENTRIES, cargo, directory, hex, plain, read_manifest};
use crate::R;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(super) const INDEX: [&str; 4] = [
    "cargo-home",
    "registry",
    "index",
    "index.crates.io-1949cf8c6b5b557f",
];

pub(super) fn index_key(name: &str) -> PathBuf {
    let name = name.to_ascii_lowercase();
    match name.len() {
        1 => Path::new("1").join(&name),
        2 => Path::new("2").join(&name),
        3 => Path::new("3").join(&name[..1]).join(&name),
        _ => Path::new(&name[..2]).join(&name[2..4]).join(&name),
    }
}

pub(super) fn read_optional(root: &Path, relative: &Path) -> R<Option<Vec<u8>>> {
    let mut path = root.to_path_buf();
    let parts: Vec<_> = relative.components().collect();
    for (i, part) in parts.iter().enumerate() {
        path.push(part.as_os_str());
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        if !plain(&meta) || (i + 1 < parts.len() && !meta.is_dir()) {
            return Err("caminho de índice Cargo inválido ou com link".into());
        }
    }
    Ok(Some(read_manifest(&path)?))
}

pub(super) fn record_version(value: &Value, name: &str) -> R<String> {
    let record_name = value.get("name").and_then(Value::as_str);
    let version = value
        .get("vers")
        .and_then(Value::as_str)
        .ok_or("versão de índice Cargo ausente")?;
    let checksum = value
        .get("cksum")
        .and_then(Value::as_str)
        .ok_or("checksum do índice Cargo ausente")?;
    if !record_name.is_some_and(|n| n.eq_ignore_ascii_case(name))
        || !cargo::crate_version(version)
        || !hex(checksum, 64)
    {
        return Err("registro de índice Cargo inválido".into());
    }
    Ok(version.to_owned())
}

pub(super) fn parse_cache(bytes: &[u8], name: &str) -> R<BTreeMap<String, Value>> {
    let rest = bytes
        .strip_prefix(&[3, 2, 0, 0, 0])
        .ok_or("versão de cache Cargo não suportada")?;
    let body = rest
        .strip_suffix(&[0])
        .ok_or("cache Cargo sem terminador")?;
    let mut fields = body.split(|b| *b == 0);
    let etag = fields.next().ok_or("cache Cargo sem identificador")?;
    if etag.is_empty() || std::str::from_utf8(etag).is_err() {
        return Err("identificador de cache Cargo inválido".into());
    }
    let mut versions = BTreeMap::new();
    while let Some(version) = fields.next() {
        let version = std::str::from_utf8(version)?;
        if !cargo::crate_version(version) || versions.len() >= MAX_ENTRIES {
            return Err("versão de índice Cargo inválida".into());
        }
        let record = fields.next().ok_or("registro de índice Cargo incompleto")?;
        let value: Value = serde_json::from_slice(record)?;
        if record_version(&value, name)? != version
            || versions.insert(version.to_owned(), value).is_some()
        {
            return Err("registro de índice Cargo inválido ou duplicado".into());
        }
    }
    if versions.is_empty() {
        return Err("cache Cargo sem versões".into());
    }
    Ok(versions)
}

pub(super) fn verify(root: &Path, reference: &Path) -> R<(Value, bool)> {
    let bytes = read_manifest(reference)?;
    let (packages, local) = cargo::lock_packages(&bytes)?;
    directory(root)?;
    let lock_matches = read_manifest(&root.join("Cargo.lock"))? == bytes;
    let mut index = PathBuf::new();
    for part in INDEX {
        index.push(part);
    }
    let config_matches = match read_optional(root, &index.join("config.json"))? {
        Some(config) => {
            let value: Value = serde_json::from_slice(&config)?;
            value == json!({"dl": "https://static.crates.io/crates", "api": "https://crates.io"})
        }
        None => false,
    };
    let mut wanted: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for package in packages.values() {
        wanted
            .entry(package.name.to_ascii_lowercase())
            .or_default()
            .insert(package.version.clone(), package.checksum.clone());
    }
    let mut missing_files = 0;
    let mut missing_versions = 0;
    let mut changed = 0;
    for (name, expected) in &wanted {
        let path = index.join(".cache").join(index_key(name));
        let Some(data) = read_optional(root, &path)? else {
            missing_files += 1;
            continue;
        };
        let records = parse_cache(&data, name)?;
        for (version, checksum) in expected {
            match records.get(version) {
                None => missing_versions += 1,
                Some(actual) if actual.get("cksum").and_then(Value::as_str) != Some(checksum) => {
                    changed += 1
                }
                Some(_) => {}
            }
        }
    }
    let matches = lock_matches
        && config_matches
        && missing_files == 0
        && missing_versions == 0
        && changed == 0;
    Ok((
        json!({
            "schema": 1, "kind": "p35-cargo-index-verification",
            "matches": matches, "lock_matches": lock_matches, "config_matches": config_matches,
            "registry_packages": packages.len(), "local_packages": local,
            "index_files": wanted.len(), "missing_files": missing_files,
            "missing_versions": missing_versions, "changed": changed,
            "reference_sha256": format!("{:x}", Sha256::digest(&bytes)),
            "lab_acceptance": "not_assessed"
        }),
        matches,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(name: &str, version: &str, hash: &str) -> Vec<u8> {
        let mut data = vec![3, 2, 0, 0, 0];
        data.extend_from_slice(b"etag: test\0");
        data.extend_from_slice(version.as_bytes());
        data.push(0);
        data.extend_from_slice(
            json!({"name": name, "vers": version, "cksum": hash})
                .to_string()
                .as_bytes(),
        );
        data.push(0);
        data
    }

    #[test]
    fn index_paths_follow_crates_io_layout() {
        for (name, path) in [
            ("A", "1/a"),
            ("AB", "2/ab"),
            ("ABC", "3/a/abc"),
            ("Cargo", "ca/rg/cargo"),
        ] {
            assert_eq!(index_key(name), Path::new(path));
        }
    }

    #[test]
    fn validates_cache_structure_and_record_identity() {
        let hash = "0".repeat(64);
        let data = cache("Example", "1.2.3+build", &hash);
        assert_eq!(
            parse_cache(&data, "example").unwrap()["1.2.3+build"]["cksum"],
            hash
        );
        assert!(parse_cache(&data, "other").is_err());
        assert!(parse_cache(&data[..data.len() - 1], "example").is_err());
        let mut bad_header = data.clone();
        bad_header[0] = 2;
        assert!(parse_cache(&bad_header, "example").is_err());
        let mut duplicate = data.clone();
        duplicate.extend_from_slice(&data[5 + b"etag: test\0".len()..]);
        assert!(parse_cache(&duplicate, "example").is_err());
        assert!(parse_cache(&cache("example", "1.0.0", "bad"), "example").is_err());
    }
}
