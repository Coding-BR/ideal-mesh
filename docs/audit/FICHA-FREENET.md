# Ficha A00 — Freenet core

**Estado:** parcial; auditoria, revisão humana e gate A00 pendentes. Nenhuma nota ou decisão de adoção.

## Identificação e escopo

- **Projeto / papel:** [Freenet core](https://github.com/freenet/freenet-core), nó P2P para serviços, contratos WASM e estado compartilhado. É comparador de fundação de serviços, não roteador IP nem substituto direto de um motor de transporte.
- **Release / commit auditado:** `v0.2.176`, `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`; revisão datada de 11/12/2026.
- **Mantenedor:** os arquivos P0 consultados não identificaram lista de mantenedores; processo de segurança/resposta a incidentes está pendente.
- **Toolchain/perfil:** o manifest do core declara Rust `1.95`; P1 consultou o perfil Linux padrão e recursos opcionais separadamente. O perfil do Ideal Mesh e seus alvos não foram definidos.

## Licença e dependências

- O core aponta `license-file = "LICENSE.md"`; o texto é GNU AGPL versão 3 e o arquivo foi incluído na lista do crate `freenet 0.2.176` (P0/P9). A posição do upstream sobre `freenet-stdlib` LGPL e acesso por protocolo não substitui análise jurídica da distribuição planejada.
- O perfil Linux padrão alcança 406 pacotes e três componentes LGPL identificados (`freenet-crypto`, `freenet-stdlib`, `pav_regression`), além de MPL/CDLA no grafo consultado; nenhuma declaração SPDX ausente nesse subconjunto (P5). P1 consultou 858 pares crate/versão e encontrou 37 correspondências OSV; a lista completa exige triagem por recurso/chamada.
- O workspace fixa um fork de `freenet-quinn`/`freenet-quinn-proto`. P25 adiciona um snapshot CycloneDX para o perfil Linux padrão; ainda não há SBOM abrangente nem reconciliação completa de avisos/arquivos para todos os membros e formatos.

## Arquitetura, interfaces e confiança

- O núcleo executa contratos de terceiros em Wasmtime; limites/interrupções por epoch foram localizados, mas a eficácia sob ataque não foi validada. Defaults incluem `redb`, `trace`, `websocket` e `wasmtime-backend`; `trace-ot` é separado.
- Em release limpo, a checagem de versão no GitHub fica ativa por padrão; `--disable-auto-update` desativa-a e builds sujos também a pulam. O updater Rust sinaliza ao supervisor e confere o manifest de checksums com assinatura-set obrigatória. Já o instalador shell inicial, usado como `curl | sh`, avisa e continua com checksum sem verificar Ed25519 quando não encontra OpenSSL 3. Essa divergência de bootstrap requer resolução antes de recomendar o instalador; P27 não a executou. Custódia/rotação de chaves e proveniência do build não foram auditadas. O probe revela ao GitHub IP de saída, `User-Agent` e horário. Contratos e delegates constituem fronteira de código não confiável.
- No QUIC, a chave X25519 de transporte autentica o peer via TLS/XEdDSA. Peers conhecidos podem ser fixados à chave esperada; ingresso gateway sem chave conhecida aceita chave autoapresentada e prova de posse, não identidade externa do operador. Chave pode ser efêmera ou persistida como hexadecimal; Unix define modo `0600`; ACL Windows/keystore, recuperação e rotação não foram demonstradas.
- Telemetria principal está ligada por padrão durante alpha e usa `http://telemetry.freenet.org:4318` sem TLS no caminho observado. O envelope inclui timestamp, chave pública/endereço de peer, ID de transação, tipo e dados de evento; o help diz que conteúdo dos contratos não é enviado, mas o conjunto completo dos produtores/campos não foi inventariado. O pipeline OTel de métricas é separado e desligado por padrão.
- A API HTTP/WebSocket local faz bind loopback por padrão e pode acessar contratos, identidades e chaves. Hosted mode é opt-in: token e proxy TLS local separam usuários; fora dele, o contexto é single-user. Grants de app são evidência positiva de autorização local, durável e revogável por contrato, mas não credencial geral da malha.
- P2 limitou parte dos caminhos de Zstd/JSON; P26 cobre o fluxo geral de update/telemetria, e P27 triou parcialmente o bootstrap shell e os scripts de build raiz. P28 identificou etapas C/build para jemalloc, zstd/lzma, ring e Wasmtime/Cranelift. P29 confirmou que Zstd compila fonte C incluída por padrão no perfil observado, LZMA pode usar biblioteca do host ou fonte XZ incluída, e jemalloc usa `sh configure`/`make` salvo override; os ramos dependentes de ambiente não foram executados. P30 leu CI com Rust 1.95.0, testes/simulações declarados e cross-build musl com CPU baseline, além de flags de assinatura Ed25519/PQ e OIDC Azure em workflows manuais/de release. P31 confirmou que a compilação do signer do release por tag antecede a injeção das chaves, mas o dispatch manual compila com as chaves no ambiente; o gate restringe os manifestos a fixture não instalável. Regras reais de branch/ambiente e acesso aos secrets continuam sem verificação. Permanecem sem revisão todos os campos/eventos transmitidos, instaladores/plataformas, os demais alvos de build transitivos, Wasmtime/Cranelift e rotação de chaves de release. Revisão total de `unsafe`/FFI também pendente.

## Requisitos Ideal Mesh

- [P31 — fronteira de assinatura](../analysis/A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md) e [P32 — scripts de build](../analysis/A00-P32-BUILD-SCRIPT-NETWORK-SCREEN-2026-12-11.md): no release por tag o signer é compilado antes das chaves; no dispatch manual, a etapa de `cargo build` herda as chaves, embora só assine fixtures não instaláveis. Nos 56 scripts do perfil não foram encontrados downloads/rede diretos; ferramentas invocadas permanecem sem validação.
- [P34 — subprocessos](../analysis/A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md): Git é usado para proveniência local; jemalloc chama `sh configure`/`make`; `freenet-stdlib` pode chamar `flatc` e `cargo fmt` somente com `FREENET_REGEN_FLATBUFFERS`. Nenhuma ferramenta foi executada; comportamento transitivo permanece sem prova.
- [P35 — matriz e bancada](../analysis/A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md): além do perfil Linux x86_64, CI declara musl x86_64/ARM64, macOS ARM64/x86_64, Windows MSVC e WASM. Toolchains e resultados não foram verificados por build.
- [P36 — auxiliares de jemalloc](../analysis/A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md): build.rs copia a fonte para OUT_DIR, passa --with-version e chama sh configure/make; JEMALLOC_SYS_RUN_JEMALLOC_TESTS ativa make tests/make check. Ambiente, wrappers e limites de escrita não foram observados em execução.
- [P45 — app grants](../analysis/A00-P45-FREENET-APP-GRANT-LIFECYCLE-REVIEW-2026-12-11.md): token bearer forte com hash persistido, aprovação e uso limitados a loopback, revogação que fecha conexões; o grant não expira automaticamente no código revisto e não separa processos do mesmo usuário. Semântica de operação já encaminhada durante revogação permanece sem teste.
- [P46 — execução WASM](../analysis/A00-P46-FREENET-WASM-EXECUTION-BOUNDS-REVIEW-2026-12-11.md): Wasmtime preempta guest por época e limita cada memória a 256 MiB; funções host síncronas não podem ser interrompidas no meio da chamada, e o orçamento de arena não limita memória viva agregada. Saúde do ticker, cancelamento host e pressão concorrente permanecem pendentes; revisão estática, sem nota ou adoção.

| Critério | Evidência parcial | Lacuna |
|---|---|---|
| Serviços distribuídos | Contratos WASM, estado e delegates | Não substitui fundação de rede IP/transporte |
| Identidade de peer | Chave de transporte autenticada em QUIC | Gateway pode aceitar chave autoapresentada; identidade do operador/bootstrap não comprovada |
| Autorização local | App grants associados a contrato, persistentes e revogáveis | Não demonstram política interoperável por operação na malha |
| Segurança operacional | Wasmtime e limites de corpo local | Eficácia sob adversário, update, proxy/API e custo de recursos sem prova dinâmica |
| Licença/manutenção | Licença do core declarada AGPL; licença incluída no pacote | Efeito jurídico e governança de fork/mantenedores pendentes |

## Verificações, riscos e decisão

- **Executado:** leitura estática P0/P2/P14–P16, OSV/grafos de metadados P1/P5, listagem do pacote P9. Testes de grants foram lidos, não executados. **Não executado:** scripts/build upstream, testes, fuzzing, rede, interoperabilidade, benchmark ou hardware.
- **Riscos prioritários:** compatibilidade AGPL e dependências LGPL no perfil normal; update dependente do GitHub; telemetria remota por HTTP ligada por padrão com identificador chave/endereço; API local privilegiada; execução de contratos; proveniência/manutenção do fork QUIC; persistência de segredo e bootstrap.
- **Pontuação:** todos os critérios N/D. Requisitos eliminatórios e distribuição ainda precisam de revisão.
- **Decisão:** pendente como camada de serviços especializada; não pontuar como alternativa direta a FIPS ou libp2p.
- **ADR/snapshot/rollback:** sem ADR de seleção, snapshot de build ou plano de fallback específico. Evidência parcial: [P0](../analysis/A00-P0-STATIC-REVIEW-2026-12-11.md), [P1](../analysis/A00-P1-OSV-TRIAGE-2026-12-11.md), [P2](../analysis/A00-P2-CALLPATH-REVIEW-2026-12-11.md), [P5](../analysis/A00-P5-LICENSE-PROFILE-REVIEW-2026-12-11.md), [P9](../analysis/A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md), [P14](../analysis/A00-P14-IDENTITY-AUTH-FIPS-FREENET-LIBP2P-2026-12-11.md), [P15](../analysis/A00-P15-LOCAL-CONTROL-REVIEW-2026-12-11.md), [P16](../analysis/A00-P16-SERVICE-IDENTITY-AUTH-REVIEW-2026-12-11.md), [P25/SBOM](../analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md), [P26](../analysis/A00-P26-UPDATE-TELEMETRY-2026-12-11.md), [P27](../analysis/A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md), [P28](../analysis/A00-P28-BUILD-SCRIPT-STATIC-SCREEN-2026-12-11.md), [P29](../analysis/A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md), [P30](../analysis/A00-P30-CI-WORKFLOW-REVIEW-2026-12-11.md), [P31](../analysis/A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md).
