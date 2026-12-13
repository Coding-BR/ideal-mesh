# A00 P241 — caminho de publicação e arquivos extras de `tracing@0.1.44`

Data: 13/12/2026. Estado: evidência independente reforça que `test-macros/` era conteúdo temporário no checkout de publicação; não há confirmação de mantenedor nem log do upload. Gate A00 permanece PENDENTE.

## Objetivo e escopo

Fortalecer ou refutar a hipótese P236 sobre os 49 arquivos `test-macros/` presentes no `.crate` oficial de `tracing@0.1.44`, ausentes do archive recriado do commit informado por `.cargo_vcs_info.json`. A verificação consultou o crates.io, o histórico/PR de preparação da versão, os workflows versionados nesse commit e o issue upstream citado em P236.

Nenhum código ou workflow foi executado. Os CSVs, o checksum e o resultado da comparação P235/P236 não foram regenerados.

## Evidências

| Fato | Evidência |
| --- | --- |
| Commit pinado de preparação | `2d55f6faf9be83e7e4634129fb96813241aac2b8`, “chore: prepare tracing 0.1.44”, commitado em `2025-12-18 14:23:47 UTC` ([commit](https://github.com/tokio-rs/tracing/commit/2d55f6faf9be83e7e4634129fb96813241aac2b8), [PR #3439](https://github.com/tokio-rs/tracing/pull/3439)). |
| Upload registry | `tracing@0.1.44` foi registrado em `2025-12-18 14:26:12.360139 UTC`; checksum oficial `63e71662fa4b2a2c3a26f570f037eb95bb1f85397f3cd8076caed2f026a6d100`, igual ao archive P235 ([API crates.io](https://crates.io/api/v1/crates/tracing/0.1.44)). O registro ocorreu 2 min 25 s depois do commit pinado. |
| Diferença de conteúdo | P235 compara 41 arquivos comuns byte a byte; os 49 extras do `.crate` são 48 fontes `.rs` e `bin/macro-results.sh` em `test-macros/`, total de 9.315.879 bytes. O archive recriado do commit pinado não tem arquivos adicionais em sentido inverso. |
| Relato independente | O issue [tokio-rs/tracing #3455](https://github.com/tokio-rs/tracing/issues/3455) foi aberto em `2026-01-09 19:05:40 UTC` — depois do release — e diz que a pasta local `test-macros` continha arquivos temporários de teste que entraram no crate publicado. Na consulta, o issue seguia aberto, sem responsável e com zero comentários. A atividade visível também inclui duas referências automatizadas em commits de outro repositório, não uma resposta do mantenedor. |
| Workflow de release | No commit fixado, [`release.yml`](https://github.com/tokio-rs/tracing/blob/2d55f6faf9be83e7e4634129fb96813241aac2b8/.github/workflows/release.yml) dispara com tags e o único job é “Create GitHub release”, usando `create-gh-release-action`; não há passo `cargo publish`. A [`CI.yml`](https://github.com/tokio-rs/tracing/blob/2d55f6faf9be83e7e4634129fb96813241aac2b8/.github/workflows/CI.yml) e o [`audit.yml`](https://github.com/tokio-rs/tracing/blob/2d55f6faf9be83e7e4634129fb96813241aac2b8/.github/workflows/audit.yml) também não contêm publicação Cargo. |

## Conclusão

O issue corresponde ao mesmo crate, versão e diretório dos 49 membros extras P235, e foi aberto por alguém que observou o archive do registry após o upload. A cronologia commit→upload é compatível com a publicação a partir de um checkout de trabalho. Nos três workflows públicos presentes no commit pinado não há etapa que publique crates.io; o workflow de tag cria apenas o GitHub Release. Em conjunto, isso reforça a hipótese de que os arquivos temporários estavam no checkout utilizado para o upload.

O relato ainda é de terceiro e não recebeu resposta de mantenedor; o issue permanece aberto. A ausência de `cargo publish` nesses workflows não prova que não existia outro serviço ou processo externo. Sem logs do publicador, não é possível provar qual checkout foi empacotado, como `test-macros/` apareceu nele ou quem fez o upload. Por isso, os 49 membros continuam divergência real de conteúdo entre archive e commit pinado; `tracing@0.1.44` não é promovido a equivalente.

## Artefatos e limites

- Dados P235 preservados: checksum oficial, 49 membros e hashes por arquivo não foram alterados.
- Fontes: [issue #3455](https://github.com/tokio-rs/tracing/issues/3455), [PR de preparação #3439](https://github.com/tokio-rs/tracing/pull/3439), [release 0.1.44](https://github.com/tokio-rs/tracing/releases/tag/tracing-0.1.44), workflows no commit e [API do crates.io](https://crates.io/api/v1/crates/tracing/0.1.44).
- Verificação estática e leitura de metadados apenas; nenhum build, teste ou código de candidato foi executado.
- Sem mudança de dependência, snapshot, ADR ou arquitetura. Gate A00 permanece PENDENTE.
