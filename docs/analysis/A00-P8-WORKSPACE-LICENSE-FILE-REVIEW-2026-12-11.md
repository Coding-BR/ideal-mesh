# A00 P8 — checagem nominal dos arquivos dos workspaces

Data: 11/12/2026
Estado: 88 membros locais mapeados às fontes nos commits fixados; conteúdo e empacotamento ainda não revisados.

## Escopo e método

Usei os checkouts temporários dos SHAs registrados em P0 e confirmei que o `HEAD` de cada um coincide com o commit auditado. Rodei apenas `cargo metadata --no-deps --offline` para mapear os pacotes às suas `Cargo.toml`; não houve resolução de dependências, build ou execução de script. Para cada membro local, conferi nomes convencionais relacionados a licença/aviso nos arquivos diretamente dentro do diretório do pacote e na raiz do repositório. Quando o metadata trazia `license_file`, resolvi o caminho indicado a partir do diretório do manifest e verifiquei se o arquivo existia. Não fiz busca recursiva nem li os textos.

| Workspace no P4 | Commit fixado | Membros mapeados | Arquivos de nome correspondente na raiz do repositório | Pacotes com arquivo correspondente na própria pasta | `license-file` declarado / destino existente |
|---|---|---:|---|---:|---:|
| FIPS v0.5.3 | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | 1 | `LICENSE` | 1 | 0 / 0 |
| Freenet core v0.2.176 | `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` | 19 | `LICENSE.md` | 2 | 3 / 3 |
| rust-libp2p v0.57.1 | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | 68 | `LICENSE` | 0 | 0 / 0 |
| **Total** | — | **88** | — | **3** | **3 / 3** |

Os três campos `license-file` do Freenet apontam para arquivos existentes nos checkouts. No caso do pacote `freenet-website-contract`, o caminho declarado `../../LICENSE.md` alcança o arquivo da raiz; em `freenet` e `fdev`, há `LICENSE.md` nas respectivas pastas dos pacotes. O CSV [P8](A00-P8-WORKSPACE-LICENSE-FILES-2026-12-11.csv) registra nome/versão, caminho do manifest, nomes encontrados na raiz e na pasta do pacote, valor declarado e existência do destino.

## Limites e interpretação

A presença de `LICENSE` ou `LICENSE.md` na raiz do repositório não prova que o arquivo entra no pacote publicado de cada membro. Também não determinei se `include`/`exclude`, o fluxo de publicação ou regras de empacotamento selecionam esses arquivos. Para rust-libp2p, o arquivo compartilhado existe na raiz, embora nenhum dos 68 diretórios de pacote tenha um nome correspondente próprio; isso não é conclusão de ausência de licença. Em Freenet, os 11 membros sem `license`/`license-file` no P4 continuam sem declaração de metadata, mesmo com `LICENSE.md` na raiz do checkout.

Esta checagem não confirma conteúdo, completude, titularidade, avisos, headers, assets ou compatibilidade. A licença do Ideal Mesh continua indefinida e a distribuição pretendida não foi escolhida. Nenhuma nota foi atribuída, nenhum candidato foi aprovado e o gate A00 continua pendente; isto não é parecer jurídico.

Nenhum código ou dependência foi importado/atualizado no Ideal Mesh. Nenhum build, teste ou executável upstream foi rodado.
