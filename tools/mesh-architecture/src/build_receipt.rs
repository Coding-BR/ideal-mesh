use super::{R, git, require, s};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn digest_reader(mut reader: impl Read) -> R<(String, u64)> {
    let mut digest = Sha256::new();
    let mut size = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
        size = size
            .checked_add(count as u64)
            .ok_or("arquivo grande demais")?;
    }
    Ok((format!("{:x}", digest.finalize()), size))
}

fn file_record(path: &Path) -> R<Value> {
    require(
        fs::symlink_metadata(path)?.file_type().is_file(),
        "esperado arquivo regular",
    )?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("nome de arquivo inválido")?;
    let (sha256, size) = digest_reader(File::open(path)?)?;
    require(size > 0, "arquivo vazio")?;
    Ok(json!({"name": name, "sha256": sha256, "size": size}))
}

fn artifact_paths(args: &[String]) -> R<BTreeMap<String, PathBuf>> {
    require(
        !args.is_empty() && args.len() % 2 == 0,
        "informe --artifact FILE ao menos uma vez",
    )?;
    let mut paths = BTreeMap::new();
    for pair in args.chunks_exact(2) {
        require(pair[0] == "--artifact", "opção de recibo desconhecida")?;
        let path = PathBuf::from(&pair[1]);
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("nome de artefato inválido")?
            .to_owned();
        require(
            paths.insert(name, path).is_none(),
            "nomes de artefatos duplicados",
        )?;
    }
    Ok(paths)
}

fn source_archive_hash(root: &Path, commit: &str) -> R<String> {
    let mut child = Command::new("git")
        .current_dir(root)
        .args(["-c", "tar.umask=0000", "archive", "--format=tar", commit])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let result = digest_reader(child.stdout.take().ok_or("stdout do git archive ausente")?);
    let status = child.wait()?;
    require(status.success(), "git archive falhou")?;
    Ok(result?.0)
}

pub(super) fn run(
    root: &Path,
    snapshot: &Value,
    target: &str,
    report: &Path,
    args: &[String],
) -> R<Value> {
    require(
        !target.trim().is_empty() && !target.chars().any(char::is_control),
        "alvo inválido",
    )?;
    let paths = artifact_paths(args)?;
    require(
        git(root, &["status", "--porcelain", "--untracked-files=all"])?.is_empty(),
        "árvore Git deve estar limpa",
    )?;
    let commit = git(root, &["rev-parse", "HEAD"])?;
    let version = s(snapshot, "version")?;
    let snapshot_ref = format!("{commit}:architecture/snapshots/v{version}.json");
    let blob = Command::new("git")
        .current_dir(root)
        .args(["show", &snapshot_ref])
        .output()?;
    require(blob.status.success(), "snapshot ausente no commit")?;
    let committed: Value = serde_json::from_slice(&blob.stdout)?;
    require(&committed == snapshot, "snapshot local diverge do commit")?;
    let snapshot_hash = format!("{:x}", Sha256::digest(&blob.stdout));
    let source_hash = source_archive_hash(root, &commit)?;
    let test_report = file_record(report)?;
    let artifacts = paths
        .values()
        .map(|path| file_record(path))
        .collect::<R<Vec<_>>>()?;
    let rustc = Command::new("rustc")
        .current_dir(root)
        .arg("-vV")
        .output()?;
    require(rustc.status.success(), "rustc -vV falhou")?;
    let rustc = String::from_utf8(rustc.stdout)?.trim().to_owned();
    require(
        git(root, &["rev-parse", "HEAD"])? == commit,
        "HEAD mudou durante o recibo",
    )?;
    require(
        git(root, &["status", "--porcelain", "--untracked-files=all"])?.is_empty(),
        "árvore Git mudou durante o recibo",
    )?;
    Ok(json!({
        "schema": 1,
        "kind": "build-receipt",
        "commit": commit,
        "source_archive_format": "git archive --format=tar (tar.umask=0000)",
        "source_archive_sha256": source_hash,
        "snapshot": version,
        "snapshot_sha256": snapshot_hash,
        "target": target,
        "receipt_tool": concat!("mesh-architecture/", env!("CARGO_PKG_VERSION")),
        "receipt_environment_rustc": rustc,
        "test_report": test_report,
        "artifacts": artifacts,
        "status": "recibo local não assinado; hashes identificam entradas fornecidas"
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_bytes_and_size() {
        let (hash, size) = digest_reader(&b"abc"[..]).unwrap();
        assert_eq!(
            hash,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(size, 3);
    }

    #[test]
    fn requires_unique_named_artifacts() {
        let args = |values: &[&str]| {
            values
                .iter()
                .map(|value| (*value).to_owned())
                .collect::<Vec<_>>()
        };
        assert!(artifact_paths(&[]).is_err());
        assert!(artifact_paths(&args(&["--artifact"])).is_err());
        assert!(artifact_paths(&args(&["--unknown", "a"])).is_err());
        assert!(artifact_paths(&args(&["--artifact", "a/bin", "--artifact", "b/bin"])).is_err());
        assert_eq!(
            artifact_paths(&args(&["--artifact", "a", "--artifact", "b"]))
                .unwrap()
                .len(),
            2
        );
    }
}
