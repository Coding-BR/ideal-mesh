# A00 P313 — cobertura dos SBOMs para builds, exemplos e testes P35

Data: 14/12/2026. **Conciliação documental dos perfis P217/P218 com P292/P310; nenhuma dependência foi compilada e nenhum teste foi executado.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** determinar que parte do cache e das dependências P35 é demonstrada pelos SBOMs normais/build já versionados.
- **Escopo:** perfis Freenet v0.2.177, FIPS v0.5.3 e rust-libp2p v0.57.1; comandos e alvos propostos em P292/P310; sem alterar os artefatos CycloneDX existentes.
- **Interfaces afetadas:** plano P292, matriz P35, ficha FIPS, Etapa 00, candidatos, README e CHANGELOG. Sem mudança de código, dependência, snapshot, arquitetura ou seleção.
- **Risco:** a lista de dependências versionada exclui dev-dependencies, mas P310 pede compilação de exemplos e P292 pede suites de teste. Um cache preparado apenas com o grafo normal/build pode não satisfazer Cargo offline.
- **Aceite:** delimitar os perfis que os SBOMs provam e registrar os grafos adicionais necessários antes de congelar o cache P35.

## Perfis que os SBOMs cobrem

Os arquivos P217/P218 foram revalidados localmente: todos registram host e alvo x86_64-unknown-linux-gnu, commits e hashes dos locks previstos, e arestas normal,build com dev excluído.

| Candidato | Pacote e perfil registrado | Nós / arestas | Alinhamento com P292 |
|---|---|---:|---|
| Freenet | freenet 0.2.177, default features | 403 / 1.169 | Sim; pin e perfil runtime default |
| FIPS | fips-mesh 0.5.3, default features | 303 / 700 | Sim; pin e perfil default |
| rust-libp2p | libp2p 0.57.1, sem defaults, noise,quic | 206 / 496 | Sim; combinação P25/P292 |

Os três documentos são catálogos do grafo normal/build para esses perfis x86_64 específicos. Eles não contêm dev-dependencies. Assim, são evidência da seleção Cargo de produção correspondente, não um inventário integral de toda compilação ou suíte citada em P292. Os hashes e metadados exatos permanecem nos arquivos P217/P218. [P217](A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md) · [P218](A00-P218-NATIVE-LINUX-SBOMS-FIPS-LIBP2P-2026-12-13.md) · [Plano P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).

## Dev-dependencies exigidas por P292/P310

O Cargo Book define dev-dependencies como entradas usadas para compilar testes, exemplos e benchmarks. O comando P310 cargo build --release --bins --examples --frozen, portanto, precisa do grafo de dev-dependencies dos exemplos; a aresta normal/build dos SBOMs atuais não demonstra que esse cache estará disponível. Isso é uma falta de evidência/cache, não uma falha de build observada. [Cargo Book — dev-dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) · [cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html).

P292 também prevê Nextest para FIPS e Freenet, suites/fixtures de testes e testes de Relay no rust-libp2p. Antes dessas execuções, P35 precisa de um catálogo de dependências que inclua dev para cada pacote, target e conjunto de features realmente executado. As dependências de scripts shell e ferramentas externas dessas suites continuam sendo um inventário separado.

P292 inclui ainda um teste de runtime FIPS que exige semântica real de usize de 32 bits. Nenhum dos três SBOMs cobre esse alvo. O triple e ambiente de runtime de 32 bits ainda precisam ser fixados; só então cabe gerar um perfil Cargo normal/build/dev separado para cache e recibo. Cross-compilação por si só não satisfaz a execução runtime prevista.

## Toolchain e proveniência

P217/P218 registram que a geração desses SBOMs usou Rust/Cargo 1.100.1. Os pins FIPS e Freenet declaram toolchains 1.94.1 e 1.95.0, respectivamente. Essa diferença não demonstra divergência de dependências porque os BOMs fixam hashes de Cargo.lock, mas deve permanecer explícita: o recibo de cada ensaio deve separar a ferramenta usada para gerar o grafo da toolchain do candidato usada para compilar/testar. [Toolchain FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/rust-toolchain.toml) · [Toolchain Freenet](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/rust-toolchain.toml).

## Ajustes para P35

Antes de declarar um cache offline completo:

1. manter os SBOMs P217/P218 como referência normal/build dos três perfis x86_64;
2. preparar um inventário de dev-dependencies para cada suite/test target incluído em P292 e para os exemplos FIPS do comando P310;
3. fixar o alvo de runtime FIPS 32-bit e gerar seu catálogo próprio, incluindo dev quando a suite exigir;
4. no recibo, registrar Cargo/toolchain do gerador e rustc/Cargo efetivos do candidato, alvo, features e hash de cada catálogo;
5. manter ferramentas de shell, pacotes de SO e inputs bindgen/DBus dos P310–P312 no inventário do laboratório.

Nenhum perfil de teste foi gerado nesta revisão. P35 continua sem host aceito, sem cache congelado e sem execução de candidato; matriz N/D e Gate A00 PENDENTE.