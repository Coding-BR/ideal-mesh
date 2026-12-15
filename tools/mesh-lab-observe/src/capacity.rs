use super::R;
use serde_json::{Value, json};

const GIB: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Copy)]
struct Targets {
    parallelism: usize,
    available_memory: u64,
    available_disk: u64,
}

fn targets(profile: &str) -> R<Targets> {
    match profile {
        "build" => Ok(Targets {
            parallelism: 4,
            available_memory: 16 * GIB,
            available_disk: 200 * GIB,
        }),
        "peer" => Ok(Targets {
            parallelism: 2,
            available_memory: 8 * GIB,
            available_disk: 60 * GIB,
        }),
        _ => Err("perfil deve ser build ou peer".into()),
    }
}

#[cfg(any(target_os = "linux", test))]
fn memory(text: &str) -> R<(u64, u64)> {
    let field = |name: &str| -> R<u64> {
        let mut lines = text.lines().filter_map(|line| line.strip_prefix(name));
        let line = lines.next().ok_or("campo de memória ausente")?;
        if lines.next().is_some() {
            return Err("campo de memória duplicado".into());
        }
        let mut parts = line.split_whitespace();
        let number = parts.next().ok_or("memória inválida")?.parse::<u64>()?;
        if parts.next() != Some("kB") || parts.next().is_some() {
            return Err("unidade de memória inválida".into());
        }
        number
            .checked_mul(1024)
            .ok_or_else(|| "memória fora do intervalo".into())
    };
    let total = field("MemTotal:")?;
    let available = field("MemAvailable:")?;
    if total == 0 || available > total {
        return Err("memória inconsistente".into());
    }
    Ok((total, available))
}

#[cfg(any(target_os = "linux", test))]
fn disk(text: &str) -> R<u64> {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("Avail") {
        return Err("saída df inválida".into());
    }
    let available = lines
        .next()
        .ok_or("espaço livre ausente")?
        .trim()
        .parse::<u64>()?;
    if lines.any(|line| !line.trim().is_empty()) {
        return Err("saída df ambígua".into());
    }
    Ok(available)
}

pub(super) fn report(
    profile: &str,
    architecture: &str,
    parallelism: usize,
    total: u64,
    available: u64,
    free: u64,
) -> R<Value> {
    let target = targets(profile)?;
    let checks = json!({
        "architecture": architecture == "x86_64",
        "parallelism": parallelism >= target.parallelism,
        "available_memory": available >= target.available_memory,
        "available_disk": free >= target.available_disk,
    });
    let met = checks.as_object().unwrap().values().all(|v| v == true);
    Ok(json!({
        "schema": 1, "kind": "p35-capacity-observation", "profile": profile,
        "architecture": architecture, "logical_parallelism": parallelism,
        "memory_total_bytes": total, "memory_available_bytes": available, "disk_available_bytes": free,
        "planning_targets": {"logical_parallelism": target.parallelism,
            "memory_available_bytes": target.available_memory, "disk_available_bytes": target.available_disk},
        "checks": checks, "planning_targets_met": met, "lab_acceptance": "not_assessed",
    }))
}

#[cfg(target_os = "linux")]
pub(super) fn collect(profile: &str, directory: &std::path::Path) -> R<Value> {
    targets(profile)?;
    if !directory.is_dir() {
        return Err("diretório de trabalho inválido".into());
    }
    let (total, available) = memory(&std::fs::read_to_string("/proc/meminfo")?)?;
    let parallelism = std::thread::available_parallelism()?.get();
    let output = std::process::Command::new("df")
        .env("LC_ALL", "C")
        .args(["-B1", "--output=avail", "--"])
        .arg(directory)
        .output()?;
    if !output.status.success() {
        return Err("falha ao consultar espaço livre".into());
    }
    let free = disk(std::str::from_utf8(&output.stdout)?)?;
    report(
        profile,
        std::env::consts::ARCH,
        parallelism,
        total,
        available,
        free,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_memory_and_disk_strictly() {
        assert_eq!(
            memory("MemTotal: 100 kB\nMemAvailable: 40 kB\n").unwrap(),
            (102400, 40960)
        );
        for invalid in [
            "MemTotal: 1 kB",
            "MemTotal: 1 kB\nMemAvailable: 2 kB",
            "MemTotal: 1 MB\nMemAvailable: 1 kB",
            "MemTotal: 1 kB\nMemTotal: 1 kB\nMemAvailable: 0 kB",
        ] {
            assert!(memory(invalid).is_err());
        }
        assert_eq!(disk("Avail\n 123\n").unwrap(), 123);
        assert!(disk("Avail\n123\n456\n").is_err());
    }

    #[test]
    fn evaluates_planning_boundaries_without_accepting_lab() {
        let result = report("build", "x86_64", 4, 32 * GIB, 16 * GIB, 200 * GIB).unwrap();
        assert_eq!(result["planning_targets_met"], true);
        assert_eq!(result["lab_acceptance"], "not_assessed");
        assert_eq!(
            report("build", "x86_64", 4, 32 * GIB, 16 * GIB - 1, 200 * GIB).unwrap()["planning_targets_met"],
            false
        );
        assert_eq!(
            report("peer", "aarch64", 2, 16 * GIB, 8 * GIB, 60 * GIB).unwrap()["planning_targets_met"],
            false
        );
        assert!(targets("unknown").is_err());
    }
}
