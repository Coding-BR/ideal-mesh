#![forbid(unsafe_code)]

#[cfg(any(target_os = "linux", test))]
mod guest;
mod probe;

use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

type R<T> = Result<T, Box<dyn std::error::Error>>;

#[cfg(target_os = "linux")]
use guest::observe;

#[cfg(not(target_os = "linux"))]
fn observe() -> R<serde_json::Value> {
    Err("a coleta requer Linux e iproute2".into())
}

fn run() -> R<bool> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut result = match args.first().map(String::as_str) {
        Some("observe") if args.len() == 1 => observe()?,
        Some("probe") => probe::run(&args[1..])?,
        _ => {
            return Err(
                "uso: mesh-lab-observe observe | probe ROLE VANTAGE CASE ADDRESS TIMEOUT_MS".into(),
            );
        }
    };
    result["observed_at_unix_seconds"] =
        json!(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs());
    result["tool"] = json!(concat!("mesh-lab-observe/", env!("CARGO_PKG_VERSION")));
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(args[0] == "probe" || result["guest_configuration_checks_passed"] == true)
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
