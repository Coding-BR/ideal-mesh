# A00 P9 — arquivos de licença na lista dos pacotes Cargo

Data: 11/12/2026
Estado: lista de conteúdo de sete crates selecionados em cinco candidatos conferida; distribuição final e gate A00 pendentes.

## Método

Nos checkouts e commits exatos da P0 ou P10, consultei os arquivos que Cargo seleciona com `cargo package --list --no-verify --offline --locked`. A ajuda local do Cargo descreve `--list` como listagem sem criar o tarball e `--no-verify` como opção que não verifica o pacote por build. Os sete comandos terminaram com código zero. Nenhum tarball, build ou teste foi executado.

## Resultado

| Candidato e crate | Commit fixado | Declaração Cargo P4 | Nomes de licença/aviso incluídos na lista |
|---|---|---|---|
| FIPS `fips-mesh 0.5.3` | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | `MIT`; sem `license-file` | `LICENSE`; `packaging/debian/copyright` |
| Freenet `freenet 0.2.176` | `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` | `license-file = "LICENSE.md"` | `LICENSE.md` |
| rust-libp2p `libp2p 0.57.1` | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | `MIT`; sem `license-file` | Nenhum nome correspondente encontrado |
| Iroh `iroh 1.6.0` | `9432590936f1bb9b7ad6d3933d5584c0da1478fd` | `MIT OR Apache-2.0`; sem `license-file` | `LICENSE-BSD3`; `LICENSE-MIT` e `LICENSE-APACHE` da raiz não aparecem |
| Iroh `iroh-relay 1.6.0` | `9432590936f1bb9b7ad6d3933d5584c0da1478fd` | `MIT OR Apache-2.0`; sem `license-file` | `LICENSE-BSD3`; `LICENSE-MIT` e `LICENSE-APACHE` da raiz não aparecem |
| Veilid `veilid-core 0.5.8` | `759da70be95497cfaa2e0bb8c122b16c8cac449e` | `MPL-2.0`; sem `license-file` | `LICENSE.md` |
| Veilid `veilid-server 0.5.8` | `759da70be95497cfaa2e0bb8c122b16c8cac449e` | `MPL-2.0`; sem `license-file` | `LICENSE.md` |

O repositório rust-libp2p tem um arquivo `LICENSE` na raiz, registrado em P8, mas ele não aparece na lista do crate `libp2p`; o metadata declara `MIT`. Em Iroh, os arquivos de licença MIT/Apache da raiz também não aparecem nas listas dos crates `iroh` e `iroh-relay`, enquanto ambos incluem `LICENSE-BSD3`. Esse arquivo [identifica partes derivadas de Tailscale e aponta `./src/socket**`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/LICENSE-BSD3) sob BSD 3-Clause; não fiz a reconciliação dos headers com todos os arquivos distribuídos. Veilid inclui `LICENSE.md` nas listas de `veilid-core` e `veilid-server`. As observações descrevem apenas os arquivos selecionados; não concluem que uma declaração seja inválida nem avaliam requisitos legais.

## Limites

A consulta cobre somente sete crates de cinco candidatos, não todos os membros dos workspaces, crates transitivos, instaladores, imagens, binários ou outros formatos de distribuição do Ideal Mesh. A lista de arquivos não valida conteúdo, titularidade, notices, headers ou compatibilidade. Os perfis P5 continuam referências comparativas; nenhum candidato foi selecionado e a licença do próprio Ideal Mesh permanece indefinida.

Nenhum código ou dependência foi importado/atualizado no Ideal Mesh. A matriz continua N/D e o gate A00 permanece pendente; isto não é parecer jurídico.
