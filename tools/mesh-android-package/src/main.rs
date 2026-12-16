use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::{SystemTime, UNIX_EPOCH},
};

const NDK: &str = "27.1.12297006";
const BUILD_TOOLS: &str = "36.0.0";
const PLATFORM: &str = "android-35";

fn sdk_root() -> Result<PathBuf, String> {
    let home = env::var_os("ANDROID_HOME").filter(|v| !v.is_empty());
    let root = env::var_os("ANDROID_SDK_ROOT").filter(|v| !v.is_empty());
    match (home, root) {
        (Some(a), Some(b)) => {
            let a = PathBuf::from(a);
            let b = PathBuf::from(b);
            let ca = fs::canonicalize(&a).map_err(|e| format!("ANDROID_HOME: {e}"))?;
            let cb = fs::canonicalize(&b).map_err(|e| format!("ANDROID_SDK_ROOT: {e}"))?;
            if ca != cb {
                return Err("ANDROID_HOME e ANDROID_SDK_ROOT divergem".into());
            }
            Ok(a)
        }
        (Some(a), None) | (None, Some(a)) => Ok(PathBuf::from(a)),
        (None, None) => Err("defina ANDROID_HOME ou ANDROID_SDK_ROOT".into()),
    }
}

fn checked(command: &mut Command, label: &str) -> Result<(), String> {
    let status = command.status().map_err(|e| format!("{label}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{label}: {status}"))
    }
}

fn output(command: &mut Command, label: &str) -> Result<String, String> {
    let result = command.output().map_err(|e| format!("{label}: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "{label}: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    String::from_utf8(result.stdout).map_err(|e| format!("{label}: {e}"))
}

fn valid_metadata(badging: &str, permissions: &str) -> bool {
    badging.contains("package: name='org.idealmesh.androidprobe'")
        && badging
            .lines()
            .any(|line| line.trim() == "native-code: 'arm64-v8a'")
        && badging
            .lines()
            .any(|line| line.trim() == "minSdkVersion:'21'")
        && badging
            .lines()
            .any(|line| line.trim() == "targetSdkVersion:'35'")
        && badging
            .lines()
            .any(|line| line.trim() == "application-debuggable")
        && badging.contains("launchable-activity: name='android.app.NativeActivity'")
        && !permissions.contains("uses-permission")
}

fn create_output(root: &Path) -> Result<PathBuf, String> {
    let parent = root.join("target/android-probe-package");
    fs::create_dir_all(&parent).map_err(|e| format!("diretório de saída: {e}"))?;
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let path = parent.join(format!("{time}-{}", std::process::id()));
    fs::create_dir(&path).map_err(|e| format!("diretório de execução: {e}"))?;
    Ok(path)
}

fn package() -> Result<PathBuf, String> {
    if !cfg!(all(windows, target_arch = "x86_64")) {
        return Err("esta versão do empacotador requer Windows x86_64".into());
    }
    let root = env::current_dir().map_err(|e| e.to_string())?;
    let manifest = root.join("tools/mesh-android-probe/AndroidManifest.xml");
    if !manifest.is_file() || !root.join("Cargo.toml").is_file() {
        return Err("execute na raiz do workspace".into());
    }
    let sdk = sdk_root()?;
    let clang = sdk.join(format!(
        "ndk/{NDK}/toolchains/llvm/prebuilt/windows-x86_64/bin/clang.exe"
    ));
    let tools = sdk.join(format!("build-tools/{BUILD_TOOLS}"));
    let aapt = tools.join("aapt2.exe");
    let zipalign = tools.join("zipalign.exe");
    let jar = sdk.join(format!("platforms/{PLATFORM}/android.jar"));
    for path in [&clang, &aapt, &zipalign, &jar] {
        if !path.is_file() {
            return Err(format!("arquivo necessário ausente: {}", path.display()));
        }
    }
    checked(Command::new("jar").arg("--version"), "JDK jar")?;
    let out = create_output(&root)?;
    let cargo_dir = out.join("cargo");
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    checked(
        Command::new(cargo)
            .args(["build", "--locked", "--offline", "-p", "mesh-android-probe", "--target", "aarch64-linux-android"])
            .current_dir(&root)
            .env("CARGO_TARGET_DIR", &cargo_dir)
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .env("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER", &clang)
            .env("CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS", "-C link-arg=--target=aarch64-linux-android21 -C link-arg=-Wl,-z,max-page-size=16384"),
        "cargo build",
    )?;
    let stage = out.join("stage");
    let lib_dir = stage.join("lib/arm64-v8a");
    fs::create_dir_all(&lib_dir).map_err(|e| e.to_string())?;
    fs::copy(
        cargo_dir.join("aarch64-linux-android/debug/libmesh_android_probe.so"),
        lib_dir.join("libmesh_android_probe.so"),
    )
    .map_err(|e| format!("biblioteca nativa: {e}"))?;
    let base = out.join("base.apk");
    let apk = out.join("ideal-mesh-probe-unsigned.apk");
    checked(
        Command::new(&aapt)
            .args(["link", "-I"])
            .arg(&jar)
            .arg("--manifest")
            .arg(&manifest)
            .arg("-o")
            .arg(&base),
        "aapt2 link",
    )?;
    checked(
        Command::new("jar")
            .args(["--update", "--file"])
            .arg(&base)
            .args(["--no-compress", "-C"])
            .arg(&stage)
            .arg("lib/arm64-v8a/libmesh_android_probe.so"),
        "jar update",
    )?;
    checked(
        Command::new(&zipalign)
            .arg("-f")
            .arg("4")
            .arg(&base)
            .arg(&apk),
        "zipalign",
    )?;
    checked(
        Command::new(&zipalign).args(["-c", "4"]).arg(&apk),
        "zipalign check",
    )?;
    let badging = output(
        Command::new(&aapt).args(["dump", "badging"]).arg(&apk),
        "aapt2 badging",
    )?;
    let permissions = output(
        Command::new(&aapt).args(["dump", "permissions"]).arg(&apk),
        "aapt2 permissions",
    )?;
    if !valid_metadata(&badging, &permissions) {
        return Err("manifesto, ABI ou permissões inesperados".into());
    }
    Ok(apk)
}

fn main() -> ExitCode {
    if env::args_os().len() != 1 {
        eprintln!("uso: mesh-android-package");
        return ExitCode::from(1);
    }
    match package() {
        Ok(apk) => {
            println!("unsigned_apk={}", apk.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("empacotamento: {error}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_package_abi_and_activity() {
        let good = "package: name='org.idealmesh.androidprobe'\nnative-code: 'arm64-v8a'\nminSdkVersion:'21'\ntargetSdkVersion:'35'\napplication-debuggable\nlaunchable-activity: name='android.app.NativeActivity'";
        assert!(valid_metadata(good, "package: org.idealmesh.androidprobe"));
        assert!(!valid_metadata(
            good,
            "uses-permission: name='android.permission.INTERNET'"
        ));
        assert!(!valid_metadata(&good.replace("arm64-v8a", "x86_64"), ""));
        assert!(!valid_metadata(
            &good.replace("targetSdkVersion:'35'", "targetSdkVersion:'34'"),
            ""
        ));
        assert!(!valid_metadata(
            &good.replace("application-debuggable", ""),
            ""
        ));
        assert!(!valid_metadata(
            &good.replace("arm64-v8a'", "arm64-v8a' 'x86_64'"),
            ""
        ));
        assert!(!valid_metadata(
            &good.replace("org.idealmesh.androidprobe", "other"),
            ""
        ));
    }
}
