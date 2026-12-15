use super::{R, bundle};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, Metadata},
    path::Path,
};

const MAX_ENTRIES: usize = 100_000;
const MAX_DEPTH: usize = 48;
const MAX_BYTES: usize = 32 * 1024 * 1024;

#[derive(PartialEq, Eq)]
struct Record {
    sha256: String,
    size: u64,
    mode: u64,
}

type Files = BTreeMap<String, Record>;

fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 4096
        && path.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.eq_ignore_ascii_case(".git")
                && !part
                    .chars()
                    .any(|c| c.is_control() || c == '\\' || c == ':')
        })
}

#[cfg(unix)]
fn mode(meta: &Metadata) -> u64 {
    use std::os::unix::fs::PermissionsExt;
    u64::from(meta.permissions().mode() & 0o777)
}

#[cfg(not(unix))]
fn mode(meta: &Metadata) -> u64 {
    u64::from(meta.permissions().readonly())
}

fn walk(
    root: &Path,
    prefix: &str,
    depth: usize,
    seen: &mut BTreeSet<String>,
    files: &mut Files,
) -> R<()> {
    if depth > MAX_DEPTH {
        return Err("profundidade máxima do checkout excedida".into());
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "nome inválido")?;
        if name.eq_ignore_ascii_case(".git") {
            continue;
        }
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if !valid_path(&relative)
            || seen.len() >= MAX_ENTRIES
            || !seen.insert(relative.to_ascii_lowercase())
        {
            return Err("caminho inválido, ambíguo ou limite excedido".into());
        }
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if !bundle::plain(&meta) {
            return Err("links e pontos de reanálise não são permitidos".into());
        }
        if meta.is_dir() {
            walk(&path, &relative, depth + 1, seen, files)?;
        } else if meta.is_file() {
            let (sha256, size) = bundle::digest(File::open(&path)?)?;
            let after = fs::symlink_metadata(&path)?;
            if !bundle::plain(&after)
                || !after.is_file()
                || size != meta.len()
                || after.len() != meta.len()
                || after.modified().ok() != meta.modified().ok()
                || mode(&after) != mode(&meta)
            {
                return Err("arquivo mudou durante a coleta".into());
            }
            files.insert(
                relative,
                Record {
                    sha256,
                    size,
                    mode: mode(&meta),
                },
            );
        } else {
            return Err("entrada não é arquivo regular ou diretório".into());
        }
    }
    Ok(())
}

fn snapshot(root: &Path) -> R<Value> {
    let meta = fs::symlink_metadata(root)?;
    if !bundle::plain(&meta) || !meta.is_dir() {
        return Err("raiz deve ser diretório sem links".into());
    }
    let mut files = Files::new();
    walk(root, "", 0, &mut BTreeSet::new(), &mut files)?;
    let entries = files
        .iter()
        .map(|(path, record)| {
            json!({"path": path, "sha256": record.sha256, "size": record.size, "mode": record.mode})
        })
        .collect::<Vec<_>>();
    let doc = json!({"schema": 1, "kind": "p35-checkout-snapshot",
        "platform": std::env::consts::OS, "files": entries});
    if serde_json::to_vec_pretty(&doc)?.len() > MAX_BYTES {
        return Err("snapshot excede o tamanho máximo".into());
    }
    Ok(doc)
}

fn parse(path: &Path) -> R<Files> {
    let bytes = bundle::read_manifest(path)?;
    let doc: Value = serde_json::from_slice(&bytes)?;
    if doc["schema"] != 1
        || doc["kind"] != "p35-checkout-snapshot"
        || doc["platform"] != std::env::consts::OS
    {
        return Err("schema ou plataforma do snapshot inválido".into());
    }
    let entries = doc["files"]
        .as_array()
        .ok_or("lista de arquivos inválida")?;
    if entries.len() > MAX_ENTRIES {
        return Err("snapshot excede o limite de entradas".into());
    }
    let mut seen = BTreeSet::new();
    let mut files = Files::new();
    for entry in entries {
        let path = entry["path"].as_str().ok_or("caminho inválido")?;
        let hash = entry["sha256"].as_str().ok_or("hash inválido")?;
        let size = entry["size"].as_u64().ok_or("tamanho inválido")?;
        let mode = entry["mode"].as_u64().ok_or("permissão inválida")?;
        if !valid_path(path)
            || !bundle::hex(hash, 64)
            || mode > if cfg!(unix) { 0o777 } else { 1 }
            || !seen.insert(path.to_ascii_lowercase())
        {
            return Err("entrada inválida ou duplicada no snapshot".into());
        }
        files.insert(
            path.to_owned(),
            Record {
                sha256: hash.to_owned(),
                size,
                mode,
            },
        );
    }
    Ok(files)
}

fn diff(before: &Files, after: &Files) -> R<Value> {
    let paths = before.keys().chain(after.keys()).collect::<BTreeSet<_>>();
    let mut seen = BTreeSet::new();
    let mut changes = Vec::new();
    for path in paths {
        let status = match (before.get(path), after.get(path)) {
            (None, Some(_)) => "added",
            (Some(_), None) => "deleted",
            (Some(a), Some(b)) if a != b => "modified",
            _ => continue,
        };
        if !bundle::relative_path(path) || !seen.insert(path.to_ascii_lowercase()) {
            return Err("alteração com caminho não representável no P463".into());
        }
        changes.push(json!({"path": path, "status": status}));
    }
    Ok(json!({"schema": 1, "kind": "p35-checkout-diff", "changes": changes}))
}

pub fn run(args: &[String]) -> R<Value> {
    match args {
        [command, root] if command == "snapshot" => snapshot(Path::new(root)),
        [command, before, after] if command == "diff" => {
            diff(&parse(Path::new(before))?, &parse(Path::new(after))?)
        }
        _ => Err("uso: checkout snapshot DIRECTORY | checkout diff BEFORE AFTER".into()),
    }
}
