# A00 P260 — recheck público de proveniência de `ring` e `tracing`

Data: 13/12/2026. Estado: novo pedido público de proveniência para `ring`; nenhum retorno de mantenedor em `tracing`. Os resultados de conteúdo P235 permanecem inalterados. Gate A00 continua PENDENTE.

## Escopo

Revisão pontual das páginas upstream de `ring@0.17.14` e `tracing@0.1.44`, cujas diferenças de membros foram analisadas em P235, P241 e P242. Este recheck não baixa nem recria archives e não altera os CSVs, checksums ou hashes históricos.

## Recheck das fontes públicas

| Pacote | Observação em 13/12/2026 | Limite da evidência |
| --- | --- | --- |
| `ring@0.17.14` | Na [Discussion #2460](https://github.com/briansmith/ring/discussions/2460), um comentário de 27/11/2026 pede registros de proveniência do release: logs de build/publicação, identificação da imagem Windows e do commit da toolchain, versões e hashes das ferramentas Rust/Cargo, MinGW, Clang, NASM e Perl (ou manifesto assinado), mapeamento dos 17 objetos `.o` para fontes assembly/geradores/opções, e manifesto assinado do artefato, se houver. A página mostra zero respostas a esse comentário. | É um pedido de documentação, não resposta do mantenedor. Não prova se esses registros existem, se foram preservados ou se `RING_PREGENERATE_ASM=1` foi usado para o crate publicado. |
| `tracing@0.1.44` | O [issue #3455](https://github.com/tokio-rs/tracing/issues/3455) continua aberto, sem responsável ou resposta humana. A atividade visível contém duas referências automatizadas a commits. O relato original atribui os arquivos extras `test-macros/` a arquivos temporários locais que entraram no crate. | O relato continua sem confirmação de mantenedor e sem logs do publicador; a ausência de resposta não confirma nem refuta como o upload foi feito. |

## Relação com os resultados preservados

P235 continua registrando 282/282 arquivos comuns byte a byte iguais para `ring`, com 106 arquivos `pregenerated/` somente no archive oficial. Para `tracing`, 41/41 arquivos comuns coincidem e 49 membros `test-macros/` existem somente no archive. Os checksums e hashes por arquivo permanecem os mesmos.

P241 e P242 já mostram cronologia, workflows públicos e mecanismos compatíveis com as hipóteses de conteúdo extra. O comentário novo de `ring` confirma que a proveniência do release está sendo solicitada publicamente, mas não acrescenta evidência sobre o processo real. A situação de `tracing` não teve mudança material desde P241.

## Conclusão e limites

Este recheck não altera a classificação: os arquivos extras continuam sendo diferenças de membership entre os archives do registry e os commits pinados; nenhum dos dois crates é promovido a archive integralmente reproduzido. O pedido de registros para `ring` não permite inferir que os registros existam ou estejam ausentes. Para `tracing`, segue faltando resposta de mantenedor ou registro do upload que confirme a causa relatada.

Consulta estática às páginas públicas. Nenhum build, teste, comando Cargo, script ou código de candidato foi executado. Nenhuma dependência, nota, seleção ou decisão de arquitetura foi alterada. Gate A00 permanece PENDENTE.
