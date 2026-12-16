# Sonda Android P495

Atividade nativa Rust para verificar compilação, instalação e desenho em Android. A tela informa que a rede está desligada. A sonda não implementa o protocolo, não pede permissões e não troca mensagens.

No Windows x86_64, o comando `cargo run --locked -p mesh-android-package` gera e verifica um APK não assinado com as versões de SDK indicadas abaixo. Ele usa Cargo offline, não instala o aplicativo e informa o caminho da saída em `target/android-probe-package`. Consulte P503 para os pré-requisitos e limites.

## Compilar e empacotar

No PowerShell, a partir da raiz, com Rust 1.100.1, alvo `aarch64-linux-android`, NDK 27.1.12297006, SDK 35, build-tools 36.0.0 e JDK disponíveis

~~~powershell
$sdk = $env:ANDROID_HOME
$bt = Join-Path $sdk 'build-tools\36.0.0'
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = Join-Path $sdk 'ndk\27.1.12297006\toolchains\llvm\prebuilt\windows-x86_64\bin\clang.exe'
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS = '-C link-arg=--target=aarch64-linux-android21 -C link-arg=-Wl,-z,max-page-size=16384'
cargo build --locked -p mesh-android-probe --target aarch64-linux-android
Remove-Item Env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER,Env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS
New-Item -ItemType Directory -Force target/p495/stage/lib/arm64-v8a | Out-Null
Copy-Item target/aarch64-linux-android/debug/libmesh_android_probe.so target/p495/stage/lib/arm64-v8a/ -Force
& "$bt/aapt2.exe" link -I "$sdk/platforms/android-35/android.jar" --manifest tools/mesh-android-probe/AndroidManifest.xml -o target/p495/base.apk
jar --update --file target/p495/base.apk --no-compress -C target/p495/stage lib/arm64-v8a/libmesh_android_probe.so
& "$bt/zipalign.exe" -f 4 target/p495/base.apk target/p495/ideal-mesh-probe-unsigned.apk
& "$bt/zipalign.exe" -c 4 target/p495/ideal-mesh-probe-unsigned.apk
& "$bt/aapt2.exe" dump badging target/p495/ideal-mesh-probe-unsigned.apk
~~~

Verifique o código de saída de cada comando antes de prosseguir. O APK resultante é **não assinado**. A assinatura de depuração e a instalação devem ocorrer apenas no ambiente de teste autorizado. Não inclua chaves ou APKs assinados no repositório.

No ensaio de depuração, `run-as org.idealmesh.androidprobe cat files/ideal_mesh_probe_state` lê o marcador local escrito pela atividade. `frame_rendered` indica que o buffer foi desenhado e enviado à janela. O marcador não comprova conectividade.
