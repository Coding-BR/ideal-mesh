use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

type R<T> = Result<T, Box<dyn std::error::Error>>;
type LockKey = (String, String, Option<String>);

#[derive(Clone)]
struct Package {
    id: String,
    name: String,
    version: String,
    source: Option<String>,
    license: Option<String>,
    license_file: Option<String>,
    repository: Option<String>,
    workspace_member: bool,
}

struct Options {
    manifest: PathBuf,
    package: String,
    target: String,
    no_default_features: bool,
    features: BTreeSet<String>,
    output: Option<PathBuf>,
}

struct Graph {
    root: String,
    nodes: BTreeMap<String, Package>,
    edges: BTreeSet<(String, String)>,
}

fn require(ok: bool, msg: impl Into<String>) -> R<()> {
    if ok { Ok(()) } else { Err(msg.into().into()) }
}

fn string<'a>(value: &'a Value, key: &str) -> R<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("metadado Cargo ausente ou inválido: {key}").into())
}

fn optional_string(value: &Value, key: &str) -> Option<String> {
    value[key]
        .as_str()
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn parse_options(args: &[String]) -> R<Options> {
    require(
        args.len() >= 3,
        "uso: sbom cargo MANIFEST PACKAGE@VERSION TARGET [--no-default-features] [--features LIST] [--output FILE]",
    )?;
    let mut options = Options {
        manifest: PathBuf::from(&args[0]),
        package: args[1].clone(),
        target: args[2].clone(),
        no_default_features: false,
        features: BTreeSet::new(),
        output: None,
    };
    require(
        options
            .package
            .split_once('@')
            .is_some_and(|(name, version)| !name.is_empty() && !version.is_empty()),
        "PACKAGE deve usar o formato nome@versão",
    )?;
    let mut index = 3;
    while index < args.len() {
        match args[index].as_str() {
            "--no-default-features" => options.no_default_features = true,
            "--features" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or("--features exige uma lista separada por vírgulas")?;
                for feature in value.split(',').map(str::trim) {
                    require(!feature.is_empty(), "lista --features contém item vazio")?;
                    options.features.insert(feature.to_owned());
                }
            }
            "--output" => {
                index += 1;
                let value = args.get(index).ok_or("--output exige um caminho")?;
                options.output = Some(PathBuf::from(value));
            }
            other => return Err(format!("opção SBOM desconhecida: {other}").into()),
        }
        index += 1;
    }
    Ok(options)
}

fn command_output(command: &mut Command, label: &str) -> R<Vec<u8>> {
    let output = command.output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{label} falhou: {}", stderr.trim()).into());
    }
    Ok(output.stdout)
}

fn metadata_features(options: &Options) -> R<Vec<String>> {
    let package = options
        .package
        .split_once('@')
        .ok_or("pacote sem versão")?
        .0;
    Ok(options
        .features
        .iter()
        .map(|feature| {
            if feature.contains('/') {
                feature.clone()
            } else {
                format!("{package}/{feature}")
            }
        })
        .collect())
}

fn cargo_metadata(manifest: &Path, options: &Options) -> R<Value> {
    let cwd = manifest.parent().ok_or("manifest sem diretório pai")?;
    let mut command = Command::new("cargo");
    command
        .current_dir(cwd)
        .arg("metadata")
        .arg("--offline")
        .arg("--locked")
        .arg("--manifest-path")
        .arg(manifest)
        .arg("--format-version")
        .arg("1");
    if options.no_default_features {
        command.arg("--no-default-features");
    }
    let features = metadata_features(options)?;
    if !features.is_empty() {
        command.arg("--features").arg(features.join(","));
    }
    let output = command_output(&mut command, "cargo metadata --offline --locked")?;
    Ok(serde_json::from_slice(&output)?)
}

fn package_catalog(metadata: &Value) -> R<(PathBuf, BTreeMap<String, Vec<Package>>)> {
    let workspace_root = PathBuf::from(string(metadata, "workspace_root")?);
    let workspace_members: BTreeSet<String> = metadata["workspace_members"]
        .as_array()
        .ok_or("workspace_members inválido em cargo metadata")?
        .iter()
        .map(|id| {
            id.as_str()
                .map(str::to_owned)
                .ok_or_else(|| "workspace member inválido".into())
        })
        .collect::<R<_>>()?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("packages inválido em cargo metadata")?;
    let mut catalog: BTreeMap<String, Vec<Package>> = BTreeMap::new();
    for value in packages {
        let id = string(value, "id")?.to_owned();
        let name = string(value, "name")?.to_owned();
        let version = string(value, "version")?.to_owned();
        let key = package_key(&name, &version);
        catalog.entry(key).or_default().push(Package {
            id: id.clone(),
            name,
            version,
            source: optional_string(value, "source"),
            license: optional_string(value, "license"),
            license_file: optional_string(value, "license_file"),
            repository: optional_string(value, "repository"),
            workspace_member: workspace_members.contains(&id),
        });
    }
    Ok((workspace_root, catalog))
}

fn package_key(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

fn git(root: &Path, args: &[&str]) -> R<String> {
    let output = command_output(
        Command::new("git")
            .current_dir(root)
            .arg("-c")
            .arg("core.autocrlf=true")
            .args(args),
        "git",
    )?;
    Ok(String::from_utf8(output)?.trim().to_owned())
}

fn rustc_host(workspace_root: &Path) -> R<String> {
    let output = command_output(
        Command::new("rustc").current_dir(workspace_root).arg("-vV"),
        "rustc -vV",
    )?;
    let details = String::from_utf8(output)?;
    details
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .ok_or_else(|| "rustc -vV não informou o host de build".into())
}

fn normalized_lockfile_hash(path: &Path) -> R<String> {
    let bytes = fs::read(path)?;
    let mut normalized = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\r' if bytes.get(index + 1) == Some(&b'\n') => {
                normalized.push(b'\n');
                index += 2;
            }
            b'\r' => return Err("Cargo.lock contém CR isolado; hash LF não definido".into()),
            byte => {
                normalized.push(byte);
                index += 1;
            }
        }
    }
    Ok(format!("{:x}", Sha256::digest(normalized)))
}

fn quoted_toml_string(value: &str) -> R<String> {
    require(
        value.starts_with('"') && value.ends_with('"') && value.len() >= 2,
        format!("string Cargo.lock inesperada: {value}"),
    )?;
    let inner = &value[1..value.len() - 1];
    require(
        !inner.contains('\\'),
        "escape TOML não esperado em campo de identidade do Cargo.lock",
    )?;
    Ok(inner.to_owned())
}

fn add_lock_package(
    fields: &BTreeMap<String, String>,
    packages: &mut BTreeMap<LockKey, Option<String>>,
) -> R<()> {
    let name = fields.get("name").ok_or("package do Cargo.lock sem name")?;
    let version = fields
        .get("version")
        .ok_or("package do Cargo.lock sem version")?;
    let source = fields.get("source").cloned();
    let checksum = fields.get("checksum").cloned();
    if let Some(value) = &checksum {
        require(
            value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()),
            format!("checksum inválido no Cargo.lock para {name}@{version}"),
        )?;
    }
    let key = (name.clone(), version.clone(), source);
    require(
        packages.insert(key, checksum).is_none(),
        format!("package duplicado no Cargo.lock: {name}@{version}"),
    )
}

fn parse_lockfile(path: &Path) -> R<BTreeMap<LockKey, Option<String>>> {
    let content = String::from_utf8(fs::read(path)?)?;
    parse_lockfile_content(&content)
}

fn parse_lockfile_content(content: &str) -> R<BTreeMap<LockKey, Option<String>>> {
    let mut packages = BTreeMap::new();
    let mut current: Option<BTreeMap<String, String>> = None;
    let mut inside_dependencies = false;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[package]]" {
            if let Some(fields) = current.take() {
                add_lock_package(&fields, &mut packages)?;
            }
            current = Some(BTreeMap::new());
            inside_dependencies = false;
            continue;
        }
        if line.starts_with('[') {
            if let Some(fields) = current.take() {
                add_lock_package(&fields, &mut packages)?;
            }
            inside_dependencies = false;
            continue;
        }
        let Some(fields) = current.as_mut() else {
            continue;
        };
        if inside_dependencies {
            if line.ends_with(']') {
                inside_dependencies = false;
            }
            continue;
        }
        if let Some(value) = line.strip_prefix("dependencies = ") {
            inside_dependencies = !value.ends_with(']');
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("linha Cargo.lock não reconhecida: {line}"))?;
        let key = key.trim();
        require(
            matches!(key, "name" | "version" | "source" | "checksum" | "replace"),
            format!("campo inesperado no package do Cargo.lock: {key}"),
        )?;
        if key == "replace" {
            continue;
        }
        let value = quoted_toml_string(value.trim())?;
        require(
            fields.insert(key.to_owned(), value).is_none(),
            format!("campo duplicado no package do Cargo.lock: {key}"),
        )?;
    }
    if let Some(fields) = current {
        add_lock_package(&fields, &mut packages)?;
    }
    require(!packages.is_empty(), "Cargo.lock sem packages")?;
    Ok(packages)
}

fn parse_tree_package(line: &str) -> R<(usize, String, String)> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    require(
        digits > 0,
        format!("prefixo de depth inválido em cargo tree: {line}"),
    )?;
    let depth = line[..digits].parse::<usize>()?;
    let display = line[digits..].trim();
    let mut words = display.split_whitespace();
    let name = words
        .next()
        .ok_or_else(|| format!("pacote ausente em cargo tree: {line}"))?;
    let version = words
        .next()
        .ok_or_else(|| format!("versão ausente em cargo tree: {line}"))?
        .strip_prefix('v')
        .ok_or_else(|| format!("versão sem prefixo v em cargo tree: {line}"))?;
    require(
        !name.is_empty() && !version.is_empty(),
        format!("pacote sem nome/versão em cargo tree: {line}"),
    )?;
    Ok((depth, name.to_owned(), version.to_owned()))
}

fn cargo_tree(manifest: &Path, options: &Options) -> R<Vec<u8>> {
    let mut command = Command::new("cargo");
    command
        .current_dir(manifest.parent().ok_or("manifest sem diretório pai")?)
        .arg("tree")
        .arg("--offline")
        .arg("--locked")
        .arg("--manifest-path")
        .arg(manifest)
        .arg("--package")
        .arg(&options.package)
        .arg("--target")
        .arg(&options.target)
        .arg("--edges")
        .arg("normal,build")
        .arg("--prefix")
        .arg("depth")
        .arg("--format")
        .arg("{p}")
        .arg("--color")
        .arg("never");
    if options.no_default_features {
        command.arg("--no-default-features");
    }
    if !options.features.is_empty() {
        command.arg("--features").arg(
            options
                .features
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    command_output(&mut command, "cargo tree --offline --locked")
}

fn build_graph(
    tree: &[u8],
    options: &Options,
    catalog: &BTreeMap<String, Vec<Package>>,
) -> R<Graph> {
    let tree = std::str::from_utf8(tree)?;
    let mut graph = Graph {
        root: String::new(),
        nodes: BTreeMap::new(),
        edges: BTreeSet::new(),
    };
    let mut stack = Vec::<String>::new();
    let mut root_seen = false;
    for line in tree.lines().filter(|line| !line.trim().is_empty()) {
        let (depth, name, version) = parse_tree_package(line)?;
        let key = package_key(&name, &version);
        let candidates = catalog
            .get(&key)
            .ok_or_else(|| format!("cargo tree não encontrado em cargo metadata: {key}"))?;
        require(
            candidates.len() == 1,
            format!("identidade name@version ambígua em cargo metadata: {key}"),
        )?;
        graph.nodes.insert(key.clone(), candidates[0].clone());
        if depth == 0 {
            require(!root_seen, "cargo tree retornou mais de uma raiz")?;
            require(
                key == options.package,
                format!(
                    "raiz de cargo tree {key} diverge do pacote solicitado {}",
                    options.package
                ),
            )?;
            root_seen = true;
            graph.root = key.clone();
            stack.clear();
            stack.push(key);
            continue;
        }
        require(root_seen, "cargo tree começou antes da raiz")?;
        require(
            depth <= stack.len(),
            format!("salto de depth em cargo tree: {line}"),
        )?;
        let parent = stack[depth - 1].clone();
        graph.edges.insert((parent, key.clone()));
        stack.truncate(depth);
        stack.push(key);
    }
    require(root_seen, "cargo tree vazio ou sem raiz")?;
    Ok(graph)
}

fn lock_checksum(
    package: &Package,
    locks: &BTreeMap<LockKey, Option<String>>,
) -> R<Option<String>> {
    let key = (
        package.name.clone(),
        package.version.clone(),
        package.source.clone(),
    );
    let checksum = locks
        .get(&key)
        .ok_or_else(|| format!("package do grafo ausente no Cargo.lock: {}", package.id))?;
    Ok(checksum.clone())
}

fn purl_part(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn purl(package: &Package) -> String {
    format!(
        "pkg:cargo/{}@{}",
        purl_part(&package.name),
        purl_part(&package.version)
    )
}

fn properties(values: BTreeMap<String, String>) -> Vec<Value> {
    values
        .into_iter()
        .map(|(name, value)| json!({"name": name, "value": value}))
        .collect()
}

fn component(package: &Package, lock_checksum: Option<String>) -> Value {
    let package_url = purl(package);
    let mut props = BTreeMap::new();
    props.insert(
        "cargo:source".to_owned(),
        package.source.clone().unwrap_or_else(|| {
            if package.workspace_member {
                "workspace".to_owned()
            } else {
                "path".to_owned()
            }
        }),
    );
    if let Some(license) = &package.license {
        props.insert("cargo:license-declaration".to_owned(), license.clone());
    }
    if let Some(license_file) = &package.license_file {
        props.insert("cargo:license-file".to_owned(), license_file.clone());
    }
    let mut value = json!({
        "type": "library",
        "bom-ref": package_url,
        "name": package.name,
        "version": package.version,
        "purl": package_url,
        "properties": properties(props)
    });
    if let Some(license) = &package.license {
        value["licenses"] = json!([{"license": {"name": license}}]);
    }
    if let Some(checksum) = lock_checksum {
        value["hashes"] = json!([{"alg": "SHA-256", "content": checksum}]);
    }
    if let Some(repository) = &package.repository {
        value["externalReferences"] = json!([{"type": "vcs", "url": repository}]);
    }
    value
}

fn profile(options: &Options) -> String {
    let features = options
        .features
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    match (options.no_default_features, features.is_empty()) {
        (false, true) => "default features".to_owned(),
        (false, false) => format!("default features; additional features={features}"),
        (true, true) => "no default features".to_owned(),
        (true, false) => format!("no default features; features={features}"),
    }
}

fn bom(
    graph: &Graph,
    options: &Options,
    commit: &str,
    build_host: &str,
    lock_hash: &str,
    locks: &BTreeMap<LockKey, Option<String>>,
) -> R<Value> {
    let root = graph
        .nodes
        .get(&graph.root)
        .ok_or("raiz não encontrada no grafo Cargo")?;
    let root_url = purl(root);
    let mut root_properties = BTreeMap::new();
    root_properties.insert("cargo:source".to_owned(), "workspace".to_owned());
    if let Some(license) = &root.license {
        root_properties.insert("cargo:license-declaration".to_owned(), license.clone());
    }
    if let Some(license_file) = &root.license_file {
        root_properties.insert("cargo:license-file".to_owned(), license_file.clone());
    }
    root_properties.insert("audit:upstream-commit".to_owned(), commit.to_owned());
    root_properties.insert("audit:dependency-profile".to_owned(), profile(options));
    root_properties.insert("audit:target".to_owned(), options.target.clone());
    root_properties.insert("audit:build-host".to_owned(), build_host.to_owned());
    root_properties.insert(
        "audit:cargo-lock-sha256-lf".to_owned(),
        lock_hash.to_owned(),
    );
    root_properties.insert(
        "audit:cargo-lock-hash-policy".to_owned(),
        "SHA-256 after CRLF-to-LF normalization".to_owned(),
    );
    root_properties.insert(
        "audit:dependency-edges".to_owned(),
        "normal,build; dev excluded".to_owned(),
    );
    root_properties.insert(
        "audit:graph-source".to_owned(),
        "package-scoped cargo tree".to_owned(),
    );
    let mut root_component = json!({
        "type": "application",
        "bom-ref": root_url,
        "name": root.name,
        "version": root.version,
        "purl": root_url,
        "properties": properties(root_properties)
    });
    if let Some(license) = &root.license {
        root_component["licenses"] = json!([{"license": {"name": license}}]);
    }
    if let Some(repository) = &root.repository {
        root_component["externalReferences"] = json!([{"type": "vcs", "url": repository}]);
    }

    let mut components = Vec::new();
    for (key, package) in &graph.nodes {
        if key != &graph.root {
            components.push(component(package, lock_checksum(package, locks)?));
        }
    }
    components.sort_by(|a, b| a["bom-ref"].as_str().cmp(&b["bom-ref"].as_str()));

    let mut dependencies = Vec::new();
    for (key, package) in &graph.nodes {
        let reference = purl(package);
        let depends_on: Vec<String> = graph
            .edges
            .iter()
            .filter(|(from, _)| from == key)
            .filter_map(|(_, to)| graph.nodes.get(to))
            .map(purl)
            .collect();
        dependencies.push(json!({"ref": reference, "dependsOn": depends_on}));
    }

    Ok(json!({
        "$schema": "https://cyclonedx.org/schema/bom-1.6.schema.json",
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "version": 1,
        "metadata": {"component": root_component},
        "components": components,
        "dependencies": dependencies
    }))
}

pub fn run(args: &[String]) -> R<()> {
    let options = parse_options(args)?;
    let manifest = fs::canonicalize(&options.manifest)?;
    let metadata = cargo_metadata(&manifest, &options)?;
    let (workspace_root, catalog) = package_catalog(&metadata)?;
    let status = git(
        &workspace_root,
        &["status", "--porcelain", "--untracked-files=all"],
    )?;
    require(
        status.is_empty(),
        "clone upstream deve estar limpo antes de gerar SBOM",
    )?;
    let commit = git(&workspace_root, &["rev-parse", "HEAD"])?;
    require(
        matches!(commit.len(), 40 | 64) && commit.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "git HEAD não é um commit completo",
    )?;
    let root_key = options.package.clone();
    let root_candidates = catalog
        .get(&root_key)
        .ok_or_else(|| format!("pacote não encontrado em cargo metadata: {root_key}"))?;
    require(
        root_candidates.len() == 1,
        format!("raiz name@version ambígua: {root_key}"),
    )?;
    let lock_path = workspace_root.join("Cargo.lock");
    let lock_hash = normalized_lockfile_hash(&lock_path)?;
    let locks = parse_lockfile(&lock_path)?;
    let tree = cargo_tree(&manifest, &options)?;
    let graph = build_graph(&tree, &options, &catalog)?;
    require(
        graph.nodes.contains_key(&root_key),
        "raiz solicitada não está no grafo coletado",
    )?;
    for package in graph.nodes.values() {
        let _ = lock_checksum(package, &locks)?;
    }
    let build_host = rustc_host(&workspace_root)?;
    let document = bom(&graph, &options, &commit, &build_host, &lock_hash, &locks)?;
    let mut bytes = serde_json::to_vec_pretty(&document)?;
    bytes.push(b'\n');
    match &options.output {
        Some(path) => fs::write(path, bytes)?,
        None => io::stdout().write_all(&bytes)?,
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(name: &str, source: Option<&str>) -> Package {
        Package {
            id: format!("{}#{name}@1.0.0", source.unwrap_or("workspace")),
            name: name.to_owned(),
            version: "1.0.0".to_owned(),
            source: source.map(str::to_owned),
            license: Some("MIT".to_owned()),
            license_file: None,
            repository: None,
            workspace_member: source.is_none(),
        }
    }

    fn options() -> Options {
        Options {
            manifest: PathBuf::from("Cargo.toml"),
            package: "root@1.0.0".to_owned(),
            target: "x86_64-unknown-linux-gnu".to_owned(),
            no_default_features: false,
            features: BTreeSet::new(),
            output: None,
        }
    }

    fn catalog() -> BTreeMap<String, Vec<Package>> {
        [
            ("root@1.0.0".to_owned(), vec![package("root", None)]),
            (
                "dep@1.0.0".to_owned(),
                vec![package("dep", Some("registry+example"))],
            ),
        ]
        .into_iter()
        .collect()
    }

    #[test]
    fn metadata_qualifies_features_with_the_selected_package() {
        let mut options = options();
        assert!(metadata_features(&options).unwrap().is_empty());
        options.features = ["desktop".to_owned(), "other/feature".to_owned()]
            .into_iter()
            .collect();
        assert_eq!(
            metadata_features(&options).unwrap(),
            ["root/desktop", "other/feature"]
        );
        options.package = "invalid".to_owned();
        assert!(metadata_features(&options).is_err());
    }

    #[test]
    fn tree_preserves_edges_and_rejects_invalid_structure() {
        let options = options();
        let catalog = catalog();
        let graph = build_graph(
            b"0root v1.0.0 (path)\n1dep v1.0.0\n1dep v1.0.0 (*)\n",
            &options,
            &catalog,
        )
        .unwrap();
        assert_eq!(graph.root, "root@1.0.0");
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(
            graph.edges,
            [("root@1.0.0".to_owned(), "dep@1.0.0".to_owned())]
                .into_iter()
                .collect()
        );
        for invalid in [
            "",
            "0dep v1.0.0\n",
            "0root v1.0.0\n2dep v1.0.0\n",
            "0root v1.0.0\n0root v1.0.0\n",
            "0root v1.0.0\n1missing v1.0.0\n",
            "0root 1.0.0\n",
        ] {
            assert!(build_graph(invalid.as_bytes(), &options, &catalog).is_err());
        }
    }

    #[test]
    fn ambiguous_package_sources_are_rejected() {
        let mut catalog = catalog();
        catalog
            .get_mut("dep@1.0.0")
            .unwrap()
            .push(package("dep", Some("git+example")));
        assert!(build_graph(b"0root v1.0.0\n1dep v1.0.0\n", &options(), &catalog).is_err());
    }

    #[test]
    fn lock_parser_preserves_sources_and_rejects_invalid_records() {
        let checksum = "a".repeat(64);
        let content = format!(
            "version = 4\n[[package]]\nname = \"root\"\nversion = \"1.0.0\"\n\
             dependencies = [\n \"dep\",\n]\n[[package]]\nname = \"dep\"\nversion = \"1.0.0\"\n\
             source = \"registry+example\"\nchecksum = \"{checksum}\"\n"
        );
        let locks = parse_lockfile_content(&content).unwrap();
        assert_eq!(locks.len(), 2);
        assert_eq!(
            lock_checksum(&package("dep", Some("registry+example")), &locks).unwrap(),
            Some(checksum)
        );
        assert!(lock_checksum(&package("dep", Some("git+example")), &locks).is_err());
        assert!(
            parse_lockfile_content(
                "[[package]]\nname = \"x\"\nversion = \"1\"\nchecksum = \"bad\"\n"
            )
            .is_err()
        );
        assert!(
            parse_lockfile_content("[[package]]\nname = \"x\"\nname = \"y\"\nversion = \"1\"\n")
                .is_err()
        );
        assert!(parse_lockfile_content("version = 4\n").is_err());
    }

    #[test]
    fn bom_is_stable_and_links_components_to_locked_checksums() {
        let options = options();
        let graph = build_graph(b"0root v1.0.0\n1dep v1.0.0\n", &options, &catalog()).unwrap();
        let checksum = "b".repeat(64);
        let locks = [
            (("root".to_owned(), "1.0.0".to_owned(), None), None),
            (
                (
                    "dep".to_owned(),
                    "1.0.0".to_owned(),
                    Some("registry+example".to_owned()),
                ),
                Some(checksum.clone()),
            ),
        ]
        .into_iter()
        .collect();
        let document = bom(&graph, &options, "commit", "host", "lock", &locks).unwrap();
        assert_eq!(
            document,
            bom(&graph, &options, "commit", "host", "lock", &locks).unwrap()
        );
        assert_eq!(
            document["metadata"]["component"]["bom-ref"],
            "pkg:cargo/root@1.0.0"
        );
        assert_eq!(document["components"][0]["hashes"][0]["content"], checksum);
        assert_eq!(document["dependencies"][1]["ref"], "pkg:cargo/root@1.0.0");
        assert_eq!(
            document["dependencies"][1]["dependsOn"],
            json!(["pkg:cargo/dep@1.0.0"])
        );
        assert!(bom(&graph, &options, "commit", "host", "lock", &BTreeMap::new()).is_err());
    }
}
