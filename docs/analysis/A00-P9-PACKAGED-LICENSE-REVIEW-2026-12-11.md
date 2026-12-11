# A00 P9 — arquivos de licença na lista dos pacotes Cargo

Data: 11/12/2026
Estado: lista de conteúdo dos três crates principais conferida; distribuição final e gate A00 pendentes.

## Método

Nos checkouts e commits exatos da P0, consultei os arquivos que Cargo seleciona para cada crate com `cargo package --list --no-verify --offline --locked`. A ajuda local do Cargo descreve `--list` como listagem sem criar o tarball e `--no-verify` como opção que não verifica o pacote por build. Os três comandos terminaram com código zero. Nenhum tarball, build ou teste foi executado.

## Resultado

| Candidato e crate | Commit fixado | Declaração Cargo P4 | Nomes de licença/aviso incluídos na lista |
|---|---|---|---|
| FIPS `fips-mesh 0.5.3` | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | `MIT`; sem `license-file` | `LICENSE`; `packaging/debian/copyright` |
| Freenet `freenet 0.2.176` | `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` | `license-file = "LICENSE.md"` | `LICENSE.md` |
| rust-libp2p `libp2p 0.57.1` | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | `MIT`; sem `license-file` | Nenhum nome correspondente encontrado |

O repositório rust-libp2p tem um arquivo `LICENSE` na raiz, registrado em P8, mas ele não aparece na lista do crate `libp2p` selecionado para publicação. O metadata do pacote continua declarando `MIT`; esta observação descreve somente a lista de arquivos do crate. Não conclui que a declaração esteja inválida nem avalia requisitos legais.

## Limites

A consulta cobre somente o crate principal de cada candidato, não todos os crates transitivos, instaladores, imagens, binários ou outros formatos de distribuição do Ideal Mesh. A lista de arquivos não valida conteúdo, titularidade, notices, headers ou compatibilidade. Os perfis P5 continuam referências comparativas; nenhum candidato foi selecionado e a licença do próprio Ideal Mesh permanece indefinida.

Nenhum código ou dependência foi importado/atualizado no Ideal Mesh. A matriz continua N/D e o gate A00 permanece pendente; isto não é parecer jurídico.
