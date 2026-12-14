# A00 P294 — efeitos e pré-condições da CLI de governança

Data: 14/12/2026. **Inventário estático do código local; nenhuma CLI, build, teste, fetch ou extração foi executada nesta revisão.** Gate G0 permanece documentado como validado anteriormente por CI; Gate A00 segue PENDENTE.

## Objetivo e escopo

Classificar os subcomandos da ferramenta `mesh-architecture` por leitura, escrita, subprocessos e possível egress para orientar qualquer validação futura. Fonte examinada: despacho em `main.rs` e implementações locais de SBOM, atlas, pins e comparação de fontes. Não cobre cada biblioteca Cargo nem substitui execução controlada.

## Inventário por subcomando

| Comando | Efeito observado no código | Subprocessos / rede | Pré-condição antes de executar |
|---|---|---|---|
| `check`, `diff V1 V2` | Lê e valida snapshots; `diff` imprime JSON. | Nenhum subprocesso observado; sem egress no caminho examinado. | Leitura local dos snapshots suficiente; não altera arquivos. |
| `receipt V TARGET REPORT` | Lê snapshot/relatório, calcula hashes e imprime recibo; recusa árvore Git suja. | Consulta `git status --porcelain` e `git rev-parse HEAD`; sem fetch. | Fixar os caminhos e aceitar que o recibo é local/não assinado, não prova build. |
| `atlas` | Lê snapshots/template e grava `architecture/atlas.html`. | Nenhum subprocesso ou rede no caminho examinado. | Confirmar o artefato esperado e comparar o diff após geração. |
| `sbom cargo ...` | Lê manifest/lock/metadados e escreve SBOM no caminho `--output` ou stdout. | `cargo metadata --offline --locked`, `cargo tree --offline --locked`, `git status/rev-parse` e `rustc -vV`. Cargo offline requer fontes/cache locais completos; flags não são substituto da política de rede do SO. | Usar manifest, package/feature e destino conferidos; isolamento de `CARGO_HOME` e sem credenciais. Não usar `--output` dentro do checkout sem revisar o diff. |
| `atlas cargo ...`, `cargo-svg ...`, `cargo-evidence ...` | Lê JSON/CSV indicados e cria diretório/CSV, JSON ou SVG no `OUT_DIR`. | Nenhum subprocesso ou rede observados nessas rotinas. | Conferir todos os caminhos de entrada e usar uma pasta de saída dedicada, vazia e dentro da área de trabalho. |
| `atlas cargo-sourcepins ...` | Lê `.crate` e metadados, gera CSV/JSON no `OUT_DIR`. | Executa `tar -xOf` para membro fixo e, em caso de ausência, `tar -tf`; sem clone ou fetch. O conteúdo extraído vai a stdout da ferramenta, não a arquivo descompactado. | Tratar archives como não confiáveis; validar a versão/hash de entrada e escolher saída descartável. O inventário não avaliou o binário `tar` instalado no host. |
| `atlas cargo-sourcecompare ...` | Reserva diretórios temporários, clona/faz checkout das fontes por commit, executa `git clean -fdx` apenas nesse clone temporário antes do checkout, empacota fontes, compara archives e grava CSV/JSON em `OUT_DIR`; limpa repositórios e temporários ao concluir. | Faz `git fetch` de remotes HTTPS e roda `cargo package --no-verify` com `CARGO_NET_OFFLINE=false` e retry habilitado; Cargo pode acessar crates.io. `--fetch-submodules` também baixa submódulos. O config criado nega protocolos Git exceto HTTPS, desativa helpers/terminal prompt e configura hooks vazios. Usa `tar` para listar e extrair archives em diretório temporário. | Não executar dentro do perfil estritamente offline P35: o caminho impõe acesso HTTPS/Cargo e não oferece opção offline/local-mirror. Para usar no futuro, adicionar modo explícito com repositórios espelhados e cache Cargo pré-carregados, ou aprovar uma política de rede isolada própria antes do ensaio. |

Para `cargo-sourcecompare`, o source limita archive a 25 MiB compactados e 512 MiB expandidos, valida raiz/membros/tipos de arquivo e verifica containment dos arquivos extraídos. `TempRoot::drop` só chama `remove_dir_all` depois de canonicalizar o caminho, confirmar o diretório temporário do SO e aceitar prefixos P233–P235. Esses são guards visíveis no source; não constituem teste dinâmico do extractor, dos utilitários externos ou de todas as condições de falha.

## Leitura do gate de segurança

O workflow `.github/workflows/architecture.yml` chama `cargo fmt`, `cargo test`, validação/diff de snapshots e `atlas`, seguido por `git diff --exit-code -- architecture/atlas.html`. O relatório G0 existente registra que o CI validou a ferramenta nos commits indicados; esta revisão não consultou nem declara status de CI do HEAD atual e não repetiu comandos.

As rotinas de análise de dependências e pinagem são diferentes do fluxo simples de snapshots. `cargo-sourcecompare` não deve ser tratado como leitura local/offline: mesmo com arquivos já presentes, ele cria remotes e faz `git fetch`, e a chamada Cargo define `CARGO_NET_OFFLINE=false`. Isso conflita com a política de bancada P35, que proíbe egress e exige Cargo offline para execuções isoladas. A ausência de uma opção offline é uma lacuna da ferramenta de análise; nenhum candidato ou pacote foi executado nesta revisão.

## Sequência recomendada para validação futura

1. Preservar os resultados G0 já registrados e usar somente comandos sem escrita para checagem/diff quando houver autorização para executar a CLI.
2. Revisar o arquivo gerado antes de usar `atlas`; manter comparação explícita do HTML no CI.
3. Para SBOM, SVG, evidência e source pins, fixar entradas por hash e direcionar outputs a uma pasta descartável separada do checkout.
4. Manter `cargo-sourcecompare` bloqueado sob o perfil P35 atual até que exista caminho offline/local-mirror, ou uma política de egress isolada revisada e explicitamente compatível com o gate.
5. Registrar a nova execução e evidência antes de atualizar G0; não confundir CLI de governança ou comparação de source com validação de runtime/candidato.

## Resultado e limites

A toolchain `1.100.1` estava instalada/ativa nesta máquina e `Cargo.lock` estava rastreado no Git, verificados por leitura de configuração e `rustup toolchain list`. O workspace contém a ferramenta `mesh-architecture`; os testes de G0 descritos nos registros são históricos e não foram reexecutados nesta rodada. A inspeção não demonstra segurança do `tar`, reprodutibilidade de subprocessos ou estado de CI do commit atual.

Sem alteração de código, lockfile, dependência, workflow, score, arquitetura ou snapshot. Nenhum teste/build/script/fetch foi executado; matriz permanece N/D e Gate A00 PENDENTE.

## Referências

- [Despacho CLI](../../tools/mesh-architecture/src/main.rs), [SBOM](../../tools/mesh-architecture/src/sbom.rs), [atlas](../../tools/mesh-architecture/src/dependency_atlas.rs).
- [Pins de archive](../../tools/mesh-architecture/src/dependency_atlas/source_pins.rs), [comparação de fontes](../../tools/mesh-architecture/src/dependency_atlas/source_compare.rs).
- [P35 — política da bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md), [G0 — resultado CI](G0-CI-GOVERNANCE-VALIDATION-2026-12-12.md).
