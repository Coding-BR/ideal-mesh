# A00 P32 — triagem de rede nos scripts de build

Data: 11/12/2026.

## Escopo e método

Triagem estática dos alvos `custom-build` presentes nos grafos P25: FIPS 44, Freenet 56 e rust-libp2p 28. Um scanner temporário em Python padrão cruzou os snapshots de `cargo tree --offline --locked` e `cargo metadata`, depois procurou clientes HTTP/TCP, comandos `curl`/`wget`, download/fetch e operações Git remotas nos arquivos dos scripts. Ocorrências foram lidas manualmente. O scanner não foi adicionado ao repositório e nenhum script foi executado.

## Resultado

- Não foram encontrados usos de cliente HTTP/TCP (`reqwest`, `ureq`, `hyper`, sockets) ou chamadas a `curl`/`wget`/download nos 128 alvos associados aos três perfis.
- Os usos literais de `Command::new("git")` encontrados consultam apenas metadados locais (`rev-parse HEAD`, `status --porcelain`) em FIPS, Freenet, Cranelift e Wasmtime. Não fazem clone, fetch ou acesso remoto.
- Três marcadores de “git submodule update” em `aws-lc-sys` são texto de diagnóstico para uma pasta de fonte ausente; não são execução do comando.
- O build script de `freenet-stdlib` só chama `flatc` e `cargo fmt` no caminho opcional `FREENET_REGEN_FLATBUFFERS`; a URL da release do FlatBuffers aparece em mensagens de erro. Não há download implementado nesse script.

## Interpretação e limites

O resultado reduz a evidência de downloads diretamente iniciados pelos scripts Rust selecionados; não prova que o build completo é offline ou seguro. Variáveis como `CC`, wrappers de Rust, CMake, `configure`, `make`, `flatc` e outras ferramentas externas podem ter comportamento próprio. A busca textual pode perder chamadas indiretas, código gerado, FFI ou lógica embutida em dependências nativas. Os scripts restantes não foram revisados linha a linha.

Próximo passo: continuar a revisão manual dos scripts e ferramentas chamadas, fixar versões/proveniência dessas ferramentas e verificar workflows em ambiente isolado antes de qualquer build de candidato. Nenhuma nota, adoção ou mudança de arquitetura; gate A00 permanece PENDENTE.
