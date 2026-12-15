# A00 P470 — caminhos de `zstd-safe` no Freenet

P467 encontrou 12 avisos para `zstd-safe` 7.2.4 no [SBOM P217](sbom/A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json). Esta análise compara as condições dos avisos com o código do [Freenet fixado](https://github.com/freenet/freenet-core/tree/725d894a545d5c80abed12f53253413d800f336f). Não houve execução do candidato.

## Evidência observada

Em [wire_compression.rs](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/wire_compression.rs#L178-L205), a compressão usa `bulk::Compressor` com `WindowLog`, tamanho e checksum. A descompressão usa `stream::raw::Decoder` com `WindowLogMax`. Os caminhos [limitado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/wire_compression.rs#L309-L360) e [incremental](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/wire_compression.rs#L636-L710) passam slices inicializados a `run_on_buffers` e propagam o erro antes de usar a contagem de bytes.

No [wrapper 0.13.3](https://docs.rs/crate/zstd/0.13.3/source/src/stream/raw.rs), `run_on_buffers` usa `OutBuffer::around` e o decoder chama `DCtx::decompress_stream`. Na [fonte 7.2.4](https://docs.rs/crate/zstd-safe/7.2.4/source/src/lib.rs), `around` começa na posição zero e `WriteBuf` para `[u8]` não altera comprimento. A posição do wrapper FFI ainda é confirmada ao sair da chamada, inclusive em erro. Isso torna 0403 prioritário para verificação dos limites e da propagação de erros.

Os archives `zstd` 0.13.3 e `zstd-safe` 7.2.4 coincidiram com os SHA-256 de P217. Foram comparados com os membros dos archives os dois manifests e os arquivos `zstd/src/stream/raw.rs`, `zstd/src/bulk/compressor.rs` e `zstd-safe/src/lib.rs`. O [compressor bulk](https://docs.rs/crate/zstd/0.13.3/source/src/bulk/compressor.rs) carrega o dicionário vazio em `new` e usa `compress2`.

## Condições por aviso

| RustSec | Condição descrita | Observação no pin |
| --- | --- | --- |
| [0395](https://rustsec.org/advisories/RUSTSEC-2026-0395.html) | `StableInBuffer` em `set_parameter` | O parâmetro é experimental. A chamada observada usa `WindowLog`. |
| [0396](https://rustsec.org/advisories/RUSTSEC-2026-0396.html) | Leitura de tabela seekable inválida | A feature `seekable` não aparece habilitada explicitamente. |
| [0397](https://rustsec.org/advisories/RUSTSEC-2026-0397.html) | `OutBuffer::around_pos` além do comprimento inicializado | O wrapper usa `around` com slice inicializado. Não foi observada chamada a `around_pos` nesse caminho. |
| [0398](https://rustsec.org/advisories/RUSTSEC-2026-0398.html) | Descompressão seekable com offset fora do limite | Não foi observado uso da API seekable no caminho examinado. |
| [0399](https://rustsec.org/advisories/RUSTSEC-2026-0399.html) | Inicialização com dicionário preparado de vida curta | O caminho usa decoder novo e compressor sem dicionário fornecido. |
| [0400](https://rustsec.org/advisories/RUSTSEC-2026-0400.html) | Chamada única em contexto com stream aberto | Não foi observada alternância entre essas operações no mesmo contexto. |
| [0401](https://rustsec.org/advisories/RUSTSEC-2026-0401.html) | Soma de tamanhos de amostras no treinamento | Não foi observado treinamento de dicionário no caminho examinado. `zdict_builder` faz parte dos defaults. |
| [0402](https://rustsec.org/advisories/RUSTSEC-2026-0402.html) | `CCtx::try_clone` com múltiplas threads | Não foi observado clone de contexto ou configuração de workers nesse caminho. |
| [0403](https://rustsec.org/advisories/RUSTSEC-2026-0403.html) | Erro em frame legado durante `decompress_stream` | A API FFI é alcançada e `legacy` é default. O destino observado é slice inicializado e o erro interrompe o uso do status. O aviso demonstra exposição pelo writer com `Vec`. A exposição neste caminho segue sem teste dinâmico. |
| [0404](https://rustsec.org/advisories/RUSTSEC-2026-0404.html) | `DCtx::try_clone` | O decoder observado é criado com `new`. Não foi observado clone do contexto. |
| [0405](https://rustsec.org/advisories/RUSTSEC-2026-0405.html) | Offset de entrada inválido em compressão seekable | Não foi observado uso de `SeekableCStream`. |
| [0406](https://rustsec.org/advisories/RUSTSEC-2026-0406.html) | Alteração de contexto multithread com frame inacabado | `load_dictionary` e `set_parameter` são alcançáveis na criação do compressor. Não foram observados workers ou reconfiguração de frame em andamento. |

Os defaults de `zstd` incluem `legacy`, `arrays` e `zdict_builder`. A busca nos manifests e fontes Rust do pin não encontrou habilitação explícita de `experimental`, `seekable` ou `zstdmt`. A unificação de features e a configuração de um build real precisam ser conferidas no laboratório. A busca cobre os caminhos examinados e não exclui usos indiretos em outras dependências.

## Verificação pendente

Após definir e aprovar o laboratório P35, registrar features efetivas e testar entradas sintéticas válidas, truncadas, corrompidas e legadas nos dois caminhos. Verificar limites de saída, ausência de emissão após erro e tratamento de bytes extras. Comparar o resultado com uma versão corrigida compatível e investigar a exposição de memória com instrumentação apropriada ao código nativo.

O RustSec indica correção na linha 7 a partir de `7.4.0`. Avaliar a resolução e a compatibilidade antes de alterar qualquer pin. A00 permanece pendente de revisão humana e sem seleção de candidato.
