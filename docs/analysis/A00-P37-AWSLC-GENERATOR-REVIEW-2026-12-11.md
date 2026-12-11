# A00 P37 — geradores Go e Perl do AWS-LC

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir o caminho de geração de código que P36 delimitou no aws-lc-sys 0.45.0, identificando arquivos de entrada/saída e sinais estáticos de rede ou execução de subprocessos dentro dos geradores.

Escopo: perfil P25 de rust-libp2p v0.57.1, Linux x86_64, sem defaults e com noise,quic. Leitura limitada ao CMake de crypto, ao gerador err_data_generate.go e aos arquivos Perl empacotados. Nenhum comando Go, Perl, CMake, build ou teste foi executado.

Aceite: distinguir chamadas de ferramentas feitas pelo CMake do comportamento visível nos geradores; documentar a saída de arquivos, os limites da varredura e as condições que ativam o ramo.

## Evidências

- O perfil P25 usa aws-lc-sys 0.45.0 com prebuilt-nasm; P29 não encontrou features bindgen ou fips. P36 registrou que o caminho CMake pregenerado desativa Go e Perl, enquanto AWS_LC_SYS_NO_PREGENERATED_SRC força CMake e os ativa no modo não FIPS. O ambiente usado em P25 não registra esses overrides.
- Com Perl disponível, crypto/CMakeLists.txt define perlasm: cria o diretório de destino no CMAKE_CURRENT_BINARY_DIR e chama PERL_EXECUTABLE com um script local, estilo de assembly e caminho de saída. Sem Perl, ou com a rota pregenerada, CMake usa código de generated-src. A árvore contém 75 arquivos .pl; a busca textual nos arquivos empacotados por system/exec/qx, pipes de open, módulos de rede e clientes curl/wget não encontrou código correspondente. As ocorrências de URLs na varredura são comentários. Esta triagem lexical não interpreta Perl nem todas as rotas por arquitetura.
- err_data_generate.go importa apenas pacotes da biblioteca padrão (bufio, bytes, errors, flag, fmt, io, os, sort, strconv, strings). O programa abre o diretório atual (configurado pelo CMake para aws-lc/crypto/err), lê arquivos locais com sufixo .errordata e escreve o código gerado em stdout. O CMake declara err_data.c como saída e redireciona stdout para CMAKE_CURRENT_BINARY_DIR/err_data.c.
- O helper genérico go.cmake declara go run/go build para ferramentas de dependências Go no ramo FIPS. Essa configuração não é selecionada pelo perfil P25 sem a feature fips. O gerador de erros do ramo normal é um arquivo Go isolado e, no pacote Cargo examinado, não há go.mod/go.sum na raiz da subárvore AWS-LC.
- A revisão do texto-fonte não encontrou chamada direta de rede nos geradores examinados. Isso não restringe o comportamento do executável Go/Perl, dos programas CMake, do PATH ou de wrappers e não comprova que a rede seria bloqueada.

## Impacto na bancada e decisão

O caminho pregenerado não requer Perl/Go para esses geradores. Se o override sem fontes pregeneradas for usado, registrar versão e hash de Go/Perl/CMake, manter egress bloqueado no SO e verificar que os artefatos gerados ficaram no diretório de build. A busca por ferramentas deve parar quando faltar cache/versão fixada; não liberar downloads para completar o ensaio. O perfil P25 não contém evidência do override que efetivamente teria sido usado.

Esses são auxiliares de build de uma dependência upstream, não um novo runtime Ideal Mesh; não mudam interfaces nem ADRs. Nenhuma alteração arquitetural ou snapshot é aplicável. Sem execução, testes, pontuação ou adoção; gate A00 continua PENDENTE.
