# A00 P312 — entradas não fixadas da geração FFI em rustables

Data: 14/12/2026. **Leitura estática de rustables 0.8.8 no perfil FIPS v0.5.3; nenhuma geração, build ou teste foi executado.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** determinar se o lockfile Cargo basta para reproduzir a FFI gerada durante a compilação de rustables.
- **Escopo:** dependência ativa P218, archive publicado rustables 0.8.8, build.rs, wrapper.h e src/sys.rs, além dos manifests pinados bindgen/clang-sys.
- **Interfaces afetadas:** plano P292, matriz P35, ficha FIPS, Etapa 00, candidatos, README e CHANGELOG. Sem mudança de código, snapshot, arquitetura ou decisão de adoção.
- **Risco:** Cargo.lock fixa a versão de bindgen e clang-sys, mas não fixa a biblioteca libclang carregada do host nem os headers UAPI de Linux usados para gerar os bindings.
- **Aceite:** separar as entradas host-side do lockfile e indicar os dados mínimos a guardar para comparar builds futuros.

## Evidência

O caminho normal/build do SBOM P218 alcança fips-mesh → rustables 0.8.8 → bindgen 0.72.1 → clang-sys 1.9.1. O manifest do archive rustables declara bindgen como build-dependency sem desativar features default. O build.rs cria Builder::default(), lê include/wrapper.h, chama generate() e grava sys.rs dentro de OUT_DIR. Em src/sys.rs, a crate inclui esse arquivo gerado durante cada build. [SBOM P218](A00-P218-NATIVE-LINUX-SBOMS-FIPS-LIBP2P-2026-12-13.md) · [Manifest rustables 0.8.8](https://docs.rs/crate/rustables/0.8.8/source/Cargo.toml) · [build.rs](https://docs.rs/crate/rustables/0.8.8/source/build.rs) · [src/sys.rs](https://docs.rs/crate/rustables/0.8.8/source/src/sys.rs).

O wrapper inclui linux/netlink.h, linux/netfilter/nfnetlink.h e linux/netfilter/nf_tables.h. Bindgen 0.72.1 ativa runtime por padrão e a feature runtime encaminha para clang-sys/runtime; o manifest também ativa clang_11_0. Assim, o build script usa a biblioteca compartilhada libclang e os headers encontrados pelo ambiente Clang. Nenhuma dessas entradas é identificada por uma versão de pacote em Cargo.lock. [wrapper.h](https://docs.rs/crate/rustables/0.8.8/source/include/wrapper.h) · [manifest bindgen 0.72.1](https://docs.rs/crate/bindgen/0.72.1/source/Cargo.toml) · [clang-sys 1.9.1](https://docs.rs/crate/clang-sys/1.9.1).

P233/P219 confirmam o archive Cargo e o hash de registry para esse perfil. Essa evidência fixa a entrada Rust publicada, mas não fornece uma cópia dos headers do SO nem do binário libclang. Como a saída é gerada de novo em OUT_DIR, o lockfile sozinho não permite afirmar que dois hosts produzirão o mesmo sys.rs. Esta é uma lacuna de proveniência do build, não uma diferença de ABI observada nem um defeito demonstrado. [P219 — checksums de archives](A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md) · [P233 — comparação source/archive](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md).

## Requisito para a futura rodada P35

Além do recibo proposto em P310/P311, registrar no host aceito:

1. distribuição e versão do pacote de headers UAPI Linux; hashes dos headers de entrada efetivamente lidos pelo bindgen;
2. versão, caminho resolvido e SHA-256 da biblioteca compartilhada libclang;
3. valores de BINDGEN_EXTRA_CLANG_ARGS e BINDGEN_EXTRA_CLANG_ARGS_* específica do alvo, se definida, inclusive quando ausentes;
4. SHA-256 do sys.rs gerado em OUT_DIR, ligado ao commit, lockfile, alvo e toolchain daquele build.

Guardar esses dados como proveniência do build e comparar o sys.rs antes de atribuir qualquer mudança a incompatibilidade. Para promover comportamento, ABI ou compatibilidade entre hosts, ainda serão necessários diff semântico e testes no laboratório aceito. Nenhum comando de build ou captura de headers foi feito nesta revisão.

P35 continua sem host aceito e a geração de bindings não foi executada. Matriz N/D; Gate A00 PENDENTE; nenhuma seleção.