# A00 P240 — manifests `no_std` e publicação Cargo

Data: 13/12/2026. Estado: as três diferenças de metadata do P233 têm uma explicação upstream fortemente corroborada; a execução exata do publicador não foi observada. Gate A00 permanece PENDENTE.

## Objetivo e escopo

Determinar por que `Cargo.toml.orig` de `form_urlencoded@1.2.2`, `idna@1.1.0` e `percent-encoding@2.3.2` difere do manifest no source fixado pelo P233. A análise cruza os archives verificados, os commits públicos do `servo/rust-url` e a sequência de publicação no crates.io. Também foi inspecionado `data-url@0.3.2`, quarto crate afetado pela mesma correção upstream, fora do conjunto comparado por P233.

Nenhum código de candidato, script de build ou comando Cargo foi executado. O archive adicional de `data-url` foi baixado temporariamente, conferido por SHA-256 e inspecionado como tar; o arquivo temporário foi removido.

## Evidências

O commit de release [91377f4](https://github.com/servo/rust-url/commit/91377f48bf35011d042aa5abef9e7f2a0a625aaa) fixa as versões 1.2.2, 1.1.0, 2.3.2 e 0.3.2 com metadata `no_std` nos quatro manifests. Os três registros P233 apontam a esse mesmo SHA; cada `.crate` tem `archive_vcs_dirty=true`, e a única diferença de bytes comum registrada é `Cargo.toml.orig`.

| Crate | Versão | Registrado no crates.io (UTC) | SHA-256 oficial do archive | No escopo P233 |
| --- | --- | --- | --- | --- |
| `data-url` | `0.3.2` | `2025-08-21 08:45:42` | `be1e0bca6c3637f992fc1cc7cbc52a78c1ef6db076dbf1059c4323d6a2048376` | Não |
| `percent-encoding` | `2.3.2` | `2025-08-21 08:46:50` | `9b4f627cb1b25917193a259e49bdad08f671f8d9708acfd5fe0a8c1455d87220` | Sim |
| `form_urlencoded` | `1.2.2` | `2025-08-21 08:47:43` | `cb4cb245038516f5f85277875cdaa4f7d2c9a0fa0468de06ed190163b1581fcf` | Sim |
| `idna` | `1.1.0` | `2025-08-21 08:48:20` | `3b0875f23caa03898994f6ddc501886a45c7d3d62d04d2d90788d47be1b1e4de` | Sim |

As versões e checksums estão registrados nas [APIs oficiais do crates.io](https://crates.io/api/v1/crates/data-url/0.3.2), [percent-encoding](https://crates.io/api/v1/crates/percent-encoding/2.3.2), [form_urlencoded](https://crates.io/api/v1/crates/form_urlencoded/1.2.2) e [idna](https://crates.io/api/v1/crates/idna/1.1.0). Para o quarto archive, o SHA obtido foi igual ao checksum oficial; seu `.cargo_vcs_info.json` aponta ao SHA `91377f48...` com `dirty=true`, e seu `Cargo.toml.orig` contém `categories = ["no-std"]`.

O PR upstream [#1064](https://github.com/servo/rust-url/pull/1064) foi aberto em 21/08/2025 às 08:50:41 UTC, depois do registro das quatro versões. O comentário do autor diz: “Otherwise cargo publish complains the category isn't allowed.” O commit de correção [aae60cf](https://github.com/servo/rust-url/commit/aae60cff2b6fec6fcf57d08447c53f291c6b51f1) troca `no_std` por `no-std` nos mesmos quatro arquivos: `categories` em `data-url`, `form_urlencoded` e `percent_encoding`; `keywords` em `idna`. O PR foi integrado em `main` mais tarde naquele dia.

## Conclusão

A correspondência de arquivos, campos e ordem temporal sustenta fortemente que os manifests dos quatro crates foram ajustados temporariamente para usar o slug permitido `no-std` antes da publicação, enquanto o commit upstream ainda continha `no_std`; a correção foi então registrada no PR #1064. Isso explica precisamente as três diferenças de `Cargo.toml.orig` do P233. O quarto archive inspecionado confirma o mesmo padrão e amplia a evidência além dos três candidatos daquele relatório.

O status comparativo P233 permanece `source-content-or-membership-differs`: os bytes publicados continuam diferentes do source pinado e seus hashes não foram reescritos. A hipótese da edição pré-publicação não prova qual pessoa ou automação alterou o checkout, nem a sequência exata de comandos. `dirty=true` e o comentário do PR corroboram a explicação, mas não são log do publicador.

## Artefatos e limites

- Os CSVs, JSON e hashes publicados por P233/P235 foram preservados; nenhum artefato de comparação foi regenerado.
- Sources: commit de release [91377f4](https://github.com/servo/rust-url/commit/91377f48bf35011d042aa5abef9e7f2a0a625aaa), [PR #1064](https://github.com/servo/rust-url/pull/1064) e commit de correção [aae60cf](https://github.com/servo/rust-url/commit/aae60cff2b6fec6fcf57d08447c53f291c6b51f1).
- Verificações desta etapa: leitura dos CSVs P233; consulta aos metadados do crates.io/GitHub; checksum e inspeção do archive `data-url@0.3.2`. Nenhum teste, build ou código dos candidatos foi executado.
- Não houve mudança de dependência, snapshot, ADR ou protocolo. **Sem mudança de arquitetura**; Gate A00 permanece PENDENTE.
