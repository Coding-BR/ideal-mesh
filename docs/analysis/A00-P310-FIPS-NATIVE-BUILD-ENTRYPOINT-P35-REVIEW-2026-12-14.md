# A00 P310 — entrypoint de build FIPS v0.5.3 para P35

Data: 14/12/2026. **Leitura estática do pin `f4a5b4a8e61e340e6be7551608109a5c399f8353`; nenhum build, script ou teste foi executado.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** tornar explícitas as dependências do primeiro perfil FIPS Linux x86_64 e separar um build offline da CI local ampla.
- **Escopo:** `Cargo.toml`, `Cargo.lock`, `build.rs`, `rust-toolchain.toml`, trechos relevantes de `.github/workflows/ci.yml` e `testing/ci-local.sh`. Apenas o root build entrypoint e os caminhos selecionados foram revisados; scripts transitivos/dependências não foram declarados seguros.
- **Interfaces afetadas:** plano P292, matriz P35, ficha FIPS, Etapa 00, inventário de candidatos, README e CHANGELOG. Sem alteração upstream, código próprio, snapshot ou arquitetura.
- **Riscos:** o alvo Linux GNU seleciona BlueZ/DBus mesmo com feature defaults vazias; cache/sistema incompleto pode tentar resolução online ou falhar. `build.rs` depende de Git para metadados embutidos. `ci-local.sh` inclui sudo, suites Docker/NAT e uma opção de limpeza de recursos; não é um comando neutro para o host.
- **Aceite:** identificar prerequisitos do perfil nativo, marcar limites de `ci-local.sh`, propor uma invocação Cargo travada/offline apenas para rodada futura e manter execução condicionada a P35.

## Evidência no pin

### Root `build.rs`

O script executa `git rev-parse --short=10 HEAD` e `git status --porcelain`, exportando `FIPS_GIT_HASH`/`FIPS_GIT_DIRTY`; quando esses comandos falham, os valores caem silenciosamente para hash vazio e estado limpo. Também lê `TARGET` e emite cfgs. Não há chamada de rede no root build script. Para `x86_64-unknown-linux-gnu`, `target_os=linux` e `target_env` não é `musl`, então o script define `bluer_available` e `ble_available`. O checkout P35 precisa preservar `.git` e registrar o commit/estado usados pelo artefato. [build.rs no pin](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/build.rs#L1-L64).

### Features e dependências nativas

`Cargo.toml` declara `default = []`, mas a dependência `bluer` não é opcional e está sob `cfg(all(target_os = "linux", not(target_env = "musl")))`. O lock resolve `bluer 0.17.4 → dbus 0.9.12 → libdbus-sys 0.2.7 → pkg-config 0.3.34`. Portanto, “sem features default” não remove a dependência BlueZ/DBus do alvo Linux GNU. [Manifest](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml#L36-L103) · [bluer/dbus no lock](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.lock#L362-L378) · [libdbus-sys/pkg-config](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.lock#L932-L943) · [libdbus-sys](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.lock#L1790-L1796).

A CI instala `libdbus-1-dev` nos jobs Clippy, pacote Linux e testes. O job de pacote Linux também instala `nftables`, valida `packaging/common/fips.nft` por `sudo nft -c` e depois roda `cargo build --release --bins --examples`. O toolchain fixado é `1.94.1`. Isso identifica dependências do runner; não prova que o host P35 já as tem nem que crates/fontes estão no cache offline. [Toolchain](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/rust-toolchain.toml) · [CI Clippy](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml#L148-L181) · [CI pacote Linux](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml#L235-L285) · [CI testes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml#L328-L368).

### Limites do runner local

`testing/ci-local.sh` anuncia `--build-only`, mas esse modo começa com `sudo nft -c`, executa build release, `cargo fmt`, Clippy all-features e default, e um build adicional com `profiling`; não passa `--locked`, `--offline` nem configura `CARGO_NET_OFFLINE`. O workflow normal, sem `--build-only`, inclui suites de Docker/NAT/gateway e cria recursos de rede. `--with-tor` opta por suites que exigem Tor ao vivo; `--reap` remove recursos Docker com certos rótulos/projetos e veths de chaos. Nenhuma opção foi executada. [Opções e suites](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/ci-local.sh#L1-L65) · [Estágio build](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/ci-local.sh#L610-L695).

## Consequência para P35

Após um laboratório P35 aceito e dependências preposicionadas, o comando de referência do job Linux pode ser adaptado sem mudar perfil/features para `CARGO_NET_OFFLINE=true cargo build --release --bins --examples --frozen`. Essa é apenas uma proposta derivada do YAML, não foi executada nem aprovada como comando final. Antes dela, registrar Rust `1.94.1`, compilador/linker nativos, `pkg-config`, headers/biblioteca DBus, cache Cargo e commit/estado Git. Não executar `apt-get` depois do corte de rede.

P313 qualifica o cache: como essa invocação inclui --examples, também requer dev-dependencies; os SBOMs P217/P218 as excluem. Cache normal/build isolado não prova a disponibilidade offline do comando.

Não usar `ci-local.sh` inteiro como substituto do build offline. O `--build-only` também não satisfaz por si só a política P35 de Cargo travado/offline e de não-root. A revisão cobre o root `build.rs`, manifest, lock e etapas listadas; não fecha scripts ou build scripts de toda a árvore de dependências. P35 continua sem host aceito, sem build/teste local, sem candidato executado; matriz N/D e Gate A00 PENDENTE.
