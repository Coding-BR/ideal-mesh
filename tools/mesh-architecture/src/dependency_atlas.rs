use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

pub(super) mod source_compare;
pub(super) mod source_pins;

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

fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn short_label(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

fn profile_svg(profile: &Profile, date: &str) -> R<String> {
    const NODE_WIDTH: usize = 250;
    const NODE_HEIGHT: usize = 44;
    const ROW_GAP: usize = 11;
    const COLUMN_GAP: usize = 92;
    const LEFT: usize = 36;
    const TOP: usize = 132;

    let mut adjacency = BTreeMap::<String, Vec<String>>::new();
    for purl in profile.packages.keys() {
        adjacency.insert(purl.clone(), Vec::new());
    }
    for (from, to) in &profile.edges {
        adjacency
            .get_mut(from)
            .ok_or_else(|| format!("origem ausente no grafo SVG: {from}"))?
            .push(to.clone());
    }

    let mut depths = BTreeMap::<String, usize>::new();
    let mut queue = std::collections::VecDeque::new();
    depths.insert(profile.root_purl.clone(), 0);
    queue.push_back(profile.root_purl.clone());
    while let Some(from) = queue.pop_front() {
        let depth = depths[&from];
        for to in &adjacency[&from] {
            if !depths.contains_key(to) {
                depths.insert(to.clone(), depth + 1);
                queue.push_back(to.clone());
            }
        }
    }
    require(
        depths.len() == profile.packages.len(),
        format!(
            "{} nós não alcançáveis a partir da raiz em {}",
            profile.packages.len().saturating_sub(depths.len()),
            profile.label
        ),
    )?;

    let mut layers = BTreeMap::<usize, Vec<String>>::new();
    for (purl, depth) in &depths {
        layers.entry(*depth).or_default().push(purl.clone());
    }
    for nodes in layers.values_mut() {
        nodes.sort();
    }

    let max_depth = *layers.keys().max().ok_or("grafo vazio")?;
    let max_rows = layers.values().map(Vec::len).max().unwrap_or(1);
    let width = LEFT * 2 + (max_depth + 1) * NODE_WIDTH + max_depth * COLUMN_GAP;
    let height = TOP + max_rows * (NODE_HEIGHT + ROW_GAP) + 58;
    let column_step = NODE_WIDTH + COLUMN_GAP;
    let row_step = NODE_HEIGHT + ROW_GAP;
    let mut positions = BTreeMap::<String, (usize, usize)>::new();
    for (depth, nodes) in &layers {
        for (row, purl) in nodes.iter().enumerate() {
            positions.insert(
                purl.clone(),
                (LEFT + depth * column_step, TOP + row * row_step),
            );
        }
    }

    let mut output = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" role=\"img\" aria-labelledby=\"title desc\">\n"
    );
    output.push_str("<title id=\"title\">");
    output.push_str(&xml(&format!(
        "Grafo Cargo: {} {}",
        profile.root_name, profile.root_version
    )));
    output.push_str("</title><desc id=\"desc\">Arestas do SBOM em camadas pela menor distância da raiz. O grafo de resolução não prova uso em runtime.</desc>\n");
    output.push_str("<defs><marker id=\"arrow-direct\" viewBox=\"0 0 8 8\" refX=\"7\" refY=\"4\" markerWidth=\"7\" markerHeight=\"7\" markerUnits=\"userSpaceOnUse\" orient=\"auto\"><path d=\"M0 0L8 4L0 8z\" fill=\"#138579\"/></marker><marker id=\"arrow-transitive\" viewBox=\"0 0 8 8\" refX=\"7\" refY=\"4\" markerWidth=\"7\" markerHeight=\"7\" markerUnits=\"userSpaceOnUse\" orient=\"auto\"><path d=\"M0 0L8 4L0 8z\" fill=\"#8194a3\"/></marker></defs>\n");
    output.push_str(&format!(
        "<rect width=\"100%\" height=\"100%\" fill=\"#f6f8fb\"/><g font-family=\"Arial, sans-serif\" fill=\"#172b3a\">\n<text x=\"36\" y=\"35\" font-size=\"23\" font-weight=\"700\">Grafo de dependências Cargo — {} {}</text>\n<text x=\"36\" y=\"59\" font-size=\"13\">Perfil: {} · {} nós · {} arestas · {} dependências diretas · menor caminho até {} arestas</text>\n<text x=\"36\" y=\"80\" font-size=\"11\" fill=\"#526779\">Source: {} · commit: {} · SBOM SHA-256: {}</text>\n",
        xml(&profile.root_name),
        xml(&profile.root_version),
        xml(&profile.label),
        profile.packages.len(),
        profile.edges.len(),
        profile.direct_dependencies.len(),
        max_depth,
        xml(&profile.source_file),
        xml(&profile.source_commit),
        profile.source_sha256,
    ));
    for depth in layers.keys() {
        let x = LEFT + depth * column_step;
        output.push_str(&format!(
            "<text x=\"{x}\" y=\"112\" font-size=\"12\" font-weight=\"700\" fill=\"#526779\">Nível {depth}</text>\n"
        ));
    }

    output.push_str("<g fill=\"none\" stroke-linecap=\"round\">\n");
    for (from, to) in &profile.edges {
        let (from_x, from_y) = positions
            .get(from)
            .ok_or_else(|| format!("posição ausente para {from}"))?;
        let (to_x, to_y) = positions
            .get(to)
            .ok_or_else(|| format!("posição ausente para {to}"))?;
        let start_x = *from_x + NODE_WIDTH;
        let start_y = *from_y + NODE_HEIGHT / 2;
        let end_x = to_x.saturating_sub(4);
        let end_y = *to_y + NODE_HEIGHT / 2;
        let control_x = (start_x + end_x) / 2;
        let direct = from == &profile.root_purl;
        let (color, opacity, stroke_width, class, marker) = if direct {
            ("#138579", "0.78", "1.8", "direct", "arrow-direct")
        } else {
            ("#8194a3", "0.30", "0.8", "transitive", "arrow-transitive")
        };
        output.push_str(&format!(
            "<path class=\"edge {class}\" d=\"M {start_x} {start_y} C {control_x} {start_y}, {control_x} {end_y}, {end_x} {end_y}\" stroke=\"{color}\" stroke-opacity=\"{opacity}\" stroke-width=\"{stroke_width}\" marker-end=\"url(#{marker})\"/>\n"
        ));
    }
    output.push_str("</g>\n");

    for (purl, package) in &profile.packages {
        let (x, y) = positions
            .get(purl)
            .ok_or_else(|| format!("posição ausente para {purl}"))?;
        let direct = profile.direct_dependencies.contains(purl);
        let (fill, base_stroke) = match package.node_kind.as_str() {
            "candidate-root" => ("#dce8f2", "#274b64"),
            "workspace" => ("#fff0d8", "#aa6d20"),
            "registry" => ("#ffffff", "#91a2af"),
            _ => ("#f0ebf7", "#78658d"),
        };
        let stroke = if direct { "#138579" } else { base_stroke };
        let stroke_width = if direct { "2.3" } else { "1.1" };
        let relationship = if package.purl == profile.root_purl {
            "raiz do perfil"
        } else if direct {
            "dependência direta"
        } else {
            "dependência transitiva"
        };
        let label = short_label(&package.name, 34);
        output.push_str(&format!(
            "<g class=\"node\"><title>{} · {} · {} · {}</title><rect x=\"{x}\" y=\"{y}\" width=\"{NODE_WIDTH}\" height=\"{NODE_HEIGHT}\" rx=\"6\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{stroke_width}\"/><text x=\"{}\" y=\"{}\" font-size=\"12\" font-weight=\"700\">{}</text><text x=\"{}\" y=\"{}\" font-size=\"10\" fill=\"#526779\">{} · {}</text></g>\n",
            xml(purl),
            xml(relationship),
            xml(&package.cargo_source),
            xml(&joined(&package.repository_urls)),
            x + 10,
            y + 17,
            xml(&label),
            x + 10,
            y + 34,
            xml(&package.version),
            xml(&package.node_kind),
        ));
    }

    let legend_y = height - 20;
    output.push_str(&format!(
        "<g font-family=\"Arial, sans-serif\" font-size=\"11\" fill=\"#43596a\"><text x=\"36\" y=\"{legend_y}\">Camadas = menor distância em arestas da raiz</text><text x=\"430\" y=\"{legend_y}\" fill=\"#138579\">■ Direta</text><text x=\"520\" y=\"{legend_y}\">□ Registry</text><text x=\"630\" y=\"{legend_y}\" fill=\"#aa6d20\">□ Workspace</text><text x=\"755\" y=\"{legend_y}\" fill=\"#274b64\">□ Raiz</text><text x=\"840\" y=\"{legend_y}\">— Transitiva</text><text x=\"985\" y=\"{legend_y}\">Seta = depende de</text><text x=\"1145\" y=\"{legend_y}\">Gerado em {}</text></g>\n</g></svg>\n",
        xml(date)
    ));
    Ok(output)
}

fn filename_slug(value: &str) -> String {
    let mut output = String::new();
    let mut separator = false;
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() {
            if separator && !output.is_empty() {
                output.push('-');
            }
            output.push(char::from(byte.to_ascii_lowercase()));
            separator = false;
        } else {
            separator = true;
        }
    }
    output
}

pub fn run_svg(args: &[String]) -> R<()> {
    require(
        args.len() == 5,
        "uso: atlas cargo-svg OUT_DIR YYYY-MM-DD PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON",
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
    let mut slugs = BTreeSet::new();
    let mut outputs = Vec::new();
    for profile in &profiles {
        let slug = filename_slug(&profile.label);
        require(!slug.is_empty(), "perfil sem slug de arquivo")?;
        require(
            slugs.insert(slug.clone()),
            format!("slug duplicado: {slug}"),
        )?;
        outputs.push((
            format!("A00-P229-DEPENDENCY-GRAPH-{slug}-{date}.svg"),
            profile_svg(profile, date)?,
        ));
    }
    fs::create_dir_all(output_dir)?;
    for (filename, content) in outputs {
        fs::write(output_dir.join(&filename), content)?;
        println!("{filename}");
    }
    Ok(())
}

struct CsvTable {
    columns: BTreeMap<String, usize>,
    rows: Vec<Vec<String>>,
}

impl CsvTable {
    fn cell<'a>(&self, row: &'a [String], name: &str) -> R<&'a str> {
        let index = self
            .columns
            .get(name)
            .ok_or_else(|| format!("coluna CSV ausente: {name}"))?;
        row.get(*index)
            .map(String::as_str)
            .ok_or_else(|| format!("campo CSV ausente: {name}").into())
    }
}

fn parse_csv(bytes: &[u8]) -> R<CsvTable> {
    let text = std::str::from_utf8(bytes)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let bytes = text.as_bytes();
    let mut records = Vec::<Vec<String>>::new();
    let mut row = Vec::<String>::new();
    let mut field = Vec::<u8>::new();
    let mut quoted = false;
    let mut quote_closed = false;
    let mut index = 0;

    while index < bytes.len() {
        let byte = bytes[index];
        if quoted {
            if byte == b'"' {
                if bytes.get(index + 1) == Some(&b'"') {
                    field.push(b'"');
                    index += 2;
                } else {
                    quoted = false;
                    quote_closed = true;
                    index += 1;
                }
            } else {
                field.push(byte);
                index += 1;
            }
            continue;
        }

        match byte {
            b'"' => {
                require(
                    field.is_empty() && !quote_closed,
                    "aspas em posição inválida no CSV",
                )?;
                quoted = true;
                index += 1;
            }
            b',' => {
                row.push(String::from_utf8(std::mem::take(&mut field))?);
                quote_closed = false;
                index += 1;
            }
            b'\r' | b'\n' => {
                if byte == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
                    index += 1;
                }
                index += 1;
                if !row.is_empty() || !field.is_empty() || quote_closed {
                    row.push(String::from_utf8(std::mem::take(&mut field))?);
                    records.push(std::mem::take(&mut row));
                }
                quote_closed = false;
            }
            _ => {
                require(!quote_closed, "conteúdo após fechamento de aspas CSV")?;
                field.push(byte);
                index += 1;
            }
        }
    }
    require(!quoted, "campo CSV entre aspas não foi fechado")?;
    if !row.is_empty() || !field.is_empty() || quote_closed {
        row.push(String::from_utf8(field)?);
        records.push(row);
    }
    require(!records.is_empty(), "CSV sem cabeçalho")?;

    let headers = records.remove(0);
    let mut columns = BTreeMap::new();
    for (index, header) in headers.iter().enumerate() {
        require(!header.trim().is_empty(), "nome de coluna CSV vazio")?;
        require(
            columns.insert(header.clone(), index).is_none(),
            format!("coluna CSV duplicada: {header}"),
        )?;
    }
    for (row_number, row) in records.iter().enumerate() {
        require(
            row.len() == headers.len(),
            format!(
                "registro CSV {} tem {} campos; esperado {}",
                row_number + 2,
                row.len(),
                headers.len()
            ),
        )?;
    }
    Ok(CsvTable {
        columns,
        rows: records,
    })
}

fn read_csv(path: &Path) -> R<(CsvTable, String)> {
    let bytes = fs::read(path)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    Ok((parse_csv(&bytes)?, digest))
}

fn indexed_csv(
    table: &CsvTable,
    profile_column: &str,
    purl_column: &str,
    description: &str,
) -> R<BTreeMap<(String, String), Vec<String>>> {
    let mut indexed = BTreeMap::new();
    for row in &table.rows {
        let key = (
            table.cell(row, profile_column)?.to_owned(),
            table.cell(row, purl_column)?.to_owned(),
        );
        require(
            !key.0.is_empty() && !key.1.is_empty(),
            format!("chave vazia em {description}"),
        )?;
        require(
            indexed.insert(key.clone(), row.clone()).is_none(),
            format!("registro duplicado em {description}: {} / {}", key.0, key.1),
        )?;
    }
    Ok(indexed)
}

#[derive(Default)]
struct EvidenceCounts {
    associations: usize,
    registry_archives: usize,
    checksum_matches: usize,
    workspace_dependencies: usize,
    candidate_roots: usize,
    license_path_associations: usize,
    notice_path_associations: usize,
    no_license_or_notice_paths: usize,
}

fn evidence_reconciliation(
    profiles: &[Profile],
    p219: &CsvTable,
    p220: &CsvTable,
) -> R<(String, Value)> {
    let p219_rows = indexed_csv(p219, "profile", "component_purl", "P219")?;
    let p220_rows = indexed_csv(p220, "profile", "component_purl", "P220")?;
    let mut associations = BTreeMap::<(String, String), (&Profile, &Package)>::new();
    let mut external_associations = BTreeSet::new();

    for profile in profiles {
        for package in profile.packages.values() {
            let key = (profile.label.clone(), package.purl.clone());
            if package.purl != profile.root_purl {
                external_associations.insert(key.clone());
            }
            require(
                associations
                    .insert(key.clone(), (profile, package))
                    .is_none(),
                format!("associação duplicada no SBOM: {} / {}", key.0, key.1),
            )?;
        }
    }

    require(
        p219_rows.len() == external_associations.len(),
        format!(
            "P219 tem {} registros; SBOMs têm {} componentes externos por perfil",
            p219_rows.len(),
            external_associations.len()
        ),
    )?;
    require(
        p220_rows.len() == associations.len(),
        format!(
            "P220 tem {} registros; SBOMs têm {} associações incluindo raízes",
            p220_rows.len(),
            associations.len()
        ),
    )?;
    for key in p219_rows.keys() {
        require(
            external_associations.contains(key),
            format!(
                "P219 contém componente ausente dos SBOMs: {} / {}",
                key.0, key.1
            ),
        )?;
    }
    for key in p220_rows.keys() {
        require(
            associations.contains_key(key),
            format!(
                "P220 contém componente ausente dos SBOMs: {} / {}",
                key.0, key.1
            ),
        )?;
    }

    let mut output = String::new();
    csv_row(
        &[
            "profile".into(),
            "component_purl".into(),
            "name".into(),
            "version".into(),
            "relationship".into(),
            "node_kind".into(),
            "cargo_source".into(),
            "cyclonedx_vcs_urls".into(),
            "cyclonedx_declared_licenses".into(),
            "cyclonedx_sha256_hashes".into(),
            "p219_lock_sha256".into(),
            "p219_archive_sha256".into(),
            "p219_verification".into(),
            "p220_scope".into(),
            "p220_source".into(),
            "p220_declared_license".into(),
            "p220_license_paths".into(),
            "p220_notice_or_attribution_paths".into(),
            "p220_sha256".into(),
            "p220_inventory_method".into(),
            "p220_inventory_status".into(),
            "p219_archive_check".into(),
            "p220_join_check".into(),
        ],
        &mut output,
    );

    let mut counts = EvidenceCounts::default();
    let mut profile_counts = Vec::new();
    for profile in profiles {
        let mut per_profile = EvidenceCounts::default();
        for package in profile.packages.values() {
            let key = (profile.label.clone(), package.purl.clone());
            let is_root = package.purl == profile.root_purl;
            let direct = profile.direct_dependencies.contains(&package.purl);
            let relationship = if is_root {
                "candidate-root"
            } else if direct {
                "direct"
            } else {
                "transitive"
            };

            let (p219_lock, p219_archive, p219_verification, p219_check) = if let Some(row) =
                p219_rows.get(&key)
            {
                let source = p219.cell(row, "cargo_source")?;
                require(
                    source == package.cargo_source,
                    format!("origem Cargo P219 diverge do SBOM em {}", package.purl),
                )?;
                let lock = p219.cell(row, "lock_sha256")?;
                let archive = p219.cell(row, "archive_sha256")?;
                let verification = p219.cell(row, "verification")?;
                if source.starts_with("registry+") {
                    require(
                        verification == "match"
                            && !lock.is_empty()
                            && lock == archive
                            && package.sha256_hashes.contains(lock),
                        format!(
                            "hash registry não confere para {} / {}",
                            profile.label, package.purl
                        ),
                    )?;
                    per_profile.registry_archives += 1;
                    per_profile.checksum_matches += 1;
                    (lock, archive, verification, "match")
                } else if source == "workspace" {
                    require(
                        verification == "workspace-source" && lock.is_empty() && archive.is_empty(),
                        format!("registro workspace P219 inválido para {}", package.purl),
                    )?;
                    per_profile.workspace_dependencies += 1;
                    (lock, archive, verification, "workspace-source")
                } else {
                    return Err(format!(
                        "origem P219 fora do escopo para {}: {source}",
                        package.purl
                    )
                    .into());
                }
            } else {
                require(
                    is_root,
                    format!("P219 ausente para {} / {}", profile.label, package.purl),
                )?;
                per_profile.candidate_roots += 1;
                ("", "", "not-applicable-root", "not-applicable-root")
            };

            let p220_row = p220_rows
                .get(&key)
                .ok_or_else(|| format!("P220 ausente para {} / {}", profile.label, package.purl))?;
            let scope = p220.cell(p220_row, "scope")?;
            let source = p220.cell(p220_row, "source")?;
            let declared_license = p220.cell(p220_row, "declared_license")?;
            let license_paths = p220.cell(p220_row, "license_paths")?;
            let notice_paths = p220.cell(p220_row, "notice_or_attribution_paths")?;
            let inventory_sha = p220.cell(p220_row, "sha256")?;
            let inventory_method = p220.cell(p220_row, "inventory_method")?;
            let inventory_status = p220.cell(p220_row, "inventory_status")?;
            let (expected_scope, expected_source) = if is_root {
                ("root", "workspace-root")
            } else if package.cargo_source.starts_with("registry+") {
                ("dependency", "registry")
            } else if package.cargo_source == "workspace" {
                ("dependency", "workspace")
            } else {
                return Err(
                    format!("origem CycloneDX fora do escopo para {}", package.purl).into(),
                );
            };
            require(
                scope == expected_scope && source == expected_source,
                format!(
                    "escopo/origem P220 diverge para {} / {}",
                    profile.label, package.purl
                ),
            )?;
            if source == "registry" {
                require(
                    !inventory_sha.is_empty() && inventory_sha == p219_archive,
                    format!("hash P220 diverge de P219 para {}", package.purl),
                )?;
            } else {
                require(
                    inventory_sha.is_empty(),
                    format!("hash de archive inesperado para {}", package.purl),
                )?;
            }
            if !license_paths.trim().is_empty() {
                per_profile.license_path_associations += 1;
            }
            if !notice_paths.trim().is_empty() {
                per_profile.notice_path_associations += 1;
            }
            if license_paths.trim().is_empty() && notice_paths.trim().is_empty() {
                per_profile.no_license_or_notice_paths += 1;
            }
            per_profile.associations += 1;

            csv_row(
                &[
                    profile.label.clone(),
                    package.purl.clone(),
                    package.name.clone(),
                    package.version.clone(),
                    relationship.into(),
                    package.node_kind.clone(),
                    package.cargo_source.clone(),
                    joined(&package.repository_urls),
                    joined(&package.declared_licenses),
                    joined(&package.sha256_hashes),
                    p219_lock.into(),
                    p219_archive.into(),
                    p219_verification.into(),
                    scope.into(),
                    source.into(),
                    declared_license.into(),
                    license_paths.into(),
                    notice_paths.into(),
                    inventory_sha.into(),
                    inventory_method.into(),
                    inventory_status.into(),
                    p219_check.into(),
                    "match".into(),
                ],
                &mut output,
            );
        }
        counts.associations += per_profile.associations;
        counts.registry_archives += per_profile.registry_archives;
        counts.checksum_matches += per_profile.checksum_matches;
        counts.workspace_dependencies += per_profile.workspace_dependencies;
        counts.candidate_roots += per_profile.candidate_roots;
        counts.license_path_associations += per_profile.license_path_associations;
        counts.notice_path_associations += per_profile.notice_path_associations;
        counts.no_license_or_notice_paths += per_profile.no_license_or_notice_paths;
        profile_counts.push(json!({
            "profile": profile.label,
            "associations": per_profile.associations,
            "registry_archives": per_profile.registry_archives,
            "checksum_matches": per_profile.checksum_matches,
            "workspace_dependencies": per_profile.workspace_dependencies,
            "candidate_roots": per_profile.candidate_roots,
            "license_path_associations": per_profile.license_path_associations,
            "notice_path_associations": per_profile.notice_path_associations,
            "no_license_or_notice_paths": per_profile.no_license_or_notice_paths
        }));
    }
    let summary = json!({
        "schema": 1,
        "report": "A00-P230-CARGO-EVIDENCE-RECONCILIATION",
        "counts": {
            "associations": counts.associations,
            "registry_archives": counts.registry_archives,
            "checksum_matches": counts.checksum_matches,
            "workspace_dependencies": counts.workspace_dependencies,
            "candidate_roots": counts.candidate_roots,
            "license_path_associations": counts.license_path_associations,
            "notice_path_associations": counts.notice_path_associations,
            "no_license_or_notice_paths": counts.no_license_or_notice_paths
        },
        "profiles": profile_counts,
        "limits": [
            "This join validates CycloneDX component identities, P219 registry archive checksums, and P220 archive/workspace legal-path inventories.",
            "It does not reproduce P225 upstream repository-root normalization, 643 archive-declared VCS commits, or source-package-path reconciliation.",
            "Path inventories do not state legal obligations or grant a distribution-rights conclusion."
        ]
    });
    Ok((output, summary))
}

pub fn run_evidence(args: &[String]) -> R<()> {
    require(
        args.len() == 7,
        "uso: atlas cargo-evidence OUT_DIR YYYY-MM-DD PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON P219.csv P220.csv",
    )?;
    let output_dir = Path::new(&args[0]);
    let date = &args[1];
    require(valid_date(date), "data deve usar o formato YYYY-MM-DD")?;

    let mut profiles = Vec::new();
    let mut labels = BTreeSet::new();
    for profile_arg in &args[2..5] {
        let profile = read_profile(profile_arg)?;
        require(
            labels.insert(profile.label.clone()),
            format!("perfil duplicado: {}", profile.label),
        )?;
        profiles.push(profile);
    }
    profiles.sort_by(|left, right| left.label.cmp(&right.label));
    let p219_path = Path::new(&args[5]);
    let p220_path = Path::new(&args[6]);
    let (p219, p219_sha256) = read_csv(p219_path)?;
    let (p220, p220_sha256) = read_csv(p220_path)?;
    let (csv, mut summary) = evidence_reconciliation(&profiles, &p219, &p220)?;

    let csv_name = format!("A00-P230-CARGO-EVIDENCE-RECONCILIATION-{date}.csv");
    let json_name = format!("A00-P230-CARGO-EVIDENCE-RECONCILIATION-SUMMARY-{date}.json");
    summary["date"] = json!(date);
    summary["inputs"] = json!({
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
        "p220": {
            "file": p220_path.file_name().and_then(|name| name.to_str()).unwrap_or("P220.csv"),
            "sha256": p220_sha256,
            "records": p220.rows.len()
        }
    });
    summary["outputs"] = json!({
        "csv": csv_name,
        "csv_sha256": format!("{:x}", Sha256::digest(csv.as_bytes())),
        "csv_records": csv.lines().count().saturating_sub(1),
        "summary_json": json_name
    });

    fs::create_dir_all(output_dir)?;
    fs::write(output_dir.join(&csv_name), csv)?;
    fs::write(
        output_dir.join(&json_name),
        format!("{}\n", serde_json::to_string_pretty(&summary)?),
    )?;
    println!("{csv_name}");
    println!("{json_name}");
    Ok(())
}
