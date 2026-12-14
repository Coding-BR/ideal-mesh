# Registro de mudança — entrypoint FIPS para P35 (P310)

- **Data:** 14/12/2026.
- **Objetivo:** revisar pré-requisitos e efeitos do build nativo FIPS v0.5.3 antes da bancada P35.
- **Escopo:** leitura estática do manifest, lock, `build.rs`, toolchain, jobs CI e etapas do runner `ci-local.sh` no SHA P292.
- **Interfaces afetadas:** P292, matriz P35, ficha FIPS, Etapa 00, candidatos, README e CHANGELOG; sem alteração de código, snapshot ou arquitetura.
- **Riscos e limites:** Linux GNU ativa `bluer`/DBus apesar de `default=[]`; `build.rs` precisa de metadados Git; `ci-local.sh` tem `sudo`, Cargo sem flags offline/locked e suites Docker/NAT. A análise não cobre todos os build scripts transitivos.
- **Critério de aceite:** registrar dependências system/Cargo, indicar limite do runner local e condicionar qualquer execução à bancada P35.
- **Resultado:** comando candidato `cargo build --release --bins --examples --frozen` com `CARGO_NET_OFFLINE=true`, ainda não executado; Rust `1.94.1`, DBus/pkg-config, toolchain nativa, cache e `.git` devem estar preparados.
- **Verificação:** apenas leitura read-only das fontes GitHub no SHA fixado; nenhum teste, build, benchmark ou script local foi executado.
