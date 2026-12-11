# A00 P36 — revisão estática de auxiliares nativos

Data: 11/12/2026.

## Objetivo, escopo e critério de aceite

Objetivo: esclarecer o comportamento indireto e os limites de escrita dos programas nativos chamados pelos caminhos de AWS-LC e jemalloc já destacados em P29/P34. O escopo é documental e restrito aos perfis Linux P25: rust-libp2p v0.57.1 (noise,quic, sem defaults) e Freenet v0.2.176 (defaults).

Critério de aceite: registrar as versões-fonte, condições de ambiente que mudam o caminho, comandos auxiliares visíveis, área de escrita indicada pelo chamador, sinais de rede e lacunas que precisam entrar na futura bancada. Nenhum build, script, teste ou programa de candidato foi executado. Não houve alteração de interface ou arquitetura; nenhum snapshot novo é aplicável.

## Fontes e método

- Perfis e commits raiz: P25 — FIPS f4a5b4a8e61e340e6be7551608109a5c399f8353, Freenet b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac, rust-libp2p 2fed78f074af91e0c7440eedd08b8f898ad4a3fe.
- Crates lidos estaticamente nas fontes Cargo locais: aws-lc-sys 0.45.0 (builder/main.rs, builder/cmake_builder.rs, aws-lc/CMakeLists.txt, aws-lc/cmake/go.cmake, aws-lc/crypto/CMakeLists.txt e aws-lc/crypto/fipsmodule/CMakeLists.txt) e tikv-jemalloc-sys 0.6.1+5.3.0-1-ge13ca993e8ccb9ba9847cc330696e02839f328f7 (build.rs, configure/configure).
- Busca textual dirigida por comandos de download/fetch nos arquivos CMake e configuração examinados, seguida da leitura dos trechos chamados. Ela não observa comportamento de CMake, Go, Perl, shell, compiladores ou make.
- O ambiente que gerou as árvores Cargo P25 não registra overrides de build. Portanto, as rotas condicionais abaixo não identificam retroativamente qual ferramenta seria selecionada em execução.

## AWS-LC — rust-libp2p Linux noise,quic

| Evidência | Leitura estática |
|---|---|
| Seleção no perfil | P29 registra aws-lc-sys 0.45.0 com prebuilt-nasm; bindgen e fips não aparecem. Isso não fixa se o build efetivo usa AWS-LC sistêmico, cc ou CMake. |
| Override que altera a rota | AWS_LC_SYS_NO_PREGENERATED_SRC=1 (também aceito com sufixo de alvo, conforme o código do crate) força o builder CMake. Nesse modo, o chamador ativa DISABLE_GO=OFF e DISABLE_PERL=OFF. |
| Rota CMake pregenerada | Quando NO_PREGENERATED_SRC está desativado e CMake é escolhido, o crate passa DISABLE_GO=ON e DISABLE_PERL=ON no caminho não FIPS. Também define BUILD_TESTING=OFF, BUILD_TOOL=OFF e ENABLE_SOURCE_MODIFICATION=OFF. GENERATE_RUST_BINDINGS tem default OFF no CMake e o perfil não seleciona bindgen. |
| Comandos Go visíveis | Com Go habilitado, aws-lc/crypto/CMakeLists.txt pode executar go run err_data_generate.go para gerar err_data.c. Os helpers go run/go build em cmake/go.cmake alimentam ferramentas usadas pelo ramo FIPS; fips está ausente no perfil P25. Não foi avaliado o comportamento de rede do executável Go nem se módulos seriam consultados em outros perfis. |
| Rede e fonte | A busca dirigida não encontrou FetchContent, ExternalProject, file(DOWNLOAD), GIT_REPOSITORY, curl ou wget nos CMake examinados. A ausência é evidência lexical limitada, não prova de ausência de rede em ferramentas filhas ou wrappers. O pacote Cargo contém err_data_generate.go, sem go.mod/go.sum na raiz do subdiretório AWS-LC. |
| Escrita | O builder desativa explicitamente modificação da fonte (ENABLE_SOURCE_MODIFICATION=OFF) e os comandos CMake geram artefatos na árvore de build. Isso descreve a configuração passada, sem verificar o comportamento de uma execução. |

Não foi capturada uma lista dos overrides nem o executável nativo selecionado no ambiente P25; AWS_LC_SYS_CMAKE_BUILDER também pode influenciar a escolha do CMake. Logo, a fonte sustenta condições e opções, não uma conclusão sobre o build efetivo.

## jemalloc — Freenet Linux defaults

- Sem JEMALLOC_OVERRIDE, build.rs copia a fonte vendorizada e configure para OUT_DIR/build, remove primeiro uma pasta OUT_DIR/build existente, roda sh configure nessa pasta e depois make. O prefixo de instalação aponta a OUT_DIR; make install_lib_static install_include coloca os artefatos solicitados ali. O caminho de override pode apontar para uma biblioteca já existente e retornar antes da compilação.
- O script deriva --with-version da versão Cargo (5.3.0-1-ge13ca993e8ccb9ba9847cc330696e02839f328f7). Como configure recebe essa opção, o ramo de versão com git rev-parse/git describe e o fallback textual missing_version_try_git_fetch_tags não são selecionados por esse caminho. O texto do fallback não invoca git fetch.
- A varredura dirigida não encontrou curl, wget ou comando de fetch remoto no configure/configure. Isso não cobre comportamento de sh, make, compiladores, wrappers ou variáveis herdadas.
- JEMALLOC_SYS_RUN_JEMALLOC_TESTS ativa uma rota extra que chama make tests e make check. É uma variável de ambiente, não uma conclusão derivada apenas da feature Cargo debug; o ambiente P25 não registra se ela estava definida. Nenhuma dessas rotinas foi executada nesta revisão.
- O build script recebe CC/flags do compilador e pode herdar MAKEFLAGS/CARGO_MAKEFLAGS; assim, OUT_DIR é a área de build indicada pelo chamador, mas a fronteira de escrita e a atividade externa das ferramentas ainda precisam ser observadas numa VM sem credenciais e sem egress.

## Ajuste da política de bancada

P35 já exige bloqueio de rede no SO, porque --frozen e CARGO_NET_OFFLINE=true só restringem Cargo. Para estes dois caminhos, a futura execução também deve registrar/limpar ou fixar AWS_LC_SYS_NO_PREGENERATED_SRC (incluindo variante por alvo), AWS_LC_SYS_CMAKE_BUILDER, JEMALLOC_OVERRIDE e JEMALLOC_SYS_RUN_JEMALLOC_TESTS; registrar hashes/versões de CMake, Go, Perl, shell, compilador C/C++ e make se forem selecionados; e comparar mudanças na cópia temporária e em OUT_DIR. Falta de ferramenta ou cache deve interromper o ensaio em vez de liberar rede para completar a instalação.

## Resultado, risco residual e decisão

Esta rodada esclarece condições para preparar a bancada e reduz a ambiguidade sobre downloads diretos e escrita de fonte nesses dois crates. Não comprova isolamento, build offline, comportamento do compilador ou sucesso dos candidatos. O ambiente efetivo de P25, wrappers, PATH e comportamento das ferramentas externas continuam sem evidência; revisar esses pontos em laboratório isolado permanece pendente. Nenhum candidato foi pontuado, adotado ou integrado. Gate A00 continua PENDENTE.
