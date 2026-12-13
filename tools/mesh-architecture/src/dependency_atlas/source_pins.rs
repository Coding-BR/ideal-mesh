use super::{
    CsvTable, Package, Profile, R, csv_row, indexed_csv, read_csv, read_profile, require,
    valid_date,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct ExpectedNode {
    package: Package,
    profiles: BTreeSet<String>,
    root_profiles: BTreeSet<String>,
}

fn safe_archive_component(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'+'))
}

fn valid_sha1(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn source_commit_candidates(value: &str, purl: &str) -> R<Vec<String>> {
    let commits: Vec<String> = value
        .split(';')
        .map(str::trim)
        .filter(|commit| !commit.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    require(
        !commits.is_empty() && commits.iter().all(|commit| valid_sha1(commit)),
        format!("source_commit inválido no P225 para {purl}"),
    )?;
    Ok(commits)
}

fn archive_member(archive: &Path, member: &str) -> R<Option<Vec<u8>>> {
    let mut command = Command::new("tar");
    let extracted = command.arg("-xOf").arg(archive).arg(member).output()?;
    if extracted.status.success() {
        return Ok(Some(extracted.stdout));
    }

    let mut list = Command::new("tar");
    let listing = list.arg("-tf").arg(archive).output()?;
    require(
        listing.status.success(),
        format!(
            "tar não conseguiu ler archive {}: {}",
            archive
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("crate"),
            String::from_utf8_lossy(&listing.stderr).trim()
        ),
    )?;
    let members = String::from_utf8_lossy(&listing.stdout);
    let dot_member = format!("./{member}");
    require(
        !members
            .lines()
            .any(|line| line == member || line == dot_member),
        format!(
            "tar listou {member}, mas não conseguiu extraí-lo: {}",
            String::from_utf8_lossy(&extracted.stderr).trim()
        ),
    )?;
    Ok(None)
}

fn node_map(table: &CsvTable) -> R<BTreeMap<String, Vec<String>>> {
    let mut nodes = BTreeMap::new();
    for row in &table.rows {
        let purl = table.cell(row, "component_purl")?.to_owned();
        require(!purl.is_empty(), "P225 contém purl vazio")?;
        require(
            nodes.insert(purl.clone(), row.clone()).is_none(),
            format!("P225 contém purl duplicado: {purl}"),
        )?;
    }
    Ok(nodes)
}

fn expected_nodes(profiles: &[Profile]) -> R<BTreeMap<String, ExpectedNode>> {
    let mut nodes = BTreeMap::<String, ExpectedNode>::new();
    for profile in profiles {
        for package in profile.packages.values() {
            let node = nodes
                .entry(package.purl.clone())
                .or_insert_with(|| ExpectedNode {
                    package: package.clone(),
                    profiles: BTreeSet::new(),
                    root_profiles: BTreeSet::new(),
                });
            require(
                node.package.name == package.name && node.package.version == package.version,
                format!("identidade divergente entre perfis para {}", package.purl),
            )?;
            if package.purl != profile.root_purl {
                require(
                    node.package.cargo_source == package.cargo_source,
                    format!("origem Cargo divergente entre perfis para {}", package.purl),
                )?;
            }
            node.profiles.insert(profile.label.clone());
            if package.purl == profile.root_purl {
                node.root_profiles.insert(profile.label.clone());
            }
        }
    }
    Ok(nodes)
}

fn profile_source_commit<'a>(profiles: &'a [Profile], label: &str) -> R<&'a str> {
    profiles
        .iter()
        .find(|profile| profile.label == label)
        .map(|profile| profile.source_commit.as_str())
        .ok_or_else(|| format!("perfil ausente: {label}").into())
}

fn validate_p225_node(p225: &CsvTable, row: &[String], expected: &ExpectedNode) -> R<()> {
    let package = &expected.package;
    let p225_profiles: BTreeSet<String> = p225
        .cell(row, "profiles")?
        .split("; ")
        .filter(|profile| !profile.is_empty())
        .map(str::to_owned)
        .collect();
    require(
        p225_profiles == expected.profiles,
        format!("perfis agregados divergem para {}", package.purl),
    )?;
    require(
        p225.cell(row, "name")? == package.name && p225.cell(row, "version")? == package.version,
        format!("nome/versão divergem no P225 para {}", package.purl),
    )?;
    let expected_kind = if expected.root_profiles.is_empty() {
        package.node_kind.as_str()
    } else {
        "candidate-root"
    };
    require(
        p225.cell(row, "node_kind")? == expected_kind,
        format!("tipo de nó diverge no P225 para {}", package.purl),
    )?;
    if expected.root_profiles.is_empty() {
        require(
            p225.cell(row, "cargo_source")? == package.cargo_source,
            format!("origem Cargo diverge no P225 para {}", package.purl),
        )?;
    }
    require(
        p225.cell(row, "profile_count")?.parse::<usize>()? == expected.profiles.len(),
        format!("contagem de perfis diverge no P225 para {}", package.purl),
    )?;
    Ok(())
}

fn validate_archive_associations(
    node: &ExpectedNode,
    p219: &CsvTable,
    p219_rows: &BTreeMap<(String, String), Vec<String>>,
) -> R<Option<String>> {
    let package = &node.package;
    if package.node_kind == "candidate-root" {
        return Ok(None);
    }
    let mut archive_hash: Option<String> = None;
    for profile in &node.profiles {
        let key = (profile.clone(), package.purl.clone());
        let row = p219_rows
            .get(&key)
            .ok_or_else(|| format!("P219 ausente para {} / {}", key.0, key.1))?;
        require(
            p219.cell(row, "cargo_source")? == package.cargo_source,
            format!("cargo_source P219 diverge para {}", package.purl),
        )?;
        let verification = p219.cell(row, "verification")?;
        let lock_hash = p219.cell(row, "lock_sha256")?;
        let observed_hash = p219.cell(row, "archive_sha256")?;
        if package.node_kind == "registry" {
            require(
                verification == "match" && lock_hash == observed_hash && lock_hash.len() == 64,
                format!("P219 não confirma hash para {} / {}", profile, package.purl),
            )?;
            if let Some(previous) = &archive_hash {
                require(
                    previous == observed_hash,
                    format!("hash P219 diverge entre perfis para {}", package.purl),
                )?;
            } else {
                archive_hash = Some(observed_hash.to_owned());
            }
        } else {
            require(
                package.node_kind == "workspace"
                    && verification == "workspace-source"
                    && lock_hash.is_empty()
                    && observed_hash.is_empty(),
                format!("linha P219 não-registry inesperada para {}", package.purl),
            )?;
        }
    }
    Ok(archive_hash)
}

fn parse_vcs_info(bytes: &[u8], purl: &str) -> R<(String, String)> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|error| format!(".cargo_vcs_info inválido em {purl}: {error}"))?;
    let commit = value["git"]["sha1"]
        .as_str()
        .ok_or_else(|| format!("git.sha1 ausente no metadata de {purl}"))?
        .to_ascii_lowercase();
    require(
        valid_sha1(&commit),
        format!("git.sha1 inválido no metadata de {purl}"),
    )?;
    let path = match value.get("path_in_vcs") {
        Some(Value::String(path)) => path.clone(),
        None => String::new(),
        _ => return Err(format!("path_in_vcs inválido no metadata de {purl}").into()),
    };
    Ok((commit, path))
}

pub(crate) fn run(args: &[String]) -> R<()> {
    require(
        args.len() == 8,
        "uso: atlas cargo-sourcepins OUT_DIR YYYY-MM-DD CARGO_ARCHIVE_DIR PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON P219.csv P225_NODES.csv",
    )?;
    let output_dir = Path::new(&args[0]);
    let date = &args[1];
    require(valid_date(date), "data deve usar o formato YYYY-MM-DD")?;
    let archive_dir = fs::canonicalize(&args[2])?;
    require(archive_dir.is_dir(), "CARGO_ARCHIVE_DIR não é diretório")?;

    let mut profiles = Vec::new();
    let mut labels = BTreeSet::new();
    for profile_arg in &args[3..6] {
        let profile = read_profile(profile_arg)?;
        require(
            labels.insert(profile.label.clone()),
            format!("perfil duplicado: {}", profile.label),
        )?;
        profiles.push(profile);
    }
    profiles.sort_by(|left, right| left.label.cmp(&right.label));

    let p219_path = Path::new(&args[6]);
    let p225_path = Path::new(&args[7]);
    let (p219, p219_sha256) = read_csv(p219_path)?;
    let (p225, p225_sha256) = read_csv(p225_path)?;
    let p219_rows = indexed_csv(&p219, "profile", "component_purl", "P219")?;
    let p225_rows = node_map(&p225)?;
    let expected = expected_nodes(&profiles)?;

    require(
        expected.len() == p225_rows.len(),
        format!(
            "P225 contém {} nós; SBOMs têm {} purls únicos",
            p225_rows.len(),
            expected.len()
        ),
    )?;
    for purl in p225_rows.keys() {
        require(
            expected.contains_key(purl),
            format!("purl extra no P225: {purl}"),
        )?;
    }
    let mut expected_p219_keys = BTreeSet::new();
    for node in expected.values() {
        for profile in &node.profiles {
            if !node.root_profiles.contains(profile) {
                expected_p219_keys.insert((profile.clone(), node.package.purl.clone()));
            }
        }
    }
    require(
        p219_rows.len() == expected_p219_keys.len(),
        format!(
            "P219 tem {} associações; SBOMs esperam {} dependências não-raiz",
            p219_rows.len(),
            expected_p219_keys.len()
        ),
    )?;
    for key in p219_rows.keys() {
        require(
            expected_p219_keys.contains(key),
            format!(
                "associação P219 não presente nos SBOMs: {} / {}",
                key.0, key.1
            ),
        )?;
    }

    let mut output = String::new();
    csv_row(
        &[
            "component_purl".into(),
            "name".into(),
            "version".into(),
            "node_kind".into(),
            "profiles".into(),
            "archive_file".into(),
            "p219_archive_sha256".into(),
            "observed_archive_sha256".into(),
            "archive_sha256_check".into(),
            "archive_vcs_metadata".into(),
            "metadata_git_sha1".into(),
            "p225_source_commit".into(),
            "metadata_commit_check".into(),
            "metadata_path_in_vcs".into(),
            "p225_source_package_path".into(),
            "metadata_path_check".into(),
            "profile_commit_check".into(),
            "source_pin_basis".into(),
            "source_pin_status".into(),
        ],
        &mut output,
    );

    let mut registry_archives = 0usize;
    let mut archive_hash_matches = 0usize;
    let mut vcs_metadata_present = 0usize;
    let mut vcs_metadata_matches = 0usize;
    let mut vcs_metadata_absent = 0usize;
    let mut workspace_sources = 0usize;
    let mut candidate_roots = 0usize;

    for (purl, node) in &expected {
        let row = p225_rows
            .get(purl)
            .ok_or_else(|| format!("nó ausente no P225: {purl}"))?;
        validate_p225_node(&p225, row, node)?;
        let package = &node.package;
        let pin_basis = p225.cell(row, "source_pin_basis")?;
        let pin_status = p225.cell(row, "source_pin_status")?;
        let source_commits = source_commit_candidates(p225.cell(row, "source_commit")?, purl)?;
        let source_commit = source_commits.join("; ");
        let source_path = p225.cell(row, "source_package_path")?;
        let mut archive_file = String::new();
        let mut expected_archive_hash = String::new();
        let mut observed_archive_hash = String::new();
        let mut archive_hash_check = "not-applicable".to_owned();
        let mut metadata_presence = "not-applicable".to_owned();
        let mut metadata_commit = String::new();
        let mut metadata_commit_check = "not-applicable".to_owned();
        let mut metadata_path = String::new();
        let mut metadata_path_check = "not-applicable".to_owned();
        let mut profile_commit_check = "not-applicable".to_owned();

        match package.node_kind.as_str() {
            "registry" => {
                require(
                    safe_archive_component(&package.name)
                        && safe_archive_component(&package.version),
                    format!("nome/versão inseguros para caminho de archive: {purl}"),
                )?;
                archive_file = format!("{}-{}.crate", package.name, package.version);
                let archive_path: PathBuf = archive_dir.join(&archive_file);
                let archive_bytes = fs::read(&archive_path).map_err(|error| {
                    format!("archive ausente/ilegível {}: {error}", archive_file)
                })?;
                observed_archive_hash = format!("{:x}", Sha256::digest(&archive_bytes));
                let p219_hash = validate_archive_associations(node, &p219, &p219_rows)?
                    .ok_or_else(|| format!("archive registry sem checksum P219: {purl}"))?;
                expected_archive_hash = p219_hash;
                require(
                    p225.cell(row, "archive_sha256")? == expected_archive_hash,
                    format!("hash archive P225 diverge de P219 para {purl}"),
                )?;
                require(
                    observed_archive_hash == expected_archive_hash,
                    format!("hash observado do archive diverge para {purl}"),
                )?;
                registry_archives += 1;
                archive_hash_matches += 1;
                archive_hash_check = "match".into();

                let member = format!("{}-{}/.cargo_vcs_info.json", package.name, package.version);
                let metadata = archive_member(&archive_path, &member)?;
                let expects_metadata = pin_basis == ".cargo_vcs_info.json";
                if expects_metadata {
                    require(
                        pin_status == "archive VCS commit",
                        format!("status de pin P225 diverge da base de metadata para {purl}"),
                    )?;
                }
                match (metadata, expects_metadata) {
                    (Some(bytes), true) => {
                        let (commit, path) = parse_vcs_info(&bytes, purl)?;
                        require(
                            source_commits.len() == 1 && commit == source_commits[0],
                            format!("git.sha1 do archive diverge do P225 para {purl}"),
                        )?;
                        require(
                            path == source_path,
                            format!("path_in_vcs do archive diverge do P225 para {purl}"),
                        )?;
                        metadata_presence = "present".into();
                        metadata_commit = commit;
                        metadata_commit_check = "match".into();
                        metadata_path = path;
                        metadata_path_check = "match".into();
                        vcs_metadata_present += 1;
                        vcs_metadata_matches += 1;
                    }
                    (None, false) => {
                        require(
                            pin_status != "archive VCS commit",
                            format!("P225 afirma VCS metadata ausente incorretamente para {purl}"),
                        )?;
                        metadata_presence = "absent".into();
                        metadata_commit_check = "not-verifiable-from-archive".into();
                        metadata_path_check = "not-verifiable-from-archive".into();
                        vcs_metadata_absent += 1;
                    }
                    (Some(_), false) => {
                        return Err(format!(
                            "P225 não aponta .cargo_vcs_info.json presente em {purl}"
                        )
                        .into());
                    }
                    (None, true) => {
                        return Err(format!("P225 aponta metadata ausente em {purl}").into());
                    }
                }
            }
            "workspace" | "candidate-root" => {
                let expected_commit_profiles = if !node.root_profiles.is_empty() {
                    &node.root_profiles
                } else {
                    &node.profiles
                };
                for profile in expected_commit_profiles {
                    require(
                        source_commits.len() == 1
                            && profile_source_commit(&profiles, profile)?
                                .eq_ignore_ascii_case(&source_commits[0]),
                        format!("commit P225 diverge do SBOM do perfil {profile} para {purl}"),
                    )?;
                }
                profile_commit_check = "match".into();
                if !node.root_profiles.is_empty() {
                    require(
                        source_path == "repository root",
                        format!("source_package_path inesperado para raiz {purl}"),
                    )?;
                    candidate_roots += 1;
                } else {
                    require(
                        package.node_kind == "workspace",
                        format!("nó não-registry fora do escopo: {purl}"),
                    )?;
                    metadata_presence = "not-applicable-workspace".into();
                    metadata_commit_check = "profile-commit-match".into();
                    metadata_path_check = "reference-only".into();
                    workspace_sources += 1;
                }
            }
            kind => return Err(format!("node_kind fora do escopo em P225: {kind}").into()),
        }

        csv_row(
            &[
                package.purl.clone(),
                package.name.clone(),
                package.version.clone(),
                if node.root_profiles.is_empty() {
                    package.node_kind.clone()
                } else {
                    "candidate-root".into()
                },
                node.profiles.iter().cloned().collect::<Vec<_>>().join("; "),
                archive_file,
                expected_archive_hash,
                observed_archive_hash,
                archive_hash_check,
                metadata_presence,
                metadata_commit,
                source_commit,
                metadata_commit_check,
                metadata_path,
                source_path.into(),
                metadata_path_check,
                profile_commit_check,
                pin_basis.into(),
                pin_status.into(),
            ],
            &mut output,
        );
    }

    let csv_name = format!("A00-P231-CARGO-ARCHIVE-SOURCE-PINS-{date}.csv");
    let json_name = format!("A00-P231-CARGO-ARCHIVE-SOURCE-PINS-SUMMARY-{date}.json");
    let summary = json!({
        "schema": 1,
        "report": "A00-P231-CARGO-ARCHIVE-SOURCE-PINS",
        "date": date,
        "inputs": {
            "profiles": profiles.iter().map(|profile| json!({
                "profile": profile.label,
                "source_sbom": profile.source_file,
                "source_sbom_sha256": profile.source_sha256,
                "source_commit": profile.source_commit
            })).collect::<Vec<_>>(),
            "p219": {
                "file": p219_path.file_name().and_then(|name| name.to_str()).unwrap_or("P219.csv"),
                "sha256": p219_sha256,
                "records": p219.rows.len()
            },
            "p225_nodes": {
                "file": p225_path.file_name().and_then(|name| name.to_str()).unwrap_or("P225_NODES.csv"),
                "sha256": p225_sha256,
                "records": p225.rows.len()
            },
            "archive_file_requirements": registry_archives
        },
        "outputs": {
            "csv": csv_name,
            "csv_sha256": format!("{:x}", Sha256::digest(output.as_bytes())),
            "csv_records": output.lines().count().saturating_sub(1),
            "summary_json": json_name
        },
        "counts": {
            "unique_purls": expected.len(),
            "registry_archives": registry_archives,
            "archive_sha256_matches_p219_and_p225": archive_hash_matches,
            "archive_vcs_metadata_present": vcs_metadata_present,
            "archive_vcs_metadata_commit_and_path_match_p225": vcs_metadata_matches,
            "archive_vcs_metadata_absent_and_manually_reconciled": vcs_metadata_absent,
            "workspace_sources": workspace_sources,
            "candidate_roots": candidate_roots
        },
        "limits": [
            "For 643 registry archives, this compares .cargo_vcs_info.json in the checksum-matched archive with the commit and path recorded by P225.",
            "The seven registry archives without .cargo_vcs_info.json retain the separate tag/history/content reconciliation basis recorded in P225.",
            "Matching archive metadata proves what the archive declares; it does not verify that commit against the upstream repository tree or authenticate the publisher.",
            "The archive reader invokes the host tar utility and writes no archive members to disk."
        ]
    });

    fs::create_dir_all(output_dir)?;
    fs::write(output_dir.join(&csv_name), output)?;
    fs::write(
        output_dir.join(&json_name),
        format!("{}\n", serde_json::to_string_pretty(&summary)?),
    )?;
    println!("{csv_name}");
    println!("{json_name}");
    Ok(())
}
