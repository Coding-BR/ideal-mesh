# Inventário Android

Na raiz do projeto, execute `cargo run --locked -p mesh-platform-check`.

O comando verifica a presença de SDK, ferramentas de build, NDK, Java e javac no PATH e do alvo Rust `aarch64-linux-android` na toolchain ativa. Também informa conflitos entre as raízes de SDK. Não acessa aparelhos nem exibe caminhos locais.

O código de saída é 0 para inventário completo, 2 para incompleto e 1 para uso inválido. A presença dos arquivos não verifica versões compatíveis nem comprova um build. O inventário sempre informa `build_verified=false`.

## Ensaio de compilação Android

O arquivo `fixtures/android_abi_smoke.rs` exporta apenas uma função de versão. Ele permite verificar a compilação de uma biblioteca nativa sem incluir o runtime do projeto. No PowerShell, com o alvo Rust instalado e o NDK indicado disponível, execute na raiz

~~~powershell
$clang = Join-Path $env:ANDROID_HOME 'ndk\27.1.12297006\toolchains\llvm\prebuilt\windows-x86_64\bin\clang.exe'
New-Item -ItemType Directory -Force target/p494 | Out-Null
rustc --edition=2024 --target aarch64-linux-android --crate-type cdylib -C "linker=$clang" -C 'link-arg=--target=aarch64-linux-android21' tools/mesh-platform-check/fixtures/android_abi_smoke.rs -o target/p494/libandroid_abi_smoke.so
~~~

A versão de NDK e o nível de API são os usados no ensaio P494. Ajuste o caminho para a instalação local. O ensaio não gera APK nem executa em um dispositivo.

## Testes Windows sem linker MSVC

P499 verificou os pacotes sem dependências C usando a toolchain alternativa GNU LLVM. A toolchain padrão do projeto permanece inalterada. Em um terminal PowerShell separado, execute na raiz

~~~powershell
$tc = '1.100.1-x86_64-pc-windows-gnullvm'
rustup toolchain install $tc --profile minimal --component rust-mingw
rustup target add aarch64-linux-android --toolchain $tc
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = 'rust-lld'
$env:CARGO_TARGET_DIR = 'target/windows-gnullvm'
cargo "+$tc" test --locked -p mesh-platform-check -p mesh-android-probe
cargo "+$tc" run --locked -p mesh-platform-check
Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER,Env:CARGO_TARGET_DIR
~~~

Confira o código de saída de cada comando. A toolchain alternativa pode não atender dependências nativas de outros pacotes. O alvo Android instalado nela é separado do alvo da toolchain MSVC.
