use super::{MAX_ENTRIES, digest, directory, hex, plain, read_manifest};
use crate::R;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    path::Path,
};

const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";
const CACHE: [&str; 4] = [
    "cargo-home",
    "registry",
    "cache",
    "index.crates.io-1949cf8c6b5b557f",
];

fn crate_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 200
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}

pub(super) fn crate_version(value: &str) -> bool {
    value.len() <= 200
        && value.as_bytes().first().is_some_and(u8::is_ascii_digit)
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b))
}

pub(super) struct Package {
    pub(super) name: String,
    pub(super) version: String,
    pub(super) checksum: String,
}

pub(super) fn lock_packages(bytes: &[u8]) -> R<(BTreeMap<String, Package>, usize)> {
    let text = std::str::from_utf8(bytes)?;
    let lock: toml::Value = toml::from_str(text)?;
    if !matches!(
        lock.get("version").and_then(toml::Value::as_integer),
        Some(3 | 4)
    ) {
        return Err("versão de Cargo.lock não suportada".into());
    }
    let packages = lock
        .get("package")
        .and_then(toml::Value::as_array)
        .ok_or("lista de pacotes Cargo inválida")?;
    if packages.is_empty() || packages.len() > MAX_ENTRIES {
        return Err("quantidade de pacotes Cargo inválida".into());
    }
    let mut files = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut local = 0;
    for package in packages {
        let name = package
            .get("name")
            .and_then(toml::Value::as_str)
            .ok_or("nome Cargo inválido")?;
        let version = package
            .get("version")
            .and_then(toml::Value::as_str)
            .ok_or("versão Cargo inválida")?;
        if !crate_name(name) || !crate_version(version) {
            return Err("nome ou versão Cargo inválido".into());
        }
        match package.get("source") {
            None => {
                if package.get("checksum").is_some() {
                    return Err("pacote local com checksum inesperado".into());
                }
                local += 1;
            }
            Some(source) if source.as_str() == Some(CRATES_IO) => {
                let hash = package
                    .get("checksum")
                    .and_then(toml::Value::as_str)
                    .ok_or("checksum Cargo ausente")?;
                let file = format!("{name}-{version}.crate");
                if !hex(hash, 64) || !seen.insert(file.to_ascii_lowercase()) {
                    return Err("checksum ou arquivo Cargo inválido ou duplicado".into());
                }
                files.insert(
                    file,
                    Package {
                        name: name.to_owned(),
                        version: version.to_owned(),
                        checksum: hash.to_owned(),
                    },
                );
            }
            Some(_) => return Err("origem Cargo não suportada".into()),
        }
    }
    if files.is_empty() {
        return Err("lock sem pacotes crates.io".into());
    }
    Ok((files, local))
}

pub(super) fn verify(root: &Path, reference: &Path) -> R<(Value, bool)> {
    let bytes = read_manifest(reference)?;
    let (files, local) = lock_packages(&bytes)?;
    directory(root)?;
    let staged_lock = read_manifest(&root.join("Cargo.lock"))?;
    let lock_matches = staged_lock == bytes;
    let mut cache = root.to_path_buf();
    for part in CACHE {
        cache.push(part);
        directory(&cache)?;
    }
    let mut seen = BTreeSet::new();
    let mut folded = BTreeSet::new();
    let mut unexpected = 0;
    let mut changed = 0;
    for entry in fs::read_dir(cache)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "nome de arquivo Cargo inválido")?;
        if folded.len() >= MAX_ENTRIES || !folded.insert(name.to_ascii_lowercase()) {
            return Err("entradas Cargo demais ou ambíguas".into());
        }
        seen.insert(name.clone());
        let meta = fs::symlink_metadata(entry.path())?;
        if !plain(&meta) || !meta.is_file() {
            return Err("archive Cargo deve ser arquivo regular sem links".into());
        }
        let Some(package) = files.get(&name) else {
            unexpected += 1;
            continue;
        };
        let (actual_hash, size) = digest(File::open(entry.path())?)?;
        if actual_hash != package.checksum || size != meta.len() {
            changed += 1;
        }
    }
    let missing = files.keys().filter(|name| !seen.contains(*name)).count();
    let matches = lock_matches && missing == 0 && unexpected == 0 && changed == 0;
    Ok((
        json!({
            "schema": 1, "kind": "p35-cargo-cache-verification",
            "matches": matches, "lock_matches": lock_matches,
            "registry_packages": files.len(), "local_packages": local,
            "missing": missing, "unexpected": unexpected, "changed": changed,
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
            let dir = std::env::temp_dir()
                .join(format!("mesh-cargo-test-{}-{nonce}", std::process::id()));
            fs::create_dir(&dir).unwrap();
            let root = dir.join("media");
            let mut cache = root.clone();
            for part in CACHE {
                cache.push(part);
            }
            fs::create_dir_all(&cache).unwrap();
            let hash = format!("{:x}", Sha256::digest(b"archive"));
            let lock = format!(
                "version = 4\n[[package]]\nname = \"local\"\nversion = \"1.0.0\"\n\
                 [[package]]\nname = \"example\"\nversion = \"1.2.3+build\"\n\
                 source = \"{CRATES_IO}\"\nchecksum = \"{hash}\"\n"
            );
            fs::write(dir.join("reference.lock"), &lock).unwrap();
            fs::write(root.join("Cargo.lock"), lock).unwrap();
            fs::write(cache.join("example-1.2.3+build.crate"), b"archive").unwrap();
            Self(dir)
        }

        fn cache(&self) -> std::path::PathBuf {
            let mut path = self.0.join("media");
            for part in CACHE {
                path.push(part);
            }
            path
        }

        fn verify(&self) -> R<(Value, bool)> {
            verify(&self.0.join("media"), &self.0.join("reference.lock"))
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn verifies_lock_and_all_registry_archives() {
        let f = Fixture::new();
        let (report, matches) = f.verify().unwrap();
        assert!(matches);
        assert_eq!(report["registry_packages"], 1);
        assert_eq!(report["local_packages"], 1);
        assert_eq!(report["lab_acceptance"], "not_assessed");
    }

    #[test]
    fn detects_changed_missing_extra_and_lock() {
        let f = Fixture::new();
        let archive = f.cache().join("example-1.2.3+build.crate");
        fs::write(&archive, b"changed").unwrap();
        fs::write(f.cache().join("extra.crate"), b"extra").unwrap();
        fs::write(f.0.join("media/Cargo.lock"), b"changed").unwrap();
        let (report, matches) = f.verify().unwrap();
        assert!(!matches);
        assert_eq!(report["changed"], 1);
        assert_eq!(report["unexpected"], 1);
        assert_eq!(report["lock_matches"], false);
        fs::remove_file(archive).unwrap();
        assert_eq!(f.verify().unwrap().0["missing"], 1);
    }

    #[test]
    fn rejects_unsupported_sources_and_unsafe_names() {
        let hash = "0".repeat(64);
        for source in [
            "git+https://example.org/repo",
            "registry+https://example.org/index",
        ] {
            let lock = format!(
                "version = 4\n[[package]]\nname = \"example\"\nversion = \"1.0.0\"\n\
                 source = \"{source}\"\nchecksum = \"{hash}\"\n"
            );
            assert!(lock_packages(lock.as_bytes()).is_err());
        }
        let lock = format!(
            "version = 4\n[[package]]\nname = \"../example\"\nversion = \"1.0.0\"\n\
             source = \"{CRATES_IO}\"\nchecksum = \"{hash}\"\n"
        );
        assert!(lock_packages(lock.as_bytes()).is_err());
    }

    #[test]
    fn rejects_duplicate_and_missing_checksums() {
        let hash = "0".repeat(64);
        let package = format!(
            "[[package]]\nname = \"example\"\nversion = \"1.0.0\"\n\
             source = \"{CRATES_IO}\"\nchecksum = \"{hash}\"\n"
        );
        assert!(lock_packages(format!("version = 4\n{package}{package}").as_bytes()).is_err());
        let missing = format!(
            "version = 4\n[[package]]\nname = \"example\"\nversion = \"1.0.0\"\nsource = \"{CRATES_IO}\"\n"
        );
        assert!(lock_packages(missing.as_bytes()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinks_in_cache() {
        let f = Fixture::new();
        std::os::unix::fs::symlink(f.0.join("reference.lock"), f.cache().join("link.crate"))
            .unwrap();
        assert!(f.verify().is_err());
    }
}
