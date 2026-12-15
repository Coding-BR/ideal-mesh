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

const SOURCE_FORMAT: &str = "git archive --format=tar (tar.umask=0000)";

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
        !args.is_empty() && args.len().is_multiple_of(2),
        "informe --artifact FILE ao menos uma vez",
    )?;
    let mut paths = BTreeMap::new();
    for pair in args.as_chunks::<2>().0 {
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

fn committed_snapshot(root: &Path, commit: &str, version: &str) -> R<(Value, String)> {
    super::version(version)?;
    let snapshot_ref = format!("{commit}:architecture/snapshots/v{version}.json");
    let blob = Command::new("git")
        .current_dir(root)
        .args(["show", &snapshot_ref])
        .output()?;
    require(blob.status.success(), "snapshot ausente no commit")?;
    let snapshot: Value = serde_json::from_slice(&blob.stdout)?;
    super::validate(&snapshot)?;
    require(
        s(&snapshot, "version")? == version,
        "versão do snapshot divergente",
    )?;
    Ok((snapshot, format!("{:x}", Sha256::digest(&blob.stdout))))
}

fn artifact_records(paths: &BTreeMap<String, PathBuf>) -> R<Vec<Value>> {
    paths.values().map(|path| file_record(path)).collect()
}

fn valid_commit(commit: &str) -> bool {
    matches!(commit.len(), 40 | 64)
        && commit
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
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
    require(valid_commit(&commit), "commit inválido")?;
    let version = s(snapshot, "version")?;
    let (committed, snapshot_hash) = committed_snapshot(root, &commit, version)?;
    require(&committed == snapshot, "snapshot local diverge do commit")?;
    let source_hash = source_archive_hash(root, &commit)?;
    let test_report = file_record(report)?;
    let artifacts = artifact_records(&paths)?;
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
        "source_archive_format": SOURCE_FORMAT,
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

pub(super) fn verify(root: &Path, receipt: &Path, report: &Path, args: &[String]) -> R<()> {
    let paths = artifact_paths(args)?;
    let value: Value = serde_json::from_reader(File::open(receipt)?)?;
    require(
        value["schema"].as_u64() == Some(1) && s(&value, "kind")? == "build-receipt",
        "tipo de recibo inválido",
    )?;
    require(
        s(&value, "source_archive_format")? == SOURCE_FORMAT,
        "formato de fonte desconhecido",
    )?;
    let commit = s(&value, "commit")?;
    require(valid_commit(commit), "commit inválido")?;
    let commit_ref = format!("{commit}^{{commit}}");
    require(
        git(root, &["rev-parse", "--verify", &commit_ref])? == commit,
        "commit não encontrado",
    )?;
    let target = s(&value, "target")?;
    require(
        !target.trim().is_empty() && !target.chars().any(char::is_control),
        "alvo inválido",
    )?;
    for key in ["receipt_tool", "receipt_environment_rustc"] {
        require(
            !s(&value, key)?.trim().is_empty(),
            "metadado de ferramenta ausente",
        )?;
    }
    require(
        value["test_report"] == file_record(report)?,
        "relatório de testes diverge do recibo",
    )?;
    require(
        value["artifacts"] == Value::Array(artifact_records(&paths)?),
        "artefatos divergem do recibo",
    )?;
    let version = s(&value, "snapshot")?;
    let (_, snapshot_hash) = committed_snapshot(root, commit, version)?;
    require(
        s(&value, "snapshot_sha256")? == snapshot_hash,
        "hash do snapshot diverge",
    )?;
    require(
        s(&value, "source_archive_sha256")? == source_archive_hash(root, commit)?,
        "hash da fonte diverge",
    )?;
    Ok(())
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
    fn accepts_only_full_lowercase_commits() {
        assert!(valid_commit(&"a".repeat(40)));
        assert!(valid_commit(&"0".repeat(64)));
        assert!(!valid_commit("HEAD"));
        assert!(!valid_commit(&"A".repeat(40)));
        assert!(!valid_commit(&format!("{}:file", "a".repeat(40))));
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
