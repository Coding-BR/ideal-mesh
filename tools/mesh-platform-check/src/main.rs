use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Default, PartialEq, Eq)]
struct SdkInventory {
    adb: bool,
    platforms: usize,
    build_tools: usize,
    ndk_clang: usize,
}

fn count_dirs(root: &Path, matches: impl Fn(&Path) -> bool) -> usize {
    fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && matches(path))
        .count()
}

fn sdk_inventory(root: &Path, host: &str) -> SdkInventory {
    let clang = if host.starts_with("windows") {
        "clang.exe"
    } else {
        "clang"
    };
    SdkInventory {
        adb: root
            .join("platform-tools")
            .join(if host.starts_with("windows") {
                "adb.exe"
            } else {
                "adb"
            })
            .is_file(),
        platforms: count_dirs(&root.join("platforms"), |p| p.join("android.jar").is_file()),
        build_tools: count_dirs(&root.join("build-tools"), |p| {
            p.join(if host.starts_with("windows") {
                "aapt2.exe"
            } else {
                "aapt2"
            })
            .is_file()
        }),
        ndk_clang: count_dirs(&root.join("ndk"), |p| {
            p.join("toolchains/llvm/prebuilt")
                .join(host)
                .join("bin")
                .join(clang)
                .is_file()
        }),
    }
}

fn host_tag() -> &'static str {
    match (env::consts::OS, env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x86_64",
        ("linux", "x86_64") => "linux-x86_64",
        ("macos", _) => "darwin-x86_64",
        _ => "unsupported",
    }
}

fn on_path(name: &str) -> bool {
    let names = if cfg!(windows) {
        vec![
            format!("{name}.exe"),
            format!("{name}.bat"),
            format!("{name}.cmd"),
        ]
    } else {
        vec![name.to_owned()]
    };
    env::var_os("PATH").is_some_and(|path| {
        env::split_paths(&path).any(|dir| names.iter().any(|name| dir.join(name).is_file()))
    })
}

fn has_arm64_target(output: &str) -> bool {
    output
        .lines()
        .any(|line| line.trim() == "aarch64-linux-android")
}

fn sdk_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(path) = env::var_os(key)
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
        {
            let normalized = fs::canonicalize(&path).unwrap_or(path);
            if !roots.contains(&normalized) {
                roots.push(normalized);
            }
        }
    }
    if let Some(default) = env::var_os("LOCALAPPDATA")
        .map(|base| PathBuf::from(base).join("Android/Sdk"))
        .filter(|path| roots.is_empty() && path.is_dir())
    {
        roots.push(default);
    }
    roots
}

fn run() -> i32 {
    let roots = sdk_roots();
    let inventory = if roots.len() == 1 {
        sdk_inventory(&roots[0], host_tag())
    } else {
        SdkInventory::default()
    };
    let targets = if on_path("rustup") {
        Command::new("rustup")
            .args(["target", "list", "--installed"])
            .env("RUSTUP_AUTO_INSTALL", "0")
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| String::from_utf8(out.stdout).ok())
    } else {
        None
    };
    let arm64 = targets.as_deref().is_some_and(has_arm64_target);
    let java = on_path("java");
    let javac = on_path("javac");
    println!("kind=android-host-inventory-v1");
    println!("sdk_roots={}", roots.len());
    println!("adb={}", inventory.adb);
    println!("sdk_platforms={}", inventory.platforms);
    println!("build_tools={}", inventory.build_tools);
    println!("ndk_host_clang={}", inventory.ndk_clang);
    println!("java_on_path={java}");
    println!("javac_on_path={javac}");
    println!("rust_targets_readable={}", targets.is_some());
    println!("rust_aarch64_android={arm64}");
    let ready = roots.len() == 1
        && inventory.adb
        && inventory.platforms > 0
        && inventory.build_tools > 0
        && inventory.ndk_clang > 0
        && java
        && javac
        && arm64;
    println!("inventory_complete={ready}");
    println!("build_verified=false");
    if ready { 0 } else { 2 }
}

fn main() {
    if env::args().len() != 1 {
        eprintln!("uso: mesh-platform-check");
        std::process::exit(1);
    }
    std::process::exit(run());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn target_detection_is_exact() {
        assert!(has_arm64_target(
            "x86_64-linux-android\naarch64-linux-android\n"
        ));
        assert!(!has_arm64_target("aarch64-linux-android-extra\n"));
    }

    #[test]
    fn inventories_only_present_files() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = env::temp_dir().join(format!(
            "mesh-platform-check-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        assert_eq!(
            sdk_inventory(&root, "linux-x86_64"),
            SdkInventory::default()
        );
        for path in [
            "platform-tools/adb",
            "platforms/android-35/android.jar",
            "build-tools/35.0.0/aapt2",
            "ndk/27/toolchains/llvm/prebuilt/linux-x86_64/bin/clang",
        ] {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, []).unwrap();
        }
        assert_eq!(
            sdk_inventory(&root, "linux-x86_64"),
            SdkInventory {
                adb: true,
                platforms: 1,
                build_tools: 1,
                ndk_clang: 1
            }
        );
        fs::remove_dir_all(root).unwrap();
    }
}
