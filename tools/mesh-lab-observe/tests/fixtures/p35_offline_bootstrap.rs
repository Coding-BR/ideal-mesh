#![forbid(unsafe_code)]

use std::{fs, path::Path, process::Command};

const INDEX: &str = "registry/index/index.crates.io-1949cf8c6b5b557f";
const ARCHIVE: &str = "registry/cache/index.crates.io-1949cf8c6b5b557f/itoa-1.0.19.crate";

fn copy(relative: &str) {
    let destination = Path::new("/work/cargo").join(relative);
    fs::create_dir_all(destination.parent().unwrap()).unwrap();
    fs::copy(Path::new("/seed/cargo-home").join(relative), destination).unwrap();
}

fn cargo(operation: &str) -> std::process::Output {
    Command::new("cargo")
        .args([
            operation,
            "--frozen",
            "--manifest-path",
            "/src/Cargo.toml",
            "--target-dir",
            "/work/target",
        ])
        .env("HOME", "/work/home")
        .env("CARGO_HOME", "/work/cargo")
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("iniciar Cargo sintético")
}

fn main() {
    fs::create_dir_all("/work/home").unwrap();
    fs::copy("/bin/true", "/work/exec-probe").unwrap();
    assert!(
        Command::new("/work/exec-probe")
            .status()
            .expect("diretório temporário precisa permitir execução")
            .success()
    );
    copy(&format!("{INDEX}/config.json"));
    copy(&format!("{INDEX}/.cache/it/oa/itoa"));
    let missing = cargo("build");
    assert!(
        !missing.status.success(),
        "build sem archive deveria falhar"
    );
    assert!(String::from_utf8_lossy(&missing.stderr).contains("itoa"));
    copy(ARCHIVE);
    for operation in ["build", "test"] {
        let result = cargo(operation);
        assert!(
            result.status.success(),
            "Cargo {operation}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    println!("P35_OFFLINE_SYNTHETIC_BUILD_PASSED");
}
