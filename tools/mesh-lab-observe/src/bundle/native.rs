use super::{MAX_ENTRIES, digest, hex, plain, read_manifest, token};
use crate::R;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    path::Path,
};

fn directory(path: &Path) -> R<()> {
    let meta = fs::symlink_metadata(path)?;
    if !plain(&meta) || !meta.is_dir() {
        return Err("diretório inválido ou com link".into());
    }
    Ok(())
}

fn package_name(value: &str) -> bool {
    value.len() <= 200
        && value
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"+.-".contains(&b))
}

fn package_version(value: &str) -> bool {
    value.len() <= 200
        && value.as_bytes().first().is_some_and(u8::is_ascii_digit)
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+:~_-".contains(&b))
}

fn archive_path(value: &str) -> bool {
    value.starts_with("pool/")
        && value.ends_with(".deb")
        && value.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".+_~-".contains(&b))
        })
}

fn packages(doc: &Value) -> R<BTreeMap<String, u64>> {
    if doc["schema"] != 1 {
        return Err("schema de pacotes nativos inválido".into());
    }
    let entries = doc["packages"]
        .as_array()
        .ok_or("lista de pacotes nativos inválida")?;
    if entries.is_empty() || entries.len() > MAX_ENTRIES {
        return Err("quantidade de pacotes nativos inválida".into());
    }
    let mut names = BTreeSet::new();
    let mut paths = BTreeSet::new();
    let mut files = BTreeMap::new();
    for entry in entries {
        let field = |name: &str| entry[name].as_str().ok_or("campo de pacote ausente");
        let name = field("name")?;
        let version = field("version")?;
        let architecture = field("architecture")?;
        let filename = field("filename")?;
        let hash = field("sha256")?;
        let index = field("index")?;
        let size = entry["bytes"].as_u64().ok_or("tamanho inválido")?;
        if !package_name(name)
            || !package_version(version)
            || !matches!(architecture, "amd64" | "all")
            || !archive_path(filename)
            || !hex(hash, 64)
            || !token(index)
            || size == 0
            || !names.insert(name)
            || !paths.insert(filename)
            || files.insert(format!("{hash}.deb"), size).is_some()
        {
            return Err("registro de pacote nativo inválido ou duplicado".into());
        }
    }
    Ok(files)
}

pub(super) fn verify(root: &Path, reference: &Path) -> R<(Value, bool)> {
    let bytes = read_manifest(reference)?;
    let expected: Value = serde_json::from_slice(&bytes)?;
    let files = packages(&expected)?;
    directory(root)?;
    let native = root.join("native");
    directory(&native)?;
    let staged: Value = serde_json::from_slice(&read_manifest(&native.join("manifest.json"))?)?;
    let manifest_matches = staged == expected;
    let deb = native.join("deb");
    directory(&deb)?;
    let mut seen = BTreeSet::new();
    let mut unexpected = 0;
    let mut changed = 0;
    for entry in fs::read_dir(deb)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "nome de arquivo inválido")?;
        if seen.len() >= MAX_ENTRIES || !seen.insert(name.clone()) {
            return Err("entradas nativas demais ou duplicadas".into());
        }
        let meta = fs::symlink_metadata(entry.path())?;
        if !plain(&meta) || !meta.is_file() {
            return Err("pacote deve ser arquivo regular sem links".into());
        }
        let Some(size) = files.get(&name) else {
            unexpected += 1;
            continue;
        };
        let expected_hash = name.strip_suffix(".deb").ok_or("nome inválido")?;
        if meta.len() != *size {
            changed += 1;
            continue;
        }
        let (actual_hash, actual_size) = digest(File::open(entry.path())?)?;
        if actual_size != *size || actual_hash != expected_hash {
            changed += 1;
        }
    }
    let missing = files.keys().filter(|name| !seen.contains(*name)).count();
    let matches = manifest_matches && missing == 0 && unexpected == 0 && changed == 0;
    Ok((
        json!({
            "schema": 1,
            "kind": "p35-native-package-verification",
            "matches": matches,
            "manifest_matches": manifest_matches,
            "expected_packages": files.len(),
            "missing": missing,
            "unexpected": unexpected,
            "changed": changed,
            "reference_sha256": format!("{:x}", Sha256::digest(&bytes)),
            "lab_acceptance": "not_assessed"
        }),
        matches,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture(std::path::PathBuf);

    impl Fixture {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir()
                .join(format!("mesh-native-test-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            fs::create_dir_all(root.join("media/native/deb")).unwrap();
            let hash = format!("{:x}", Sha256::digest(b"package"));
            let manifest = json!({"schema": 1, "packages": [{
                "name": "example", "version": "1.0~test", "architecture": "amd64",
                "filename": "pool/main/e/example/example_1.0~test_amd64.deb",
                "sha256": hash, "bytes": 7, "index": "noble-main-Packages"
            }]});
            fs::write(
                root.join("reference.json"),
                serde_json::to_vec(&manifest).unwrap(),
            )
            .unwrap();
            fs::write(
                root.join("media/native/manifest.json"),
                serde_json::to_vec_pretty(&manifest).unwrap(),
            )
            .unwrap();
            fs::write(
                root.join(format!("media/native/deb/{hash}.deb")),
                b"package",
            )
            .unwrap();
            Self(root)
        }

        fn verify(&self) -> R<(Value, bool)> {
            verify(&self.0.join("media"), &self.0.join("reference.json"))
        }

        fn package(&self) -> std::path::PathBuf {
            fs::read_dir(self.0.join("media/native/deb"))
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn verifies_packages_and_semantically_equal_manifest() {
        let f = Fixture::new();
        let (report, matches) = f.verify().unwrap();
        assert!(matches);
        assert_eq!(report["expected_packages"], 1);
        assert_eq!(report["lab_acceptance"], "not_assessed");
    }

    #[test]
    fn detects_changed_missing_and_extra_packages() {
        let f = Fixture::new();
        let package = f.package();
        fs::write(&package, b"changed").unwrap();
        fs::write(f.0.join("media/native/deb/extra.deb"), b"extra").unwrap();
        let (report, matches) = f.verify().unwrap();
        assert!(!matches);
        assert_eq!(report["changed"], 1);
        assert_eq!(report["unexpected"], 1);
        fs::remove_file(package).unwrap();
        assert_eq!(f.verify().unwrap().0["missing"], 1);
    }

    #[test]
    fn detects_changed_embedded_manifest() {
        let f = Fixture::new();
        fs::write(f.0.join("media/native/manifest.json"), b"{}").unwrap();
        let (report, matches) = f.verify().unwrap();
        assert!(!matches);
        assert_eq!(report["manifest_matches"], false);
    }

    #[test]
    fn rejects_unsafe_or_duplicate_reference_records() {
        let f = Fixture::new();
        let bytes = fs::read(f.0.join("reference.json")).unwrap();
        let mut doc: Value = serde_json::from_slice(&bytes).unwrap();
        let duplicate = doc["packages"][0].clone();
        doc["packages"].as_array_mut().unwrap().push(duplicate);
        assert!(packages(&doc).is_err());
        let mut doc: Value = serde_json::from_slice(&bytes).unwrap();
        doc["packages"][0]["filename"] = json!("pool/../outside.deb");
        assert!(packages(&doc).is_err());
        doc["packages"][0]["filename"] = json!("pool/main/e/example.deb");
        doc["packages"][0]["sha256"] = json!("../outside");
        assert!(packages(&doc).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinks_in_package_directory() {
        let f = Fixture::new();
        std::os::unix::fs::symlink(
            f.0.join("reference.json"),
            f.0.join("media/native/deb/link.deb"),
        )
        .unwrap();
        assert!(f.verify().is_err());
    }
}
