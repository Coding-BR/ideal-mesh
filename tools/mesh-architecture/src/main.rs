#![forbid(unsafe_code)]
mod build_receipt;
mod dependency_atlas;
mod native_atlas;
mod sbom;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
type R<T> = Result<T, Box<dyn std::error::Error>>;
fn require(ok: bool, msg: &str) -> R<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.to_owned().into())
    }
}
fn s<'a>(v: &'a Value, k: &str) -> R<&'a str> {
    v[k].as_str()
        .ok_or_else(|| format!("campo ausente/inválido: {k}").into())
}
fn list<'a>(v: &'a Value, k: &str) -> R<&'a Vec<Value>> {
    v[k].as_array()
        .ok_or_else(|| format!("lista inválida: {k}").into())
}
fn version(v: &str) -> R<Vec<u64>> {
    let parts: Vec<_> = v.split('.').collect();
    require(
        (2..=3).contains(&parts.len())
            && parts
                .iter()
                .all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit())),
        "versão inválida",
    )?;
    let mut out = parts
        .iter()
        .map(|x| x.parse::<u64>())
        .collect::<Result<Vec<_>, _>>()?;
    out.resize(3, 0);
    Ok(out)
}
fn nodes(v: &Value) -> R<BTreeMap<String, &Value>> {
    let mut map = BTreeMap::new();
    for n in list(v, "nodes")? {
        let id = s(n, "id")?;
        require(
            id.as_bytes()
                .first()
                .is_some_and(|b| b.is_ascii_lowercase())
                && id.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                }),
            "ID inválido",
        )?;
        require(map.insert(id.to_string(), n).is_none(), "ID duplicado")?;
    }
    Ok(map)
}
fn edges(v: &Value) -> R<BTreeSet<(String, String)>> {
    let mut set = BTreeSet::new();
    for e in list(v, "edges")? {
        require(
            set.insert((s(e, "from")?.into(), s(e, "to")?.into())),
            "aresta duplicada",
        )?;
    }
    Ok(set)
}
fn validate(v: &Value) -> R<()> {
    require(v["schema"].as_u64() == Some(1), "schema inválido")?;
    version(s(v, "version")?)?;
    let kind = s(v, "kind")?;
    require(matches!(kind, "design" | "build"), "kind inválido")?;
    require(!s(v, "change")?.trim().is_empty(), "descrição ausente")?;
    if kind == "build" {
        let c = s(v, "commit")?;
        require(
            matches!(c.len(), 40 | 64)
                && c.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "commit inválido",
        )?;
    }
    let ns = nodes(v)?;
    require(!ns.is_empty(), "snapshot vazio")?;
    for n in ns.values() {
        let status = s(n, "status")?;
        require(
            matches!(
                status,
                "planned" | "experimental" | "implemented" | "verified"
            ),
            "status inválido",
        )?;
        if status != "planned" {
            require(
                n.get("evidence").is_some_and(|e| match e {
                    Value::String(x) => !x.trim().is_empty(),
                    Value::Array(x) => !x.is_empty(),
                    _ => false,
                }),
                "status requer evidência",
            )?;
        }
        require(
            !s(n, "label")?.trim().is_empty() && !s(n, "detail")?.trim().is_empty(),
            "rótulo vazio",
        )?;
        for k in ["x", "y", "w", "h"] {
            let x = n[k].as_f64().ok_or("geometria inválida")?;
            require(
                x.is_finite()
                    && if k == "w" || k == "h" {
                        x > 0.0
                    } else {
                        x >= 0.0
                    },
                "geometria inválida",
            )?;
        }
    }
    for (a, b) in edges(v)? {
        require(ns.contains_key(&a) && ns.contains_key(&b), "aresta sem nó")?;
    }
    Ok(())
}
fn validate_snapshot_filename(path: &Path, version: &str) -> R<()> {
    let expected = format!("v{version}.json");
    require(
        path.file_name().and_then(|name| name.to_str()) == Some(expected.as_str()),
        &format!(
            "nome de snapshot inválido: {} (esperado {expected})",
            path.display()
        ),
    )
}
fn load(root: &Path) -> R<Vec<Value>> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in fs::read_dir(root.join("architecture/snapshots"))? {
        let p = entry?.path();
        if p.extension().and_then(|x| x.to_str()) != Some("json") {
            continue;
        }
        let v: Value = serde_json::from_slice(&fs::read(&p)?)?;
        validate(&v)?;
        let snapshot_version = s(&v, "version")?;
        validate_snapshot_filename(&p, snapshot_version)?;
        let key = version(snapshot_version)?;
        require(seen.insert(key.clone()), "versão duplicada")?;
        out.push((key, v));
    }
    require(!out.is_empty(), "sem snapshots")?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out.into_iter().map(|(_, v)| v).collect())
}
fn diff(a: &Value, b: &Value) -> R<Value> {
    let x = nodes(a)?;
    let y = nodes(b)?;
    let ex = edges(a)?;
    let ey = edges(b)?;
    Ok(
        json!({"added":y.keys().filter(|k|!x.contains_key(*k)).collect::<Vec<_>>(),"removed":x.keys().filter(|k|!y.contains_key(*k)).collect::<Vec<_>>(),"changed":x.keys().filter(|k|y.get(*k).is_some_and(|n|n!=&x[*k])).collect::<Vec<_>>(),"edges_added":ey.difference(&ex).collect::<Vec<_>>(),"edges_removed":ex.difference(&ey).collect::<Vec<_>>() }),
    )
}
fn pick<'a>(vs: &'a [Value], v: &str) -> R<&'a Value> {
    vs.iter()
        .find(|x| x["version"].as_str() == Some(v))
        .ok_or_else(|| format!("versão não encontrada: {v}").into())
}
fn git(root: &Path, args: &[&str]) -> R<String> {
    let o = Command::new("git").current_dir(root).args(args).output()?;
    require(o.status.success(), "git falhou")?;
    Ok(String::from_utf8(o.stdout)?.trim().into())
}
fn hash(p: &Path) -> R<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(p)?)))
}
fn receipt(root: &Path, v: &Value, target: &str, report: &Path) -> R<Value> {
    require(
        git(root, &["status", "--porcelain"])?.is_empty(),
        "árvore Git deve estar limpa",
    )?;
    let ver = s(v, "version")?;
    let p = root.join(format!("architecture/snapshots/v{ver}.json"));
    Ok(
        json!({"schema":1,"commit":git(root,&["rev-parse","HEAD"] )?,"snapshot":ver,"snapshot_sha256":hash(&p)?,"target":target,"test_report_sha256":hash(report)?,"tool":"mesh-architecture/0.9.0","status":"recibo local não assinado; não comprova build nem auditoria"}),
    )
}
fn run() -> R<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let args: Vec<String> = env::args().skip(1).collect();
    let vs = load(&root)?;
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["check"] => println!("{} snapshots estruturalmente válidos", vs.len()),
        ["sbom", "cargo", ..] => sbom::run(&args[2..])?,
        ["atlas", "cargo", ..] => dependency_atlas::run(&args[2..])?,
        ["atlas", "cargo-svg", ..] => dependency_atlas::run_svg(&args[2..])?,
        ["atlas", "cargo-evidence", ..] => dependency_atlas::run_evidence(&args[2..])?,
        ["atlas", "cargo-sourcepins", ..] => dependency_atlas::source_pins::run(&args[2..])?,
        ["atlas", "cargo-sourcecompare", ..] => dependency_atlas::source_compare::run(&args[2..])?,
        ["atlas", "view", version] => native_atlas::view(&vs, version, None)?,
        ["atlas", "view", version, compare] => native_atlas::view(&vs, version, Some(compare))?,
        #[cfg(feature = "desktop")]
        ["atlas", "desktop", version] => native_atlas::desktop(&vs, version, None)?,
        #[cfg(feature = "desktop")]
        ["atlas", "desktop", version, compare] => native_atlas::desktop(&vs, version, Some(compare))?,
        #[cfg(not(feature = "desktop"))]
        ["atlas", "desktop", ..] => return Err("habilite o recurso Cargo desktop para abrir a janela".into()),
        ["atlas", "svg", version, output] => {
            native_atlas::export(&vs, version, None, Path::new(output))?
        }
        ["atlas", "svg", version, output, compare] => {
            native_atlas::export(&vs, version, Some(compare), Path::new(output))?
        }
        ["diff", a, b] => println!(
            "{}",
            serde_json::to_string_pretty(&diff(pick(&vs, a)?, pick(&vs, b)?)?)?
        ),
        ["atlas"] => {
            let t = fs::read_to_string(root.join("tools/atlas-template.html"))?;
            require(t.matches("__DATA__").count() == 1, "template inválido")?;
            let data = serde_json::to_string(&vs)?.replace('<', "\\u003c");
            fs::write(
                root.join("architecture/atlas.html"),
                t.replace("__DATA__", &data),
            )?;
        }
        ["receipt", "verify", receipt, report, ..] => {
            build_receipt::verify(&root, Path::new(receipt), Path::new(report), &args[4..])?;
            println!("recibo consistente com os arquivos e o commit locais; assinatura não verificada");
        }
        ["receipt", "build", v, target, report, ..] => println!(
            "{}",
            serde_json::to_string_pretty(&build_receipt::run(
                &root,
                pick(&vs, v)?,
                target,
                Path::new(report),
                &args[5..]
            )?)?
        ),
        ["receipt", v, target, report] => println!(
            "{}",
            serde_json::to_string_pretty(&receipt(
                &root,
                pick(&vs, v)?,
                target,
                Path::new(report)
            )?)?
        ),
        _ => return Err("uso: check | diff V1 V2 | atlas | atlas view V [COMPARE] | atlas svg V OUTPUT [COMPARE] | atlas cargo OUT_DIR YYYY-MM-DD PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON | atlas cargo-svg OUT_DIR YYYY-MM-DD PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON | atlas cargo-evidence OUT_DIR YYYY-MM-DD PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON P219.csv P220.csv | atlas cargo-sourcepins OUT_DIR YYYY-MM-DD CARGO_ARCHIVE_DIR PROFILE=SBOM_JSON PROFILE=SBOM_JSON PROFILE=SBOM_JSON P219.csv P225_NODES.csv | atlas cargo-sourcecompare OUT_DIR YYYY-MM-DD CARGO_ARCHIVE_DIR P219.csv P225_NODES.csv P231_PINS.csv [--limit N] [--purl PURL ...] [--fetch-submodules] [--report-id P233|P234|P235] | receipt V TARGET REPORT | receipt build V TARGET REPORT --artifact FILE [--artifact FILE ...] | receipt verify RECEIPT REPORT --artifact FILE [--artifact FILE ...] | sbom cargo MANIFEST PACKAGE@VERSION TARGET [--no-default-features] [--features LIST] [--output FILE]".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }
    #[test]
    fn history() {
        assert!(load(&root()).unwrap().len() >= 9)
    }
    #[test]
    fn snapshot_filename_matches_internal_version() {
        assert!(
            validate_snapshot_filename(Path::new("architecture/snapshots/v0.9.json"), "0.9")
                .is_ok()
        );
        assert!(
            validate_snapshot_filename(Path::new("architecture/snapshots/v0.8.json"), "0.9")
                .is_err()
        );
        assert!(
            validate_snapshot_filename(Path::new("architecture/snapshots/copy.json"), "0.9")
                .is_err()
        );
    }
    #[test]
    fn changes() {
        let vs = load(&root()).unwrap();
        let d = diff(pick(&vs, "0.7").unwrap(), pick(&vs, "0.8").unwrap()).unwrap();
        assert!(
            d["changed"]
                .as_array()
                .unwrap()
                .contains(&json!("governance"))
        )
    }
    #[test]
    fn audit_gate() {
        let vs = load(&root()).unwrap();
        let d = diff(pick(&vs, "0.8").unwrap(), pick(&vs, "0.9").unwrap()).unwrap();
        assert!(d["added"].as_array().unwrap().contains(&json!("audit")));
        assert!(
            d["changed"]
                .as_array()
                .unwrap()
                .contains(&json!("governance"))
        );
    }
    #[test]
    fn dangling() {
        let mut v = load(&root()).unwrap().pop().unwrap();
        v["edges"]
            .as_array_mut()
            .unwrap()
            .push(json!({"from":"missing","to":"core"}));
        assert!(validate(&v).is_err())
    }
    #[test]
    fn false_status() {
        let mut v = load(&root()).unwrap().pop().unwrap();
        v["nodes"][0]["status"] = json!("verified");
        assert!(validate(&v).is_err())
    }
    #[test]
    fn duplicate() {
        let mut v = load(&root()).unwrap().pop().unwrap();
        let n = v["nodes"][0].clone();
        v["nodes"].as_array_mut().unwrap().push(n);
        assert!(validate(&v).is_err())
    }
}
