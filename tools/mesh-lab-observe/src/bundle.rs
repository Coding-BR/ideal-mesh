use super::R;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, Metadata},
    io::Read,
    path::Path,
};

mod cargo;
mod index;
mod index_source;
mod native;
mod preflight;

const MAX_ENTRIES: usize = 100_000;
const MAX_DEPTH: usize = 48;
const MAX_MANIFEST_BYTES: u64 = 32 * 1024 * 1024;
type Records = BTreeMap<String, (String, u64)>;

pub(super) fn plain(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !meta.file_type().is_symlink()
}

fn directory(path: &Path) -> R<()> {
    let meta = fs::symlink_metadata(path)?;
    if !plain(&meta) || !meta.is_dir() {
        return Err("diretório inválido ou com link".into());
    }
    Ok(())
}

fn component(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.ends_with('.')
        && !reserved
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+' | b'@'))
}

pub(super) fn relative_path(path: &str) -> bool {
    !path.is_empty() && path.split('/').all(component)
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

pub(super) fn hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(super) fn profile(candidate: &str, commit: &str, target: &str, toolchain: &str) -> R<Value> {
    if !token(candidate) || !hex(commit, 40) || !token(target) || !token(toolchain) {
        return Err("perfil inválido, informe candidato, commit completo, alvo e toolchain".into());
    }
    Ok(json!({"candidate": candidate, "commit": commit, "target": target, "toolchain": toolchain}))
}

pub(super) fn digest(mut input: impl Read) -> R<(String, u64)> {
    let mut sha = Sha256::new();
    let mut size = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        size = size.checked_add(n as u64).ok_or("arquivo grande demais")?;
        sha.update(&buffer[..n]);
    }
    Ok((format!("{:x}", sha.finalize()), size))
}

fn walk(
    root: &Path,
    prefix: &str,
    depth: usize,
    seen: &mut BTreeSet<String>,
    files: &mut Records,
) -> R<()> {
    if depth > MAX_DEPTH {
        return Err("profundidade máxima excedida".into());
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "nome de arquivo inválido")?;
        if !component(&name) {
            return Err("componente de caminho inválido".into());
        }
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if seen.len() >= MAX_ENTRIES || !seen.insert(relative.to_ascii_lowercase()) {
            return Err("entradas demais ou caminhos ambíguos".into());
        }
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if !plain(&meta) {
            return Err("links e pontos de reanálise não são permitidos".into());
        }
        if meta.is_dir() {
            walk(&path, &relative, depth + 1, seen, files)?;
        } else if meta.is_file() {
            let (hash, size) = digest(File::open(&path)?)?;
            if size != meta.len() {
                return Err("arquivo mudou durante a leitura".into());
            }
            files.insert(relative, (hash, size));
        } else {
            return Err("entrada não é arquivo regular ou diretório".into());
        }
    }
    Ok(())
}

fn collect(root: &Path) -> R<Records> {
    let meta = fs::symlink_metadata(root)?;
    if !plain(&meta) || !meta.is_dir() {
        return Err("raiz deve ser diretório sem links".into());
    }
    let mut files = Records::new();
    walk(root, "", 0, &mut BTreeSet::new(), &mut files)?;
    Ok(files)
}

fn inventory(profile: &Value, files: &Records) -> Value {
    let entries = files
        .iter()
        .map(|(path, (hash, size))| json!({"path": path, "sha256": hash, "size": size}))
        .collect::<Vec<_>>();
    json!({"schema": 1, "kind": "p35-media-inventory", "profile": profile, "files": entries})
}

fn parse_inventory(bytes: &[u8]) -> R<(Value, Records)> {
    let doc: Value = serde_json::from_slice(bytes)?;
    if doc["schema"] != 1 || doc["kind"] != "p35-media-inventory" {
        return Err("schema de inventário inválido".into());
    }
    let p = &doc["profile"];
    let field = |name: &str| p[name].as_str().ok_or("perfil ausente");
    let checked = profile(
        field("candidate")?,
        field("commit")?,
        field("target")?,
        field("toolchain")?,
    )?;
    if &checked != p {
        return Err("perfil inválido".into());
    }
    let entries = doc["files"]
        .as_array()
        .ok_or("lista de arquivos inválida")?;
    if entries.is_empty() || entries.len() > MAX_ENTRIES {
        return Err("quantidade de arquivos inválida".into());
    }
    let mut files = Records::new();
    let mut seen = BTreeSet::new();
    for entry in entries {
        let path = entry["path"].as_str().ok_or("caminho ausente")?;
        let hash = entry["sha256"].as_str().ok_or("hash ausente")?;
        let size = entry["size"].as_u64().ok_or("tamanho inválido")?;
        if !relative_path(path) || !hex(hash, 64) || !seen.insert(path.to_ascii_lowercase()) {
            return Err("caminho ou hash inválido ou duplicado".into());
        }
        files.insert(path.to_owned(), (hash.to_owned(), size));
    }
    Ok((checked, files))
}

pub(super) fn read_manifest(path: &Path) -> R<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    if !plain(&meta) || !meta.is_file() || meta.len() > MAX_MANIFEST_BYTES {
        return Err("manifesto inválido ou grande demais".into());
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err("manifesto grande demais".into());
    }
    Ok(bytes)
}

fn verify(root: &Path, manifest: &Path, expected: &Value) -> R<(Value, bool)> {
    let bytes = read_manifest(manifest)?;
    verify_contents(root, &bytes, expected)
}

fn verify_contents(root: &Path, bytes: &[u8], expected: &Value) -> R<(Value, bool)> {
    let (declared, records) = parse_inventory(bytes)?;
    let actual = collect(root)?;
    let missing = records
        .keys()
        .filter(|path| !actual.contains_key(*path))
        .count();
    let unexpected = actual
        .keys()
        .filter(|path| !records.contains_key(*path))
        .count();
    let changed = records
        .iter()
        .filter(|(path, record)| actual.get(*path).is_some_and(|other| other != *record))
        .count();
    let profile_matches = &declared == expected;
    let matches = profile_matches && missing == 0 && unexpected == 0 && changed == 0;
    Ok((
        json!({
            "schema": 1, "kind": "p35-media-verification", "matches": matches,
            "profile_matches": profile_matches, "missing": missing, "unexpected": unexpected,
            "changed": changed, "manifest_sha256": format!("{:x}", Sha256::digest(bytes)),
            "lab_acceptance": "not_assessed"
        }),
        matches,
    ))
}

fn verify_pinned(
    root: &Path,
    manifest: &Path,
    expected: &Value,
    expected_hash: &str,
) -> R<(Value, bool)> {
    if !hex(expected_hash, 64) {
        return Err("SHA-256 esperado deve ter 64 dígitos hexadecimais minúsculos".into());
    }
    let bytes = read_manifest(manifest)?;
    let actual_hash = format!("{:x}", Sha256::digest(&bytes));
    if actual_hash != expected_hash {
        return Ok((
            json!({
                "schema": 1, "kind": "p35-media-verification", "matches": false,
                "manifest_hash_matches": false, "manifest_sha256": actual_hash,
                "media_checked": false, "lab_acceptance": "not_assessed"
            }),
            false,
        ));
    }
    let (mut report, matches) = verify_contents(root, &bytes, expected)?;
    report["manifest_hash_matches"] = json!(true);
    report["media_checked"] = json!(true);
    Ok((report, matches))
}

pub(super) fn run(args: &[String]) -> R<(Value, bool)> {
    match args {
        [mode, root, candidate, commit, target, toolchain] if mode == "inventory" => {
            let profile = profile(candidate, commit, target, toolchain)?;
            let files = collect(Path::new(root))?;
            if files.is_empty() {
                return Err("mídia sem arquivos".into());
            }
            let doc = inventory(&profile, &files);
            if serde_json::to_vec_pretty(&doc)?.len() as u64 > MAX_MANIFEST_BYTES {
                return Err("inventário excede o tamanho máximo".into());
            }
            Ok((doc, true))
        }
        [mode, root, manifest, candidate, commit, target, toolchain] if mode == "verify" => {
            let expected = profile(candidate, commit, target, toolchain)?;
            verify(Path::new(root), Path::new(manifest), &expected)
        }
        [mode, root, manifest, hash, candidate, commit, target, toolchain]
            if mode == "verify-pinned" =>
        {
            let expected = profile(candidate, commit, target, toolchain)?;
            verify_pinned(Path::new(root), Path::new(manifest), &expected, hash)
        }
        [mode, root, manifest] if mode == "native-verify" => {
            native::verify(Path::new(root), Path::new(manifest))
        }
        [mode, root, lock] if mode == "cargo-verify" => {
            cargo::verify(Path::new(root), Path::new(lock))
        }
        [mode, root, lock] if mode == "index-verify" => {
            index::verify(Path::new(root), Path::new(lock))
        }
        [mode, root, lock, source] if mode == "index-compare" => {
            index_source::verify(Path::new(root), Path::new(lock), Path::new(source))
        }
        [mode, root, inventory, pin, candidate, commit, target, toolchain, native, lock, source, source_pin]
            if mode == "preflight" =>
        {
            preflight::verify(preflight::Request {
                root: Path::new(root),
                inventory: Path::new(inventory),
                inventory_pin: pin,
                profile: &profile(candidate, commit, target, toolchain)?,
                native_manifest: Path::new(native),
                lock: Path::new(lock),
                source: Path::new(source),
                source_pin,
            })
        }
        _ => Err("uso: bundle inventory ROOT CANDIDATE COMMIT TARGET TOOLCHAIN | bundle verify ROOT MANIFEST CANDIDATE COMMIT TARGET TOOLCHAIN | bundle verify-pinned ROOT MANIFEST SHA256 CANDIDATE COMMIT TARGET TOOLCHAIN | bundle native-verify ROOT MANIFEST | bundle cargo-verify ROOT LOCK | bundle index-verify ROOT LOCK | bundle index-compare ROOT LOCK SOURCE | bundle preflight ROOT INVENTORY SHA256 CANDIDATE COMMIT TARGET TOOLCHAIN NATIVE LOCK SOURCE SOURCE_SHA256".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    struct Fixture(std::path::PathBuf);

    impl Fixture {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir()
                .join(format!("mesh-media-test-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            fs::create_dir(root.join("media")).unwrap();
            fs::create_dir(root.join("media/cache")).unwrap();
            fs::write(root.join("media/source.tar"), b"source").unwrap();
            fs::write(root.join("media/cache/dep.crate"), b"dependency").unwrap();
            Self(root)
        }

        fn profile(&self) -> Value {
            profile("fips", COMMIT, "x86_64-unknown-linux-gnu", "1.94.1").unwrap()
        }

        fn save_inventory(&self) -> Value {
            let doc = inventory(&self.profile(), &collect(&self.0.join("media")).unwrap());
            fs::write(
                self.0.join("inventory.json"),
                serde_json::to_vec_pretty(&doc).unwrap(),
            )
            .unwrap();
            doc
        }

        fn verify(&self, expected: &Value) -> (Value, bool) {
            verify(
                &self.0.join("media"),
                &self.0.join("inventory.json"),
                expected,
            )
            .unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn verifies_complete_media_and_detects_changes() {
        let f = Fixture::new();
        f.save_inventory();
        assert!(f.verify(&f.profile()).1);
        fs::write(f.0.join("media/source.tar"), b"modified").unwrap();
        fs::remove_file(f.0.join("media/cache/dep.crate")).unwrap();
        fs::write(f.0.join("media/extra"), b"extra").unwrap();
        let (report, matches) = f.verify(&f.profile());
        assert!(!matches);
        assert_eq!(report["changed"], 1);
        assert_eq!(report["missing"], 1);
        assert_eq!(report["unexpected"], 1);
        assert_eq!(report["lab_acceptance"], "not_assessed");
    }

    #[test]
    fn checks_inventory_hash_before_reading_media() {
        let f = Fixture::new();
        f.save_inventory();
        let manifest = f.0.join("inventory.json");
        let hash = format!("{:x}", Sha256::digest(fs::read(&manifest).unwrap()));
        let (report, matches) =
            verify_pinned(&f.0.join("media"), &manifest, &f.profile(), &hash).unwrap();
        assert!(matches);
        assert_eq!(report["manifest_hash_matches"], true);
        assert_eq!(report["media_checked"], true);

        let (report, matches) = verify_pinned(
            &f.0.join("missing-media"),
            &manifest,
            &f.profile(),
            &"0".repeat(64),
        )
        .unwrap();
        assert!(!matches);
        assert_eq!(report["manifest_hash_matches"], false);
        assert_eq!(report["media_checked"], false);
        assert!(verify_pinned(&f.0.join("media"), &manifest, &f.profile(), "invalid").is_err());
    }

    #[test]
    fn rejects_wrong_profile_and_reports_empty_media() {
        let f = Fixture::new();
        f.save_inventory();
        let expected = profile("freenet", COMMIT, "x86_64-unknown-linux-gnu", "1.94.1").unwrap();
        let (report, matches) = f.verify(&expected);
        assert!(!matches);
        assert_eq!(report["profile_matches"], false);
        fs::remove_file(f.0.join("media/source.tar")).unwrap();
        fs::remove_file(f.0.join("media/cache/dep.crate")).unwrap();
        let (report, matches) = f.verify(&f.profile());
        assert!(!matches);
        assert_eq!(report["missing"], 2);
    }

    #[test]
    fn rejects_unsafe_or_duplicate_manifest_paths() {
        let f = Fixture::new();
        let doc = f.save_inventory();
        for path in [
            "../outside",
            "/absolute",
            "a\\b",
            "CON.txt",
            "a//b",
            "a/../b",
            "cache/dep.crate",
        ] {
            let mut bad = doc.clone();
            let mut entry = bad["files"][0].clone();
            entry["path"] = json!(path);
            bad["files"].as_array_mut().unwrap().push(entry);
            assert!(
                parse_inventory(&serde_json::to_vec(&bad).unwrap()).is_err(),
                "{path}"
            );
        }
        assert!(profile("fips", "short", "linux", "1.94.1").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_links_in_media() {
        let f = Fixture::new();
        std::os::unix::fs::symlink(f.0.join("inventory.json"), f.0.join("media/link")).unwrap();
        assert!(collect(&f.0.join("media")).is_err());
    }
}
