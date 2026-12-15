#![forbid(unsafe_code)]

mod bundle;
mod capacity;
mod checkout;
#[cfg(any(target_os = "linux", test))]
mod guest;
mod lab_review;
mod probe;
mod review;
mod run_review;

use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

type R<T> = Result<T, Box<dyn std::error::Error>>;
const GUEST_SCHEMA: u8 = 2;
const REVIEW_SCHEMA: u8 = 2;

#[cfg(target_os = "linux")]
use guest::observe;

#[cfg(target_os = "linux")]
fn capacity(profile: &str, directory: &str) -> R<serde_json::Value> {
    capacity::collect(profile, std::path::Path::new(directory))
}

#[cfg(not(target_os = "linux"))]
fn capacity(_: &str, _: &str) -> R<serde_json::Value> {
    Err("a coleta de capacidade requer Linux e GNU df".into())
}

#[cfg(not(target_os = "linux"))]
fn observe() -> R<serde_json::Value> {
    Err("a coleta requer Linux e iproute2".into())
}

fn run() -> R<bool> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().map(String::as_str) == Some("checkout") {
        let result = checkout::run(&args[1..])?;
        println!("{}", serde_json::to_string_pretty(&result)?);
        return Ok(true);
    }
    if args.first().map(String::as_str) == Some("run-review") && args.len() == 3 {
        let result = run_review::run(std::path::Path::new(&args[1]), &args[2])?;
        println!("{}", serde_json::to_string_pretty(&result)?);
        return Ok(result["evidence_consistent"] == true);
    }
    if args.first().map(String::as_str) == Some("bundle") {
        let (result, matches) = bundle::run(&args[1..])?;
        println!("{}", serde_json::to_string_pretty(&result)?);
        return Ok(matches);
    }
    let mut result = match args.first().map(String::as_str) {
        Some("observe") if args.len() == 1 => observe()?,
        Some("capacity") if args.len() == 3 => capacity(&args[1], &args[2])?,
        Some("dedicated-review") if args.len() == 2 => {
            lab_review::run(std::path::Path::new(&args[1]))?
        }
        Some("probe") => probe::run(&args[1..])?,
        Some("review") if args.len() == 2 => review::run(std::path::Path::new(&args[1]))?,
        _ => {
            return Err(
                "uso: mesh-lab-observe observe | capacity build|peer DIRECTORY | dedicated-review MANIFEST | run-review DIRECTORY PLAN_SHA256 | probe ROLE VANTAGE CASE ADDRESS TIMEOUT_MS | review MANIFEST | checkout ... | bundle ...".into(),
            );
        }
    };
    result["observed_at_unix_seconds"] =
        json!(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs());
    result["tool"] = json!(concat!("mesh-lab-observe/", env!("CARGO_PKG_VERSION")));
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(match args[0].as_str() {
        "probe" => true,
        "review" => result["evidence_consistent"] == true,
        "dedicated-review" => result["evidence_consistent"] == true,
        "capacity" => result["planning_targets_met"] == true,
        _ => result["guest_configuration_checks_passed"] == true,
    })
}

fn main() {
    match run() {
        Ok(true) => (),
        Ok(false) => std::process::exit(2),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
