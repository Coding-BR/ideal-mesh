use super::{CsvTable, R, csv_row, read_csv, require, valid_date};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_ARCHIVE_BYTES: u64 = 25 * 1024 * 1024;
const MAX_EXPANDED_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Clone)]
struct RegistryPackage {
    purl: String,
    name: String,
    version: String,
    repository: String,
    path_in_vcs: String,
    commits: Vec<String>,
    pin_basis: String,
    archive_sha256: String,
    archive_path: PathBuf,
    vcs_metadata: String,
}

#[derive(Clone)]
struct Candidate {
    package: RegistryPackage,
    commit: String,
}

struct TempRoot(PathBuf);

impl Drop for TempRoot {
    fn drop(&mut self) {
        let Ok(path) = fs::canonicalize(&self.0) else {
            return;
        };
        let Ok(parent) = fs::canonicalize(std::env::temp_dir()) else {
            return;
        };
        let valid_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.starts_with("ideal-mesh-p233-source-")
                    || name.starts_with("ideal-mesh-p233-submodules-")
                    || name.starts_with("ideal-mesh-p234-source-")
                    || name.starts_with("ideal-mesh-p234-submodules-")
                    || name.starts_with("ideal-mesh-p235-source-")
                    || name.starts_with("ideal-mesh-p235-submodules-")
            });
        if path.parent() == Some(parent.as_path()) && valid_name {
            let _ = fs::remove_dir_all(path);
        }
    }
}

#[derive(Clone)]
struct TarEntry {
    member: String,
    relative: String,
    directory: bool,
    size: u64,
}

struct ExtractedArchive {
    root: PathBuf,
    files: BTreeMap<String, (PathBuf, u64)>,
}

#[derive(Default)]
struct ComparisonCounts {
    files_compared: usize,
    exact_matches: usize,
    line_ending_matches: usize,
    content_differences: usize,
    archive_only_files: usize,
    regenerated_only_files: usize,
    cargo_generated_entries: usize,
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn safe_component(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && !value.ends_with('.')
        && !value.ends_with(' ')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'+'))
}

fn valid_sha1(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn commits(value: &str, purl: &str) -> R<Vec<String>> {
    let values: Vec<String> = value
        .split(';')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    require(
        !values.is_empty() && values.iter().all(|value| valid_sha1(value)),
        format!("source_commit inválido no P225 para {purl}"),
    )?;
    Ok(values)
}

fn relative_vcs_path(value: &str, purl: &str) -> R<String> {
    if value.is_empty() || value == "repository root" {
        return Ok(String::new());
    }
    require(
        !value.starts_with('/')
            && !value.contains('\\')
            && value
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != ".."),
        format!("path_in_vcs inseguro no P225 para {purl}"),
    )?;
    Ok(value.to_owned())
}

fn repository_url(value: &str, purl: &str) -> R<String> {
    require(
        value.starts_with("https://")
            && !value.contains('\n')
            && !value.contains('\r')
            && !value.contains('@'),
        format!("repository_root fora do escopo HTTPS público para {purl}"),
    )?;
    let mut url = value.to_owned();
    if url.ends_with('/') {
        url.pop();
    }
    if url.ends_with(".git") {
        url.truncate(url.len() - 4);
    }
    require(
        url.split('/').count() >= 5,
        format!("repository_root inválido no P225 para {purl}"),
    )?;
    Ok(url)
}

fn p219_archive_hashes(table: &CsvTable) -> R<BTreeMap<String, String>> {
    let mut hashes = BTreeMap::new();
    for row in &table.rows {
        let purl = table.cell(row, "component_purl")?.to_owned();
        let verification = table.cell(row, "verification")?;
        if verification == "workspace-source" {
            continue;
        }
        let hash = table.cell(row, "archive_sha256")?.to_ascii_lowercase();
        require(
            verification == "match"
                && hash.len() == 64
                && hash.bytes().all(|byte| byte.is_ascii_hexdigit()),
            format!("P219 não confirma archive SHA-256 para {purl}"),
        )?;
        if let Some(previous) = hashes.insert(purl.clone(), hash.clone()) {
            require(
                previous == hash,
                format!("hash P219 diverge entre perfis para {purl}"),
            )?;
        }
    }
    Ok(hashes)
}

fn p231_nodes(table: &CsvTable) -> R<BTreeMap<String, Vec<String>>> {
    let mut nodes = BTreeMap::new();
    for row in &table.rows {
        let purl = table.cell(row, "component_purl")?.to_owned();
        require(
            nodes.insert(purl.clone(), row.clone()).is_none(),
            format!("P231 contém purl duplicado: {purl}"),
        )?;
    }
    Ok(nodes)
}

fn packages(
    archive_dir: &Path,
    p219: &CsvTable,
    p225: &CsvTable,
    p231: &CsvTable,
) -> R<Vec<RegistryPackage>> {
    let hashes = p219_archive_hashes(p219)?;
    let pins = p231_nodes(p231)?;
    let mut output = Vec::new();
    let mut seen = BTreeSet::new();

    for row in &p225.rows {
        if p225.cell(row, "node_kind")? != "registry" {
            continue;
        }
        let purl = p225.cell(row, "component_purl")?.to_owned();
        require(
            seen.insert(purl.clone()),
            format!("purl duplicado no P225: {purl}"),
        )?;
        let name = p225.cell(row, "name")?.to_owned();
        let version = p225.cell(row, "version")?.to_owned();
        require(
            safe_component(&name) && safe_component(&version),
            format!("nome/versão inseguros para archive: {purl}"),
        )?;
        let archive_file = format!("{name}-{version}.crate");
        let archive_path = archive_dir.join(&archive_file);
        let archive_bytes = fs::read(&archive_path)
            .map_err(|error| format!("archive ausente/ilegível {archive_file}: {error}"))?;
        let observed_hash = sha256(&archive_bytes);
        let expected_hash = hashes
            .get(&purl)
            .ok_or_else(|| format!("P219 ausente para archive registry {purl}"))?;
        require(
            &observed_hash == expected_hash && p225.cell(row, "archive_sha256")? == expected_hash,
            format!("SHA-256 do archive diverge de P219/P225 para {purl}"),
        )?;

        let pin_row = pins
            .get(&purl)
            .ok_or_else(|| format!("P231 ausente para archive registry {purl}"))?;
        require(
            p231.cell(pin_row, "archive_sha256_check")? == "match"
                && p231.cell(pin_row, "p219_archive_sha256")? == expected_hash
                && p231.cell(pin_row, "observed_archive_sha256")? == expected_hash,
            format!("P231 não confirma o mesmo archive para {purl}"),
        )?;

        let source_commits = commits(p225.cell(row, "source_commit")?, &purl)?;
        require(
            p231.cell(pin_row, "p225_source_commit")? == source_commits.join("; "),
            format!("pins P225/P231 divergem para {purl}"),
        )?;
        let pin_basis = p225.cell(row, "source_pin_basis")?.to_owned();
        require(
            p231.cell(pin_row, "source_pin_basis")? == pin_basis,
            format!("base de pin P225/P231 diverge para {purl}"),
        )?;

        output.push(RegistryPackage {
            purl,
            name,
            version,
            repository: repository_url(
                p225.cell(row, "repository_root")?,
                p225.cell(row, "component_purl")?,
            )?,
            path_in_vcs: relative_vcs_path(
                p225.cell(row, "source_package_path")?,
                p225.cell(row, "component_purl")?,
            )?,
            commits: source_commits,
            pin_basis,
            archive_sha256: expected_hash.clone(),
            archive_path,
            vcs_metadata: p231.cell(pin_row, "archive_vcs_metadata")?.to_owned(),
        });
    }

    require(
        output.len() == 650,
        format!(
            "P225 contém {} archives registry; esperado 650",
            output.len()
        ),
    )?;
    Ok(output)
}

fn hash_key(value: &str) -> String {
    sha256(value.as_bytes())
}

fn make_temp_root(prefix: &str) -> R<TempRoot> {
    let parent = std::env::temp_dir();
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    for attempt in 0..100u32 {
        let path = parent.join(format!("{prefix}{}-{nonce}-{attempt}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(TempRoot(path)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        }
    }
    Err("não foi possível reservar diretório temporário P233".into())
}

fn empty_file(path: &Path) -> R<()> {
    fs::write(path, [])?;
    Ok(())
}

fn run_git(dir: &Path, git_config: &Path, args: &[&str]) -> R<Output> {
    Ok(Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", git_config)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()?)
}

fn output_detail(output: &Output) -> String {
    let detail = if output.stderr.is_empty() {
        String::from_utf8_lossy(&output.stdout).into_owned()
    } else {
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    detail
        .chars()
        .filter(|character| *character != '\0')
        .take(1600)
        .collect::<String>()
        .trim()
        .replace(['\r', '\n'], " ")
}

fn configure_git_global(git_config: &Path, key: &str, value: &str) -> R<()> {
    let output = Command::new("git")
        .arg("config")
        .arg("--file")
        .arg(git_config)
        .arg("--replace-all")
        .arg(key)
        .arg(value)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()?;
    require(
        output.status.success(),
        format!("git config global {key} falhou: {}", output_detail(&output)),
    )
}

fn ensure_git_repo(repo: &Path, remote: &str, git_config: &Path) -> R<()> {
    fs::create_dir_all(repo)?;
    let init = run_git(repo, git_config, &["init", "--quiet"])?;
    require(
        init.status.success(),
        format!("git init falhou: {}", output_detail(&init)),
    )?;
    for (key, value) in [
        ("core.autocrlf", "false"),
        ("core.eol", "lf"),
        ("credential.helper", ""),
    ] {
        let config = run_git(repo, git_config, &["config", key, value])?;
        require(
            config.status.success(),
            format!("git config {key} falhou: {}", output_detail(&config)),
        )?;
    }
    let remote_output = run_git(repo, git_config, &["remote", "add", "origin", remote])?;
    require(
        remote_output.status.success(),
        format!("git remote add falhou: {}", output_detail(&remote_output)),
    )?;
    Ok(())
}

fn checkout_commit(repo: &Path, git_config: &Path, commit: &str) -> Result<(), String> {
    let fetch = run_git(
        repo,
        git_config,
        &[
            "fetch",
            "--quiet",
            "--depth=1",
            "--no-tags",
            "origin",
            commit,
        ],
    )
    .map_err(|error| error.to_string())?;
    if !fetch.status.success() {
        return Err(output_detail(&fetch));
    }
    let clean = run_git(repo, git_config, &["clean", "-fdx"]).map_err(|error| error.to_string())?;
    if !clean.status.success() {
        return Err(output_detail(&clean));
    }
    let checkout = run_git(
        repo,
        git_config,
        &["checkout", "--quiet", "--force", "--detach", commit],
    )
    .map_err(|error| error.to_string())?;
    if !checkout.status.success() {
        return Err(output_detail(&checkout));
    }
    let resolved =
        run_git(repo, git_config, &["rev-parse", "HEAD"]).map_err(|error| error.to_string())?;
    if !resolved.status.success() || String::from_utf8_lossy(&resolved.stdout).trim() != commit {
        return Err("HEAD não resolveu para o SHA de source solicitado".into());
    }
    Ok(())
}

fn initialize_submodules(repo: &Path, git_config: &Path) -> Result<(String, String), String> {
    let update = run_git(
        repo,
        git_config,
        &[
            "submodule",
            "update",
            "--init",
            "--recursive",
            "--checkout",
            "--depth=1",
            "--jobs=1",
        ],
    )
    .map_err(|error| error.to_string())?;
    if !update.status.success() {
        return Err(output_detail(&update));
    }
    let status = run_git(repo, git_config, &["submodule", "status", "--recursive"])
        .map_err(|error| error.to_string())?;
    if !status.status.success() {
        return Err(output_detail(&status));
    }

    let mut gitlinks = Vec::new();
    for line in String::from_utf8_lossy(&status.stdout).lines() {
        if line.is_empty() {
            continue;
        }
        if !line.starts_with(' ') {
            return Err(format!(
                "submódulo não está no gitlink fixado: {}",
                line.trim()
            ));
        }
        let mut fields = line.split_whitespace();
        let commit = fields.next().unwrap_or_default();
        let path = fields.next().unwrap_or_default();
        if !valid_sha1(commit) || path.is_empty() {
            return Err(format!("git submodule status inválido: {}", line.trim()));
        }
        gitlinks.push(format!("{path}={commit}"));
    }
    if gitlinks.is_empty() {
        Ok(("no-submodules".into(), String::new()))
    } else {
        Ok(("gitlinks-verified".into(), gitlinks.join(";")))
    }
}

fn package_path(repository: &Path, path_in_vcs: &str) -> PathBuf {
    if path_in_vcs.is_empty() {
        repository.to_path_buf()
    } else {
        path_in_vcs
            .split('/')
            .fold(repository.to_path_buf(), |path, part| path.join(part))
    }
}

fn cargo_package(
    repo: &Path,
    package: &RegistryPackage,
    temp: &Path,
    cargo_home: &Path,
    target_dir: &Path,
) -> Result<PathBuf, String> {
    let source_package = package_path(repo, &package.path_in_vcs);
    let manifest = source_package.join("Cargo.toml");
    if !manifest.is_file() {
        return Err(format!("manifest ausente em {}", manifest.display()));
    }
    fs::create_dir_all(target_dir).map_err(|error| error.to_string())?;
    let run_dir = temp.join("runner");
    fs::create_dir_all(&run_dir).map_err(|error| error.to_string())?;
    let output = Command::new("cargo")
        .current_dir(&run_dir)
        .arg("package")
        .arg("--no-verify")
        .arg("--quiet")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--target-dir")
        .arg(target_dir)
        .env("CARGO_HOME", cargo_home)
        .env("CARGO_TARGET_DIR", target_dir)
        .env("CARGO_REGISTRIES_CRATES_IO_PROTOCOL", "sparse")
        .env("CARGO_NET_OFFLINE", "false")
        .env("CARGO_NET_RETRY", "2")
        .env_remove("CARGO_REGISTRIES_CRATES_IO_INDEX")
        .env_remove("CARGO_REGISTRIES_CRATES_IO_TOKEN")
        .env_remove("CARGO_REGISTRIES_CRATES_IO_CREDENTIAL_PROVIDER")
        .output()
        .map_err(|error| format!("não foi possível iniciar cargo package: {error}"))?;
    if !output.status.success() {
        return Err(output_detail(&output));
    }
    let generated = target_dir
        .join("package")
        .join(format!("{}-{}.crate", package.name, package.version));
    if !generated.is_file() {
        return Err(format!("cargo package não gerou {}", generated.display()));
    }
    Ok(generated)
}

fn path_component_supported(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or(component);
    let upper = stem.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.as_bytes()[3].is_ascii_digit()
            && upper.as_bytes()[3] != b'0');
    !reserved
        && !component.is_empty()
        && component != "."
        && component != ".."
        && !component.ends_with('.')
        && !component.ends_with(' ')
        && !component.bytes().any(|byte| {
            byte < 0x20 || matches!(byte, b'<' | b'>' | b':' | b'"' | b'|' | b'?' | b'*' | b'\\')
        })
}

fn verbose_size(line: &str, member: &str) -> R<u64> {
    let prefix = line
        .strip_suffix(member)
        .ok_or_else(|| format!("tar -tvf não termina no membro {member}"))?;
    let fields: Vec<&str> = prefix.split_whitespace().collect();
    require(
        fields.len() >= 5,
        format!("tar -tvf sem tamanho para {member}"),
    )?;
    let iso_date_and_time = fields
        .get(fields.len().saturating_sub(2))
        .is_some_and(|date| date.contains('-'))
        && fields.last().is_some_and(|time| time.contains(':'));
    let size_index = fields
        .len()
        .checked_sub(if iso_date_and_time { 3 } else { 4 })
        .ok_or_else(|| format!("tar -tvf sem tamanho para {member}"))?;
    fields[size_index]
        .parse::<u64>()
        .map_err(|_| format!("tamanho tar inválido para {member}").into())
}

fn inspect_archive(archive: &Path, package_root: &str) -> R<Vec<TarEntry>> {
    let compressed_size = fs::metadata(archive)?.len();
    require(
        compressed_size <= MAX_ARCHIVE_BYTES,
        format!("archive excede limite de {MAX_ARCHIVE_BYTES} bytes"),
    )?;
    let listing = Command::new("tar").arg("-tf").arg(archive).output()?;
    require(
        listing.status.success(),
        format!("tar -tf falhou: {}", output_detail(&listing)),
    )?;
    let listing = std::str::from_utf8(&listing.stdout)?;
    let names: Vec<String> = listing
        .split_terminator('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect();
    require(!names.is_empty(), "archive tar vazio")?;

    let verbose = Command::new("tar").arg("-tvf").arg(archive).output()?;
    require(
        verbose.status.success(),
        format!("tar -tvf falhou: {}", output_detail(&verbose)),
    )?;
    let verbose = String::from_utf8_lossy(&verbose.stdout);
    let lines: Vec<&str> = verbose
        .split_terminator('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    require(
        names.len() == lines.len(),
        "listagem detalhada do tar não corresponde aos nomes de membros",
    )?;

    let root_prefix = format!("{package_root}/");
    let mut entries = Vec::new();
    let mut seen_files = BTreeSet::new();
    let mut expanded_size = 0u64;
    for (member, line) in names.iter().zip(lines.iter()) {
        require(
            !member.is_empty()
                && !member.contains(['\0', '\n', '\r', '\\'])
                && !member.starts_with('/')
                && !member.contains(':'),
            format!("nome de membro tar inseguro: {member:?}"),
        )?;
        let normalized = member.strip_prefix("./").unwrap_or(member);
        let is_directory = normalized.ends_with('/');
        let without_trailing_slash = normalized.strip_suffix('/').unwrap_or(normalized);
        require(
            without_trailing_slash == package_root
                || without_trailing_slash.starts_with(&root_prefix),
            format!("membro fora da raiz {package_root}: {member}"),
        )?;
        let relative = if without_trailing_slash == package_root {
            String::new()
        } else {
            without_trailing_slash[root_prefix.len()..].to_owned()
        };
        for part in relative.split('/').filter(|part| !part.is_empty()) {
            require(
                path_component_supported(part),
                format!("componente de caminho não suportado com segurança no Windows: {member}"),
            )?;
        }

        let mode = line.chars().next().unwrap_or('?');
        require(
            matches!(mode, '-' | 'd'),
            format!("archive contém link/tipo especial não aceito: {member}"),
        )?;
        let size = verbose_size(line, member)?;
        if !is_directory {
            require(
                seen_files.insert(relative.clone()),
                format!("membro de arquivo duplicado: {member}"),
            )?;
            expanded_size = expanded_size
                .checked_add(size)
                .ok_or("tamanho expandido de archive excede o limite")?;
            require(
                expanded_size <= MAX_EXPANDED_BYTES,
                format!("archive excede limite expandido de {MAX_EXPANDED_BYTES} bytes"),
            )?;
        }
        entries.push(TarEntry {
            member: member.clone(),
            relative,
            directory: is_directory,
            size,
        });
    }
    Ok(entries)
}

fn extract_archive(archive: &Path, package_root: &str, destination: &Path) -> R<ExtractedArchive> {
    let entries = inspect_archive(archive, package_root)?;
    fs::create_dir_all(destination)?;
    let extracted = Command::new("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(destination)
        .output()?;
    require(
        extracted.status.success(),
        format!("tar -xf falhou: {}", output_detail(&extracted)),
    )?;
    let destination_root = fs::canonicalize(destination)?;
    let package_dir = destination.join(package_root);
    let package_dir_canonical = fs::canonicalize(&package_dir)?;
    require(
        package_dir_canonical.starts_with(&destination_root),
        "a raiz extraída escapou do diretório temporário",
    )?;
    let mut files = BTreeMap::new();
    for entry in entries.iter().filter(|entry| !entry.directory) {
        let mut file_path = package_dir.clone();
        for part in entry.relative.split('/') {
            file_path.push(part);
        }
        let metadata = fs::symlink_metadata(&file_path)?;
        require(
            metadata.file_type().is_file() && !metadata.file_type().is_symlink(),
            format!("membro extraído não é arquivo regular: {}", entry.member),
        )?;
        require(
            metadata.len() == entry.size,
            format!("tamanho extraído diverge do tar para {}", entry.member),
        )?;
        let canonical = fs::canonicalize(&file_path)?;
        require(
            canonical.starts_with(&package_dir_canonical),
            format!("arquivo extraído escapou do pacote: {}", entry.member),
        )?;
        require(
            files
                .insert(entry.relative.clone(), (canonical, entry.size))
                .is_none(),
            format!("arquivo extraído duplicado: {}", entry.member),
        )?;
    }
    Ok(ExtractedArchive {
        root: package_dir_canonical,
        files,
    })
}

fn file_hash(path: &Path) -> R<String> {
    Ok(sha256(&fs::read(path)?))
}

fn normalize_line_endings(bytes: &[u8]) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
            index += 1;
        }
        normalized.push(bytes[index]);
        index += 1;
    }
    normalized
}

fn generated_cargo_member(path: &str) -> bool {
    matches!(path, "Cargo.toml" | "Cargo.lock" | ".cargo_vcs_info.json")
}

fn metadata_fields(path: &Path) -> R<Option<(String, String, Option<bool>)>> {
    if !path.is_file() {
        return Ok(None);
    }
    let value: Value = serde_json::from_slice(&fs::read(path)?)?;
    let commit = value["git"]["sha1"]
        .as_str()
        .ok_or("git.sha1 ausente no .cargo_vcs_info.json")?
        .to_ascii_lowercase();
    let vcs_path = value
        .get("path_in_vcs")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let dirty = value["git"]["dirty"].as_bool();
    Ok(Some((commit, vcs_path, dirty)))
}

fn metadata_dirty(archive: &ExtractedArchive) -> R<&'static str> {
    let Some((_, _, dirty)) = metadata_fields(&archive.root.join(".cargo_vcs_info.json"))? else {
        return Ok("absent");
    };
    Ok(match dirty {
        Some(true) => "true",
        Some(false) => "false",
        None => "not-recorded",
    })
}

fn compare_archives(
    package: &RegistryPackage,
    commit: &str,
    original: &ExtractedArchive,
    regenerated: &ExtractedArchive,
    generated_metadata_ok: bool,
    file_rows: &mut String,
) -> R<(ComparisonCounts, String)> {
    let mut counts = ComparisonCounts::default();
    let mut source_differences = 0usize;
    let mut paths = BTreeSet::new();
    paths.extend(original.files.keys().cloned());
    paths.extend(regenerated.files.keys().cloned());

    for path in paths {
        let original_file = original.files.get(&path);
        let regenerated_file = regenerated.files.get(&path);
        let classification;
        if generated_cargo_member(&path) {
            counts.cargo_generated_entries += 1;
            classification = match (original_file, regenerated_file) {
                (Some(_), Some(_)) => "cargo-generated",
                (Some(_), None) => "cargo-generated-archive-only",
                (None, Some(_)) => "cargo-generated-regenerated-only",
                (None, None) => unreachable!(),
            };
        } else {
            match (original_file, regenerated_file) {
                (Some((left_path, left_size)), Some((right_path, right_size))) => {
                    counts.files_compared += 1;
                    let left_bytes = fs::read(left_path)?;
                    let right_bytes = fs::read(right_path)?;
                    let left_hash = sha256(&left_bytes);
                    let right_hash = sha256(&right_bytes);
                    if left_bytes == right_bytes {
                        counts.exact_matches += 1;
                        classification = "matched-byte-for-byte";
                    } else if normalize_line_endings(&left_bytes)
                        == normalize_line_endings(&right_bytes)
                    {
                        counts.line_ending_matches += 1;
                        classification = "matched-after-lf-crlf-normalization";
                    } else {
                        counts.content_differences += 1;
                        source_differences += 1;
                        classification = "content-differs";
                    }
                    csv_row(
                        &[
                            package.purl.clone(),
                            commit.to_owned(),
                            path.clone(),
                            classification.to_owned(),
                            left_hash,
                            right_hash,
                            left_size.to_string(),
                            right_size.to_string(),
                        ],
                        file_rows,
                    );
                    continue;
                }
                (Some((left_path, left_size)), None) => {
                    counts.archive_only_files += 1;
                    source_differences += 1;
                    classification = "archive-only-source-file";
                    csv_row(
                        &[
                            package.purl.clone(),
                            commit.to_owned(),
                            path.clone(),
                            classification.to_owned(),
                            file_hash(left_path)?,
                            String::new(),
                            left_size.to_string(),
                            String::new(),
                        ],
                        file_rows,
                    );
                    continue;
                }
                (None, Some((right_path, right_size))) => {
                    counts.regenerated_only_files += 1;
                    source_differences += 1;
                    classification = "regenerated-only-source-file";
                    csv_row(
                        &[
                            package.purl.clone(),
                            commit.to_owned(),
                            path.clone(),
                            classification.to_owned(),
                            String::new(),
                            file_hash(right_path)?,
                            String::new(),
                            right_size.to_string(),
                        ],
                        file_rows,
                    );
                    continue;
                }
                (None, None) => unreachable!(),
            }
        }
        let left_hash = match original_file {
            Some((path, _)) => file_hash(path)?,
            None => String::new(),
        };
        let right_hash = match regenerated_file {
            Some((path, _)) => file_hash(path)?,
            None => String::new(),
        };
        csv_row(
            &[
                package.purl.clone(),
                commit.to_owned(),
                path.clone(),
                classification.to_owned(),
                left_hash,
                right_hash,
                original_file
                    .map(|(_, size)| size.to_string())
                    .unwrap_or_default(),
                regenerated_file
                    .map(|(_, size)| size.to_string())
                    .unwrap_or_default(),
            ],
            file_rows,
        );
    }

    let status = if !generated_metadata_ok {
        "generated-vcs-metadata-diverges"
    } else if source_differences > 0 {
        "source-content-or-membership-differs"
    } else if counts.line_ending_matches > 0 {
        "source-matches-after-lf-crlf-normalization"
    } else {
        "source-matches-byte-for-byte"
    };
    Ok((counts, status.to_owned()))
}

struct CandidateReport<'a> {
    status: &'a str,
    vcs_dirty: &'a str,
    metadata_check: &'a str,
    submodule_status: &'a str,
    submodule_gitlinks: &'a str,
    counts: &'a ComparisonCounts,
    generated_sha: &'a str,
    diagnostic: &'a str,
}

fn candidate_csv_row(candidate: &Candidate, report: CandidateReport<'_>, output: &mut String) {
    let CandidateReport {
        status,
        vcs_dirty,
        metadata_check,
        submodule_status,
        submodule_gitlinks,
        counts,
        generated_sha,
        diagnostic,
    } = report;
    csv_row(
        &[
            candidate.package.purl.clone(),
            candidate.package.name.clone(),
            candidate.package.version.clone(),
            candidate.package.repository.clone(),
            candidate.commit.clone(),
            candidate.package.path_in_vcs.clone(),
            candidate.package.pin_basis.clone(),
            submodule_status.to_owned(),
            submodule_gitlinks.to_owned(),
            candidate.package.archive_sha256.clone(),
            generated_sha.to_owned(),
            candidate.package.vcs_metadata.clone(),
            vcs_dirty.to_owned(),
            metadata_check.to_owned(),
            status.to_owned(),
            counts.files_compared.to_string(),
            counts.exact_matches.to_string(),
            counts.line_ending_matches.to_string(),
            counts.content_differences.to_string(),
            counts.archive_only_files.to_string(),
            counts.regenerated_only_files.to_string(),
            counts.cargo_generated_entries.to_string(),
            diagnostic.to_owned(),
        ],
        output,
    );
}

fn unavailable_file_row(
    candidate: &Candidate,
    status: &str,
    diagnostic: &str,
    output: &mut String,
) {
    csv_row(
        &[
            candidate.package.purl.clone(),
            candidate.commit.clone(),
            String::new(),
            status.to_owned(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            diagnostic.to_owned(),
        ],
        output,
    );
}

#[derive(Clone, Copy)]
struct CandidateWorkspace<'a> {
    repo: &'a Path,
    git_config: &'a Path,
    temp_root: &'a Path,
    cargo_home: &'a Path,
    target_root: &'a Path,
    fetch_submodules: bool,
}

fn process_candidate(
    candidate: &Candidate,
    workspace: CandidateWorkspace<'_>,
    file_rows: &mut String,
) -> (
    String,
    String,
    String,
    String,
    String,
    ComparisonCounts,
    String,
    String,
) {
    let CandidateWorkspace {
        repo,
        git_config,
        temp_root,
        cargo_home,
        target_root,
        fetch_submodules,
    } = workspace;
    let empty_counts = ComparisonCounts::default();
    if let Err(error) = checkout_commit(repo, git_config, &candidate.commit) {
        let status = "source-unavailable".to_owned();
        unavailable_file_row(candidate, &status, &error, file_rows);
        return (
            status,
            "not-checked".into(),
            "absent".into(),
            "not-checked".into(),
            String::new(),
            empty_counts,
            String::new(),
            error,
        );
    }

    let (submodule_status, submodule_gitlinks) = if fetch_submodules {
        match initialize_submodules(repo, git_config) {
            Ok((status, gitlinks)) => (status, gitlinks),
            Err(error) => {
                let status = "source-submodule-unavailable".to_owned();
                unavailable_file_row(candidate, &status, &error, file_rows);
                return (
                    status,
                    "not-checked".into(),
                    "absent".into(),
                    "fetch-failed".into(),
                    String::new(),
                    empty_counts,
                    String::new(),
                    error,
                );
            }
        }
    } else {
        ("not-requested".into(), String::new())
    };

    let work_key = hash_key(&format!("{}|{}", candidate.package.purl, candidate.commit));
    let work_dir = temp_root.join(format!("task-{work_key}"));
    let target_dir = target_root.join(&work_key);
    if let Err(error) = fs::create_dir_all(&work_dir) {
        let status = "temporary-directory-failed".to_owned();
        let detail = error.to_string();
        unavailable_file_row(candidate, &status, &detail, file_rows);
        return (
            status,
            "not-checked".into(),
            "absent".into(),
            submodule_status,
            submodule_gitlinks,
            empty_counts,
            String::new(),
            detail,
        );
    }

    let generated =
        match cargo_package(repo, &candidate.package, &work_dir, cargo_home, &target_dir) {
            Ok(generated) => generated,
            Err(error) => {
                let status = "cargo-package-failed".to_owned();
                unavailable_file_row(candidate, &status, &error, file_rows);
                let _ = fs::remove_dir_all(&work_dir);
                let _ = fs::remove_dir_all(&target_dir);
                return (
                    status,
                    "not-checked".into(),
                    "absent".into(),
                    submodule_status,
                    submodule_gitlinks,
                    empty_counts,
                    String::new(),
                    error,
                );
            }
        };

    let package_root = format!("{}-{}", candidate.package.name, candidate.package.version);
    let original_dir = work_dir.join("archive-original");
    let regenerated_dir = work_dir.join("archive-regenerated");
    let result = (|| -> R<_> {
        let original = extract_archive(
            &candidate.package.archive_path,
            &package_root,
            &original_dir,
        )?;
        let regenerated = extract_archive(&generated, &package_root, &regenerated_dir)?;
        let generated_sha = sha256(&fs::read(&generated)?);
        let dirty = metadata_dirty(&original)?;
        let expected_path = candidate.package.path_in_vcs.clone();
        let generated_metadata = metadata_fields(&regenerated.root.join(".cargo_vcs_info.json"))?;
        let metadata_ok = generated_metadata
            .is_some_and(|(commit, path, _)| commit == candidate.commit && path == expected_path);
        let metadata_check = if metadata_ok {
            "match"
        } else {
            "mismatch-or-absent"
        };
        let (counts, status) = compare_archives(
            &candidate.package,
            &candidate.commit,
            &original,
            &regenerated,
            metadata_ok,
            file_rows,
        )?;
        Ok((
            counts,
            status,
            dirty.to_owned(),
            metadata_check.to_owned(),
            generated_sha,
        ))
    })();

    let (counts, status, dirty, metadata_check, generated_sha, diagnostic) = match result {
        Ok((counts, status, dirty, metadata_check, generated_sha)) => (
            counts,
            status,
            dirty,
            metadata_check,
            generated_sha,
            String::new(),
        ),
        Err(error) => {
            let detail = error.to_string();
            unavailable_file_row(candidate, "archive-comparison-failed", &detail, file_rows);
            (
                empty_counts,
                "archive-comparison-failed".into(),
                "unknown".into(),
                "not-checked".into(),
                String::new(),
                detail,
            )
        }
    };
    let _ = fs::remove_dir_all(&work_dir);
    let _ = fs::remove_dir_all(&target_dir);
    (
        status,
        metadata_check,
        dirty,
        submodule_status,
        submodule_gitlinks,
        counts,
        generated_sha,
        diagnostic,
    )
}

pub(crate) fn run(args: &[String]) -> R<()> {
    require(
        args.len() >= 6,
        "uso: atlas cargo-sourcecompare OUT_DIR YYYY-MM-DD CARGO_ARCHIVE_DIR P219.csv P225_NODES.csv P231_PINS.csv [--limit N] [--purl PURL ...] [--fetch-submodules] [--report-id P233|P234|P235]",
    )?;
    let output_dir = Path::new(&args[0]);
    let date = &args[1];
    require(valid_date(date), "data deve usar o formato YYYY-MM-DD")?;
    let archive_dir = fs::canonicalize(&args[2])?;
    require(archive_dir.is_dir(), "CARGO_ARCHIVE_DIR não é diretório")?;
    let mut limit = None;
    let mut selected_purls = BTreeSet::new();
    let mut fetch_submodules = false;
    let mut requested_report_id = None;
    let mut option_index = 6;
    while option_index < args.len() {
        match args[option_index].as_str() {
            "--limit" if limit.is_none() && option_index + 1 < args.len() => {
                limit = Some(args[option_index + 1].parse::<usize>()?);
                option_index += 2;
            }
            "--purl" if option_index + 1 < args.len() => {
                let purl = args[option_index + 1].clone();
                require(!purl.starts_with("--"), "--purl requer um PURL")?;
                selected_purls.insert(purl);
                option_index += 2;
            }
            "--fetch-submodules" if !fetch_submodules => {
                fetch_submodules = true;
                option_index += 1;
            }
            "--report-id" if requested_report_id.is_none() && option_index + 1 < args.len() => {
                let id = args[option_index + 1].clone();
                require(
                    matches!(id.as_str(), "P233" | "P234" | "P235"),
                    "--report-id aceita P233, P234 ou P235",
                )?;
                requested_report_id = Some(id);
                option_index += 2;
            }
            _ => return Err(format!("opção inválida: {}", args[option_index]).into()),
        }
    }
    let (p219, p219_sha256) = read_csv(Path::new(&args[3]))?;
    let (p225, p225_sha256) = read_csv(Path::new(&args[4]))?;
    let (p231, p231_sha256) = read_csv(Path::new(&args[5]))?;
    let p219_path = Path::new(&args[3]);
    let p225_path = Path::new(&args[4]);
    let p231_path = Path::new(&args[5]);
    let packages = packages(&archive_dir, &p219, &p225, &p231)?;
    let complete_archive_count = packages.len();
    let available_purls: BTreeSet<String> = packages
        .iter()
        .map(|package| package.purl.clone())
        .collect();
    for selected_purl in &selected_purls {
        require(
            available_purls.contains(selected_purl),
            format!("PURL selecionado ausente dos pins: {selected_purl}"),
        )?;
    }
    let mut candidates = Vec::new();
    for package in packages {
        if !selected_purls.is_empty() && !selected_purls.contains(&package.purl) {
            continue;
        }
        for commit in &package.commits {
            candidates.push(Candidate {
                package: package.clone(),
                commit: commit.clone(),
            });
        }
    }
    candidates.sort_by(|left, right| {
        (&left.package.repository, &left.package.purl, &left.commit).cmp(&(
            &right.package.repository,
            &right.package.purl,
            &right.commit,
        ))
    });
    if let Some(limit) = limit {
        candidates.truncate(limit);
    }
    require(
        !candidates.is_empty(),
        "nenhum candidato registry selecionado",
    )?;

    let report_id = requested_report_id.unwrap_or_else(|| {
        if fetch_submodules {
            "P234".into()
        } else {
            "P233".into()
        }
    });
    let temp_prefix = format!(
        "ideal-mesh-{}-{}-",
        report_id.to_ascii_lowercase(),
        if fetch_submodules {
            "submodules"
        } else {
            "source"
        }
    );
    let temp = make_temp_root(&temp_prefix)?;
    let temp_root = &temp.0;
    let repos_root = temp_root.join("repos");
    let cargo_home = temp_root.join("cargo-home");
    let target_root = temp_root.join("targets");
    let hooks_dir = temp_root.join("empty-git-hooks");
    fs::create_dir_all(&repos_root)?;
    fs::create_dir_all(&cargo_home)?;
    fs::create_dir_all(&target_root)?;
    fs::create_dir_all(&hooks_dir)?;
    let git_config = temp_root.join("empty-gitconfig");
    empty_file(&git_config)?;
    let hooks_path = hooks_dir.to_string_lossy().into_owned();
    for (key, value) in [
        ("credential.helper", ""),
        ("core.hooksPath", hooks_path.as_str()),
        ("protocol.allow", "never"),
        ("protocol.https.allow", "always"),
    ] {
        configure_git_global(&git_config, key, value)?;
    }

    let mut candidate_output = String::new();
    let mut file_output = String::new();
    csv_row(
        &[
            "component_purl".into(),
            "name".into(),
            "version".into(),
            "repository".into(),
            "source_commit".into(),
            "path_in_vcs".into(),
            "source_pin_basis".into(),
            "git_submodule_status".into(),
            "git_submodule_gitlinks".into(),
            "archive_sha256".into(),
            "regenerated_archive_sha256".into(),
            "archive_vcs_metadata".into(),
            "archive_vcs_dirty".into(),
            "regenerated_vcs_metadata_check".into(),
            "source_comparison_status".into(),
            "source_files_compared".into(),
            "byte_exact_matches".into(),
            "lf_crlf_normalized_matches".into(),
            "content_differences".into(),
            "archive_only_source_files".into(),
            "regenerated_only_source_files".into(),
            "cargo_generated_entries".into(),
            "diagnostic".into(),
        ],
        &mut candidate_output,
    );
    csv_row(
        &[
            "component_purl".into(),
            "source_commit".into(),
            "package_relative_file".into(),
            "comparison".into(),
            "archive_file_sha256".into(),
            "regenerated_file_sha256".into(),
            "archive_file_size".into(),
            "regenerated_file_size".into(),
            "diagnostic".into(),
        ],
        &mut file_output,
    );

    let mut status_counts = BTreeMap::<String, usize>::new();
    let mut file_totals = ComparisonCounts::default();
    let mut dirty_archives = 0usize;
    let mut metadata_mismatches = 0usize;
    let mut submodule_status_counts = BTreeMap::<String, usize>::new();
    let mut repositories = BTreeMap::<String, Vec<Candidate>>::new();
    for candidate in candidates.iter().cloned() {
        repositories
            .entry(candidate.package.repository.clone())
            .or_default()
            .push(candidate);
    }
    let candidate_total = candidates.len();
    let repository_total = repositories.len();
    let mut completed = 0usize;
    for (repository, repository_candidates) in repositories {
        let repo_dir = repos_root.join(format!("r-{}", hash_key(&repository)));
        let repo_setup = ensure_git_repo(&repo_dir, &repository, &git_config);
        for candidate in &repository_candidates {
            completed += 1;
            let result = if let Err(error) = &repo_setup {
                let detail = error.to_string();
                unavailable_file_row(
                    candidate,
                    "git-repository-setup-failed",
                    &detail,
                    &mut file_output,
                );
                (
                    "git-repository-setup-failed".to_owned(),
                    "not-checked".into(),
                    "absent".into(),
                    "not-checked".into(),
                    String::new(),
                    ComparisonCounts::default(),
                    String::new(),
                    detail,
                )
            } else {
                process_candidate(
                    candidate,
                    CandidateWorkspace {
                        repo: &repo_dir,
                        git_config: &git_config,
                        temp_root,
                        cargo_home: &cargo_home,
                        target_root: &target_root,
                        fetch_submodules,
                    },
                    &mut file_output,
                )
            };
            let (
                status,
                metadata_check,
                dirty,
                submodule_status,
                submodule_gitlinks,
                counts,
                generated_sha,
                diagnostic,
            ) = result;
            if dirty == "true" {
                dirty_archives += 1;
            }
            *submodule_status_counts
                .entry(submodule_status.clone())
                .or_default() += 1;
            if metadata_check != "match" && status != "source-unavailable" {
                metadata_mismatches += 1;
            }
            *status_counts.entry(status.clone()).or_default() += 1;
            file_totals.files_compared += counts.files_compared;
            file_totals.exact_matches += counts.exact_matches;
            file_totals.line_ending_matches += counts.line_ending_matches;
            file_totals.content_differences += counts.content_differences;
            file_totals.archive_only_files += counts.archive_only_files;
            file_totals.regenerated_only_files += counts.regenerated_only_files;
            file_totals.cargo_generated_entries += counts.cargo_generated_entries;
            candidate_csv_row(
                candidate,
                CandidateReport {
                    status: &status,
                    vcs_dirty: &dirty,
                    metadata_check: &metadata_check,
                    submodule_status: &submodule_status,
                    submodule_gitlinks: &submodule_gitlinks,
                    counts: &counts,
                    generated_sha: &generated_sha,
                    diagnostic: &diagnostic,
                },
                &mut candidate_output,
            );
            if completed == candidate_total
                || completed.is_multiple_of(10)
                || !diagnostic.is_empty()
            {
                println!(
                    "{report_id} progresso: {completed}/{candidate_total}; {} {status}",
                    candidate.package.purl
                );
                let _ = std::io::Write::flush(&mut std::io::stdout());
            }
        }
        let repo_canonical = fs::canonicalize(&repo_dir)?;
        let root_canonical = fs::canonicalize(&repos_root)?;
        require(
            repo_canonical.starts_with(&root_canonical) && repo_canonical != root_canonical,
            "repositório temporário fora do diretório da auditoria",
        )?;
        fs::remove_dir_all(repo_canonical)?;
    }

    fs::create_dir_all(output_dir)?;
    let csv_name = format!("A00-{report_id}-CARGO-UPSTREAM-CONTENT-COMPARISON-{date}.csv");
    let files_name = format!("A00-{report_id}-CARGO-UPSTREAM-CONTENT-FILES-{date}.csv");
    let summary_name = format!("A00-{report_id}-CARGO-UPSTREAM-CONTENT-SUMMARY-{date}.json");
    let csv_path = output_dir.join(&csv_name);
    let files_path = output_dir.join(&files_name);
    let summary_path = output_dir.join(&summary_name);
    fs::write(&csv_path, candidate_output.as_bytes())?;
    fs::write(&files_path, file_output.as_bytes())?;

    let source_matches = status_counts
        .get("source-matches-byte-for-byte")
        .copied()
        .unwrap_or_default()
        + status_counts
            .get("source-matches-after-lf-crlf-normalization")
            .copied()
            .unwrap_or_default();
    let selected_purl = if selected_purls.len() == 1 {
        selected_purls.iter().next().cloned()
    } else {
        None
    };
    let summary = json!({
        "schema": 1,
        "report": format!("A00-{report_id}-CARGO-UPSTREAM-CONTENT-COMPARISON"),
        "date": date,
        "scope": {
            "complete": candidates.len() == 651 && limit.is_none() && selected_purls.is_empty(),
            "registry_archives_in_p225": complete_archive_count,
            "selected_commit_candidates": candidate_total,
            "unique_repositories_consulted": repository_total,
            "partial_limit": limit,
            "selected_purl": selected_purl,
            "selected_purls": selected_purls,
            "fetch_submodules": fetch_submodules
        },
        "method": {
            "source": if fetch_submodules {
                "Fetch and checkout each P225 commit into an isolated temporary Git clone with autocrlf disabled; initialize recursive submodules at their parent gitlink commits using HTTPS-only transport and a disabled hooks path; use Cargo package --no-verify without building or running package code."
            } else {
                "Fetch and checkout each P225 commit into an isolated temporary Git clone with autocrlf disabled; use Cargo package --no-verify to regenerate the archive without building or running package code."
            },
            "comparison": "Compare archive members by relative path; Cargo.toml, Cargo.lock, and .cargo_vcs_info.json are classified as Cargo-generated; remaining files require exact bytes or LF/CRLF-normalized equality.",
            "archive_integrity": "Before processing, every registry .crate SHA-256 is recomputed and required to match both P219 and P231.",
            "archive_safety": "Tar members are listed and checked for path traversal, links, special file types, Windows path hazards, duplicate files, and a 512 MiB expansion cap before extraction into task-specific temporary directories.",
            "execution": "Cargo --no-verify disables the package verification build; no candidate build script or crate code is intentionally executed."
        },
        "counts": {
            "candidate_results": candidate_total,
            "source_contents_match": source_matches,
            "source_contents_differ": status_counts.get("source-content-or-membership-differs").copied().unwrap_or_default(),
            "source_unavailable": status_counts.get("source-unavailable").copied().unwrap_or_default(),
            "source_submodule_unavailable": status_counts.get("source-submodule-unavailable").copied().unwrap_or_default(),
            "cargo_package_failed": status_counts.get("cargo-package-failed").copied().unwrap_or_default(),
            "archive_comparison_failed": status_counts.get("archive-comparison-failed").copied().unwrap_or_default(),
            "other_statuses": status_counts,
            "submodule_statuses": submodule_status_counts,
            "archive_vcs_dirty_true": dirty_archives,
            "regenerated_vcs_metadata_mismatch": metadata_mismatches,
            "source_files_compared": file_totals.files_compared,
            "byte_exact_matches": file_totals.exact_matches,
            "lf_crlf_normalized_matches": file_totals.line_ending_matches,
            "content_differences": file_totals.content_differences,
            "archive_only_source_files": file_totals.archive_only_files,
            "regenerated_only_source_files": file_totals.regenerated_only_files,
            "cargo_generated_entries": file_totals.cargo_generated_entries
        },
        "inputs": {
            "p219": {"file": p219_path.file_name().and_then(|name| name.to_str()).unwrap_or("P219.csv"), "records": p219.rows.len(), "sha256": p219_sha256},
            "p225_nodes": {"file": p225_path.file_name().and_then(|name| name.to_str()).unwrap_or("P225.csv"), "records": p225.rows.len(), "sha256": p225_sha256},
            "p231_source_pins": {"file": p231_path.file_name().and_then(|name| name.to_str()).unwrap_or("P231.csv"), "records": p231.rows.len(), "sha256": p231_sha256}
        },
        "outputs": {
            "candidate_csv": {"file": csv_name, "records": candidate_total, "sha256": sha256(&fs::read(&csv_path)?)},
            "file_csv": {"file": files_name, "records": file_output.lines().count().saturating_sub(1), "sha256": sha256(&fs::read(&files_path)?)}
        },
        "limits": [
            "The comparison excludes Cargo-generated Cargo.toml and Cargo.lock content from source identity; Cargo.toml.orig remains compared as the source manifest.",
            if fetch_submodules { "Git submodules are fetched only when explicitly requested, pinned to parent gitlink SHAs, with HTTPS as the only allowed protocol and hooks disabled." } else { "Git submodule contents are not fetched unless --fetch-submodules is requested; archive-only files may originate from pinned submodules." },
            "Line ending normalization removes CR only when it immediately precedes LF; all other bytes must match.",
            "A source-content match links the archive's non-generated package files to the selected public commit under current Cargo packaging rules; it does not authenticate the publisher or prove legal compliance.",
            "The three commits unavailable in P232 and failures to package/compare remain explicit unresolved statuses; no substitute commit is silently selected.",
            "No tests or candidate builds were run; Gate A00 remains pending."
        ]
    });
    fs::write(&summary_path, serde_json::to_vec_pretty(&summary)?)?;
    println!("{}", csv_path.display());
    println!("{}", files_path.display());
    println!("{}", summary_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_report_preserves_csv_column_order_and_escaping() {
        let candidate = Candidate {
            package: RegistryPackage {
                purl: "pkg".into(),
                name: "name".into(),
                version: "version".into(),
                repository: "repo".into(),
                path_in_vcs: "path".into(),
                commits: Vec::new(),
                pin_basis: "pin".into(),
                archive_sha256: "archive".into(),
                archive_path: PathBuf::new(),
                vcs_metadata: "vcs".into(),
            },
            commit: "commit".into(),
        };
        let counts = ComparisonCounts {
            files_compared: 1,
            exact_matches: 2,
            line_ending_matches: 3,
            content_differences: 4,
            archive_only_files: 5,
            regenerated_only_files: 6,
            cargo_generated_entries: 7,
        };
        let mut output = String::new();
        candidate_csv_row(
            &candidate,
            CandidateReport {
                status: "status",
                vcs_dirty: "dirty",
                metadata_check: "metadata",
                submodule_status: "submodules",
                submodule_gitlinks: "gitlinks",
                counts: &counts,
                generated_sha: "generated",
                diagnostic: "detail, \"quoted\"",
            },
            &mut output,
        );
        assert_eq!(
            output,
            "pkg,name,version,repo,commit,path,pin,submodules,gitlinks,archive,generated,vcs,dirty,metadata,status,1,2,3,4,5,6,7,\"detail, \"\"quoted\"\"\"\n"
        );
    }
}
