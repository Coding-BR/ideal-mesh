# A00 P258 — comparação de packages selecionados em workspaces

Data: 13/12/2026. Gate A00 permanece PENDENTE.

## Objetivo e escopo

Comparar redb@4.3.0, gimli@0.33.0 e object@0.39.1, cujos comandos P233 falharam ao selecionar membros default auxiliares. P244 apontou erros de dependência path sem versão nesses helpers. P258 seleciona explicitamente cada pacote e compara a lista de files e o source do archive oficial com o commit VCS declarado, sem produzir archive ou executar código.

Os checksums SHA-256 dos archives coincidem com P219/P231. Os campos .cargo_vcs_info.json contêm os commits pinados e path_in_vcs vazio. Usei cargo package --list --no-verify --offline --manifest-path Cargo.toml --package <crate>. Para object, a primeira listagem offline apontou rustc-std-workspace-alloc ausente no índice local; após atualizar o índice Cargo, a repetição offline terminou com sucesso. Os três comandos somente listaram files e não compilaram o pacote.

## Resultados

| Crate | Commit VCS | SHA-256 do archive | Archive / lista Cargo | Source blobs iguais |
|---|---|---|---:|---:|
| redb@4.3.0 | [2de02fa48d1b8e265f388ea90151bf86f452e562](https://github.com/cberner/redb/tree/2de02fa48d1b8e265f388ea90151bf86f452e562) | fb338a6c67830a61bed824b78c2bb034ab1ff401a20616bd7957524f4fdc2f22 | 88 / 88 | 85/85 |
| gimli@0.33.0 | [033ef8dd5748236aa5bcecc868207a40e4e3f597](https://github.com/gimli-rs/gimli/tree/033ef8dd5748236aa5bcecc868207a40e4e3f597) | 0bf7f043f89559805f8c7cacc432749b2fa0d0a0a9ee46ce47164ed5ba7f126c | 56 / 56 | 53/53 |
| object@0.39.1 | [e5ffee99b041b9fe12b9b203da587fccecdd72a1](https://github.com/gimli-rs/object/tree/e5ffee99b041b9fe12b9b203da587fccecdd72a1) | 2e5a6c098c7a3b6547378093f5cc30bc54fd361ce711e05293a5cc589562739b | 110 / 110 | 107/107 |

Para os três crates, todos os source blobs comparados coincidem com o commit e não há arquivo source-only ou archive-only. Cargo.toml.orig também coincide com o manifest raiz. O Cargo.lock foi registrado separadamente: nos archives redb e gimli, esse arquivo não existe no pin; em object, ele existe nos dois lados, mas os OIDs diferem (archive 1c24e41a5176b60e1da955353b56e17108d8cb5d; commit f0e9ff6eb9f834a27d8b1cc106f706b5afe811fe). .cargo_vcs_info.json e Cargo.toml normalizado são artifacts gerados por Cargo. O CSV conserva os OIDs dos 245 source blobs e a comparação separada de cada Cargo.lock: [CSV P258](sbom/A00-P258-WORKSPACE-DEFAULT-PACKAGE-SOURCE-COMPARISON-2026-12-13.csv).

## Efeito sobre P244/P233

A seleção explícita de pacote resolve a lacuna de membership de P244 no nível de listagem: os três conjuntos de paths de Cargo correspondem exatamente aos archives e os source files correspondem aos commits pinados. Isso confirma que os diagnósticos originais P233 avaliavam membros auxiliares default antes de completar a tarefa para o pacote-alvo.

P258 não executa o comando de geração do archive nem declara os .crate reproduzidos. As mensagens, hashes e CSVs históricos P233/P244 permanecem intactos; não há nota, seleção, dependência, arquitetura ou snapshot alterado. Nenhum teste, build, script ou código de candidato foi executado.
