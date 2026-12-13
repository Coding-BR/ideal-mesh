use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

type R<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Clone)]
struct Package {
    purl: String,
    name: String,
    version: String,
    node_kind: String,
    cargo_source: String,
    repository_urls: BTreeSet<String>,
    declared_licenses: BTreeSet<String>,
    sha256_hashes: BTreeSet<String>,
}

struct Profile {
    label: String,
    source_file: String,
    source_sha256: String,
    root_purl: String,
    root_name: String,
    root_version: String,
    source_commit: String,
    packages: BTreeMap<String, Package>,
    edges: BTreeSet<(String, String)>,
    direct_dependencies: BTreeSet<String>,
}

#[derive(Default)]
struct Aggregate {
    package: Option<Package>,
    profiles: BTreeSet<String>,
    direct_profiles: BTreeSet<String>,
    incoming_edges: usize,
}

struct Atlas {
    profiles: Vec<Profile>,
    packages: BTreeMap<String, Aggregate>,
    edges: BTreeMap<String, BTreeSet<(String, String)>>,
}

fn require(ok: bool, message: impl Into<String>) -> R<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into().into())
    }
}

fn string<'a>(value: &'a Value, key: &str) -> R<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("campo CycloneDX ausente/inválido: {key}").into())
}

fn property<'a>(component: &'a Value, name: &str) -> Option<&'a str> {
    component["properties"]
        .as_array()?
        .iter()
        .find_map(|entry| {
            (entry["name"].as_str() == Some(name))
                .then(|| entry["value"].as_str())
                .flatten()
        })
}

fn optional_license(component: &Value) -> Option<String> {
    property(component, "cargo:license-declaration")
        .or_else(|| {
            component["licenses"].as_array()?.iter().find_map(|entry| {
                entry["license"]["name"]
                    .as_str()
                    .or_else(|| entry["expression"].as_str())
            })
        })
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
}

fn repository_urls(component: &Value) -> BTreeSet<String> {
    component["externalReferences"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|reference| reference["type"].as_str() == Some("vcs"))
        .filter_map(|reference| reference["url"].as_str())
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
        .collect()
}

fn hashes(component: &Value) -> BTreeSet<String> {
    component["hashes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|hash| hash["alg"].as_str() == Some("SHA-256"))
        .filter_map(|hash| hash["content"].as_str())
        .map(str::to_owned)
        .collect()
}

fn package(component: &Value, is_root: bool) -> R<Package> {
    let purl = string(component, "purl")?.to_owned();
    require(
        component["bom-ref"].as_str() == Some(purl.as_str()),
        format!("bom-ref e purl divergentes em {purl}"),
    )?;
    let cargo_source = property(component, "cargo:source")
        .unwrap_or(if is_root {
            "candidate source"
        } else {
            "unknown"
        })
        .to_owned();
    let node_kind = if is_root {
        "candidate-root"
    } else if cargo_source == "workspace" {
        "workspace"
    } else if cargo_source.starts_with("registry+") {
        "registry"
    } else {
        "other"
    }
    .to_owned();
    let mut declared_licenses = BTreeSet::new();
    if let Some(license) = optional_license(component) {
        declared_licenses.insert(license);
    }
    Ok(Package {
        purl,
        name: string(component, "name")?.to_owned(),
        version: string(component, "version")?.to_owned(),
        node_kind,
        cargo_source,
        repository_urls: repository_urls(component),
        declared_licenses,
        sha256_hashes: hashes(component),
    })
}

fn read_profile(profile_arg: &str) -> R<Profile> {
    let (label, path) = profile_arg
        .split_once('=')
        .ok_or("perfil deve usar o formato PERFIL=SBOM_JSON")?;
    require(!label.trim().is_empty(), "perfil vazio")?;
    let path = PathBuf::from(path);
    let bytes = fs::read(&path)?;
    let document: Value = serde_json::from_slice(&bytes)?;
    require(
        document["bomFormat"].as_str() == Some("CycloneDX")
            && document["specVersion"].as_str() == Some("1.6"),
        format!("SBOM fora do escopo CycloneDX 1.6: {}", path.display()),
    )?;

    let root_component = &document["metadata"]["component"];
    let root = package(root_component, true)?;
    let source_commit = property(root_component, "audit:upstream-commit")
        .unwrap_or_default()
        .to_owned();
    let mut packages = BTreeMap::new();
    packages.insert(root.purl.clone(), root.clone());
    for component in document["components"]
        .as_array()
        .ok_or("lista CycloneDX components inválida")?
    {
        let package = package(component, false)?;
        require(
            packages
                .insert(package.purl.clone(), package.clone())
                .is_none(),
            format!("purl duplicado no SBOM: {}", package.purl),
        )?;
    }

    let mut dependency_records = BTreeMap::<String, BTreeSet<String>>::new();
    for dependency in document["dependencies"]
        .as_array()
        .ok_or("lista CycloneDX dependencies inválida")?
    {
        let from = string(dependency, "ref")?.to_owned();
        require(
            packages.contains_key(&from),
            format!("dependência referencia nó ausente: {from}"),
        )?;
        let mut targets = BTreeSet::new();
        for target in dependency["dependsOn"]
            .as_array()
            .ok_or("lista CycloneDX dependsOn inválida")?
        {
            let target = target
                .as_str()
                .ok_or("referência de dependência inválida")?
                .to_owned();
            require(
                packages.contains_key(&target),
                format!("aresta referencia nó ausente: {from} -> {target}"),
            )?;
            require(
                targets.insert(target.clone()),
                format!("aresta duplicada no SBOM: {from} -> {target}"),
            )?;
        }
        require(
            dependency_records.insert(from.clone(), targets).is_none(),
            format!("registro de dependência duplicado: {from}"),
        )?;
    }
    require(
        dependency_records.len() == packages.len(),
        "lista CycloneDX dependencies não descreve todos os nós",
    )?;

    let direct_dependencies = dependency_records
        .get(&root.purl)
        .cloned()
        .ok_or("SBOM sem registro de dependências da raiz")?;
    let mut edges = BTreeSet::new();
    for (from, targets) in dependency_records {
        for target in targets {
            edges.insert((from.clone(), target));
        }
    }
    let source_file = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("sbom.json")
        .to_owned();
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    Ok(Profile {
        label: label.trim().to_owned(),
        source_file,
        source_sha256: sha256,
        root_purl: root.purl,
        root_name: root.name,
        root_version: root.version,
        source_commit,
        packages,
        edges,
        direct_dependencies,
    })
}

fn merge_package(aggregate: &mut Aggregate, package: &Package, profile: &str) -> R<()> {
    if let Some(existing) = &mut aggregate.package {
        require(
            existing.name == package.name && existing.version == package.version,
            format!("identidade divergente para purl {}", package.purl),
        )?;
        if existing.node_kind == "other" {
            existing.node_kind = package.node_kind.clone();
        }
        if existing.cargo_source == "unknown" {
            existing.cargo_source = package.cargo_source.clone();
        }
        existing
            .repository_urls
            .extend(package.repository_urls.clone());
        existing
            .declared_licenses
            .extend(package.declared_licenses.clone());
        existing.sha256_hashes.extend(package.sha256_hashes.clone());
    } else {
        aggregate.package = Some(package.clone());
    }
    aggregate.profiles.insert(profile.to_owned());
    Ok(())
}

fn aggregate(profiles: Vec<Profile>) -> R<Atlas> {
    let mut packages = BTreeMap::<String, Aggregate>::new();
    let mut all_edges = BTreeMap::new();
    for profile in &profiles {
        for package in profile.packages.values() {
            let aggregate = packages.entry(package.purl.clone()).or_default();
            merge_package(aggregate, package, &profile.label)?;
        }
        for purl in &profile.direct_dependencies {
            packages
                .get_mut(purl)
                .ok_or_else(|| format!("dependência direta não agregada: {purl}"))?
                .direct_profiles
                .insert(profile.label.clone());
        }
        all_edges.insert(profile.label.clone(), profile.edges.clone());
    }
    for profile in &profiles {
        for (_, to) in &profile.edges {
            packages
                .get_mut(to)
                .ok_or_else(|| format!("nó de destino não agregado: {to}"))?
                .incoming_edges += 1;
        }
    }
    Ok(Atlas {
        profiles,
        packages,
        edges: all_edges,
    })
}

fn csv_field(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, ',' | '"' | '\r' | '\n'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn csv_row(values: &[String], output: &mut String) {
    output.push_str(
        &values
            .iter()
            .map(|value| csv_field(value))
            .collect::<Vec<_>>()
            .join(","),
    );
    output.push('\n');
}

fn joined(values: &BTreeSet<String>) -> String {
    values.iter().cloned().collect::<Vec<_>>().join("; ")
}

fn nodes_csv(atlas: &Atlas) -> String {
    let mut output = String::new();
    csv_row(
        &[
            "component_purl",
            "name",
            "version",
            "node_kind",
            "cargo_source",
            "repository_urls",
            "declared_licenses",
            "sha256_hashes",
            "profiles",
            "direct_profiles",
            "profile_count",
            "direct_profile_count",
            "incoming_edge_count_across_profiles",
        ]
        .map(str::to_owned)
        .as_slice(),
        &mut output,
    );
    for aggregate in atlas.packages.values() {
        let Some(package) = &aggregate.package else {
            continue;
        };
        csv_row(
            &[
                package.purl.clone(),
                package.name.clone(),
                package.version.clone(),
                package.node_kind.clone(),
                package.cargo_source.clone(),
                joined(&package.repository_urls),
                joined(&package.declared_licenses),
                joined(&package.sha256_hashes),
                joined(&aggregate.profiles),
                joined(&aggregate.direct_profiles),
                aggregate.profiles.len().to_string(),
                aggregate.direct_profiles.len().to_string(),
                aggregate.incoming_edges.to_string(),
            ],
            &mut output,
        );
    }
    output
}

fn edges_csv(atlas: &Atlas) -> R<String> {
    let mut output = String::new();
    csv_row(
        &[
            "profile",
            "from_purl",
            "from_name",
            "to_purl",
            "to_name",
            "edge_kind",
        ]
        .map(str::to_owned)
        .as_slice(),
        &mut output,
    );
    for profile in &atlas.profiles {
        let profile_edges = atlas
            .edges
            .get(&profile.label)
            .ok_or("arestas de perfil ausentes")?;
        for (from, to) in profile_edges {
            let from_package = profile
                .packages
                .get(from)
                .ok_or_else(|| format!("origem ausente: {from}"))?;
            let to_package = profile
                .packages
                .get(to)
                .ok_or_else(|| format!("destino ausente: {to}"))?;
            let edge_kind = if from == &profile.root_purl {
                "candidate-direct"
            } else {
                "transitive"
            };
            csv_row(
                &[
                    profile.label.clone(),
                    from.clone(),
                    from_package.name.clone(),
                    to.clone(),
                    to_package.name.clone(),
                    edge_kind.to_owned(),
                ],
                &mut output,
            );
        }
    }
    Ok(output)
}

fn repositories_csv(atlas: &Atlas) -> String {
    let mut repositories = BTreeMap::<String, BTreeSet<String>>::new();
    for (purl, aggregate) in &atlas.packages {
        if let Some(package) = &aggregate.package {
            for repository in &package.repository_urls {
                repositories
                    .entry(repository.clone())
                    .or_default()
                    .insert(purl.clone());
            }
        }
    }
    let mut output = String::new();
    csv_row(
        &[
            "repository_url",
            "package_node_count",
            "registry_node_count",
            "workspace_node_count",
            "candidate_root_count",
            "profiles",
            "package_purls",
        ]
        .map(str::to_owned)
        .as_slice(),
        &mut output,
    );
    for (repository, purls) in repositories {
        let mut profile_names = BTreeSet::new();
        let mut registry = 0;
        let mut workspace = 0;
        let mut roots = 0;
        for purl in &purls {
            if let Some(aggregate) = atlas.packages.get(purl) {
                profile_names.extend(aggregate.profiles.clone());
                match aggregate
                    .package
                    .as_ref()
                    .map(|value| value.node_kind.as_str())
                {
                    Some("registry") => registry += 1,
                    Some("workspace") => workspace += 1,
                    Some("candidate-root") => roots += 1,
                    _ => {}
                }
            }
        }
        csv_row(
            &[
                repository,
                purls.len().to_string(),
                registry.to_string(),
                workspace.to_string(),
                roots.to_string(),
                joined(&profile_names),
                joined(&purls),
            ],
            &mut output,
        );
    }
    output
}

fn summary(atlas: &Atlas, date: &str) -> Value {
    let mut profile_summaries = Vec::new();
    let mut unique_repositories = BTreeSet::new();
    let mut total_direct_edges = 0usize;
    let mut total_edges = 0usize;
    let mut associations = 0usize;
    let mut root_count = 0usize;
    let mut missing_repository_associations = 0usize;
    let root_purls: BTreeSet<&str> = atlas
        .profiles
        .iter()
        .map(|profile| profile.root_purl.as_str())
        .collect();
    for profile in &atlas.profiles {
        let edge_count = profile.edges.len();
        let direct_count = profile.direct_dependencies.len();
        let package_count = profile.packages.len().saturating_sub(1);
        total_edges += edge_count;
        total_direct_edges += direct_count;
        associations += package_count;
        root_count += 1;
        missing_repository_associations += profile
            .packages
            .values()
            .filter(|package| package.repository_urls.is_empty())
            .count();
        for package in profile.packages.values() {
            unique_repositories.extend(package.repository_urls.clone());
        }
        profile_summaries.push(json!({
            "profile": profile.label,
            "root_purl": profile.root_purl,
            "root_name": profile.root_name,
            "root_version": profile.root_version,
            "source_commit": profile.source_commit,
            "source_sbom_file": profile.source_file,
            "source_sbom_sha256": profile.source_sha256,
            "component_packages": package_count,
            "candidate_direct_dependencies": direct_count,
            "edge_count": edge_count
        }));
    }
    json!({
        "report": "A00-P228-CYCLONEDX-DEPENDENCY-ATLAS",
        "date": date,
        "source_profiles": profile_summaries,
        "unique_component_purls": atlas.packages.keys().filter(|purl| !root_purls.contains(purl.as_str())).count(),
        "candidate_roots": root_count,
        "package_profile_associations": associations,
        "edge_count_across_profiles": total_edges,
        "candidate_direct_edges": total_direct_edges,
        "transitive_edges": total_edges.saturating_sub(total_direct_edges),
        "repository_urls": unique_repositories.len(),
        "profile_node_associations_without_vcs_url": missing_repository_associations,
        "method": "Aggregate CycloneDX 1.6 component and dependency records; root outgoing edges are candidate-direct.",
        "limits": [
            "This base atlas reads only CycloneDX fields and does not reproduce the manual source-pin or license-path reconciliation in P225.",
            "A VCS URL is an upstream reference, not verification of official status or source provenance.",
            "Graph edges do not prove feature activation, compilation into a binary, symbol reachability, or runtime use.",
            "Archive checksum verification and license-path inventories remain separate evidence in P219/P220."
        ]
    })
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

pub fn run(args: &[String]) -> R<()> {
    require(
        args.len() == 5,
        "uso: atlas cargo OUT_DIR YYYY-MM-DD PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON",
    )?;
    let output_dir = Path::new(&args[0]);
    let date = &args[1];
    require(valid_date(date), "data deve usar o formato YYYY-MM-DD")?;
    let mut profiles = Vec::new();
    let mut labels = BTreeSet::new();
    for profile_arg in &args[2..] {
        let profile = read_profile(profile_arg)?;
        require(
            labels.insert(profile.label.clone()),
            format!("perfil duplicado: {}", profile.label),
        )?;
        profiles.push(profile);
    }
    profiles.sort_by(|left, right| left.label.cmp(&right.label));
    let atlas = aggregate(profiles)?;
    let output_date = date.to_owned();
    fs::create_dir_all(output_dir)?;
    let outputs = [
        (
            format!("A00-P228-CYCLONEDX-DEPENDENCY-NODES-{output_date}.csv"),
            nodes_csv(&atlas),
        ),
        (
            format!("A00-P228-CYCLONEDX-DEPENDENCY-EDGES-{output_date}.csv"),
            edges_csv(&atlas)?,
        ),
        (
            format!("A00-P228-CYCLONEDX-UPSTREAM-REPOSITORIES-{output_date}.csv"),
            repositories_csv(&atlas),
        ),
        (
            format!("A00-P228-CYCLONEDX-DEPENDENCY-SUMMARY-{output_date}.json"),
            format!(
                "{}\n",
                serde_json::to_string_pretty(&summary(&atlas, &output_date))?
            ),
        ),
    ];
    for (name, content) in outputs {
        fs::write(output_dir.join(name), content)?;
    }
    let root_purls: BTreeSet<&str> = atlas
        .profiles
        .iter()
        .map(|profile| profile.root_purl.as_str())
        .collect();
    let component_purl_count = atlas
        .packages
        .keys()
        .filter(|purl| !root_purls.contains(purl.as_str()))
        .count();
    println!(
        "{} purls únicos, {} associações de arestas, {} perfis",
        component_purl_count,
        atlas.edges.values().map(BTreeSet::len).sum::<usize>(),
        atlas.profiles.len()
    );
    Ok(())
}
