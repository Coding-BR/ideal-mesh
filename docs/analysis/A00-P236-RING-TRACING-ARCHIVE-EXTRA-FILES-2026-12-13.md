# A00 P236 — origem provável dos arquivos extras de `ring` e `tracing`

Data: 13/12/2026. Estado: origem dos membros extras parcialmente esclarecida; os dois archives ainda não são reproduzidos integralmente do source fixado; Gate A00 permanece PENDENTE.

## Objetivo e escopo

Investigar os 155 membros presentes nos `.crate` de `ring@0.17.14` e `tracing@0.1.44`, mas ausentes dos archives que P235 recriou a partir dos commits pinados. O trabalho foi leitura estática dos metadados P235, source oficial pinado e documentação pública. Nenhum build script, ferramenta de geração, teste ou código dos candidatos foi executado.

## `ring@0.17.14`

P235 encontrou 106 arquivos `pregenerated/` somente no `.crate`, total de 3.816.220 bytes: 69 `.S`, 17 `.asm`, 17 `.o`, dois `.h` e um `.inc`. O archive declara o commit `2723abbca9e83347d82b056d5b239c6604f786df` e `dirty=true` em `.cargo_vcs_info.json`.

No mesmo commit, o [`Cargo.toml`](https://github.com/briansmith/ring/blob/2723abbca9e83347d82b056d5b239c6604f786df/Cargo.toml) inclui `pregenerated/*`. O [`build.rs`](https://github.com/briansmith/ring/blob/2723abbca9e83347d82b056d5b239c6604f786df/build.rs#L272-L379) tem o modo explícito `RING_PREGENERATE_ASM=1`; esse caminho cria `pregenerated/`, gera os fontes assembly e, para os alvos NASM, também os arquivos objeto. A descrição do código diz que os objetos são empacotados para usuários não precisarem instalar um assembler.

Isso explica tecnicamente os tipos e a localização dos 106 membros, e o `dirty=true` é compatível com uma árvore preparada antes da publicação. Não prova que esse comando foi o usado na publicação de 0.17.14, quem o executou ou se todos os bytes publicados vieram dessa execução. A própria documentação Cargo define `dirty` como estado do worktree e alerta que `.cargo_vcs_info.json` não verifica proveniência nem garante que o tarball corresponda ao commit ([Cargo Book](https://doc.rust-lang.org/cargo/commands/cargo-package.html#cargo_vcs_infojson-format)). Assim, o source pin sozinho ainda não reproduz os arquivos do registry.

## `tracing@0.1.44`

P235 encontrou 49 arquivos `test-macros/` somente no `.crate`, total de 9.315.879 bytes: 48 fontes `.rs` e `bin/macro-results.sh`. A árvore visível do archive confirma o diretório [`test-macros`](https://docs.rs/crate/tracing/0.1.44/source/test-macros/).

O issue [tokio-rs/tracing #3455](https://github.com/tokio-rs/tracing/issues/3455), aberto em 09/01/2026, relata que uma pasta `test-macros` presente no checkout local de publicação acabou incluída no crate 0.1.44 e que seus arquivos eram temporários de teste. O relato coincide em caminho, versão e ordem de grandeza com os membros P235. Na consulta de 13/12/2026, o issue permanecia aberto, sem responsável e sem comentário/resposta de mantenedor; há duas referências automatizadas em commits de outro repositório. É evidência corroborativa de um possível erro de publicação, não confirmação oficial nem prova independente da identidade do checkout usado. O follow-up [P241](A00-P241-TRACING-0.1.44-PUBLICATION-PATH-2026-12-13.md) acrescenta a cronologia exata e verifica que os workflows públicos fixados não publicam no crates.io; o caminho de upload efetivamente usado continua desconhecido.

O metadata VCS de `tracing` existe, mas não registra `dirty`; sua ausência não demonstra que a árvore de publicação estava limpa. A origem provável desses arquivos não torna o archive reproduzível a partir do commit `2d55f6faf9be83e7e4634129fb96813241aac2b8` nem autentica seu publicador.

## Conclusão e próximo passo

- Os 155 membros estão classificados em P235: geração `pregenerated/` altamente compatível com o fluxo documentado de `ring`; relato upstream que coincide com os extras de `tracing`.
- Nenhum dos dois candidatos muda para `source-matches-byte-for-byte`: persistem, respectivamente, 106 e 49 membros ausentes no archive recriado do commit pinado.
- Para `ring`, confirmar a ordem real de preparação/publicação exige evidência do processo de release daquele artefato. Para `tracing`, P241 fortalece a hipótese da pasta temporária, mas resposta do mantenedor ou log de publicação ainda é necessário para confirmar a origem.
- Os follow-ups [P237](A00-P237-CARGO-REGENERATED-MEMBERS-CLASSIFICATION-2026-12-13.md), [P238](A00-P238-CRATE-PUBLICATION-TIMELINE-2026-12-13.md), [P239](A00-P239-BS58-EMPTY-FILE-PACKAGING-2026-12-13.md) e [P241](A00-P241-TRACING-0.1.44-PUBLICATION-PATH-2026-12-13.md) classificam ou explicam fortemente os 14 membros source-only de P235, sem alterar a comparação de bytes. P240 correlaciona as três diferenças de manifests ao PR #1064. Treze falhas de empacotamento e três commits indisponíveis continuam pendentes.

O próximo passo local de menor risco é classificar os 14 membros source-only usando as regras de empacotamento do Cargo e os manifests fixados, depois continuar as falhas de empacotamento. Nenhuma seleção de dependência foi feita; **sem mudança de arquitetura**, nenhum snapshot/ADR alterado, Gate A00 PENDENTE.

## Evidências locais

- [P235 — relatório](A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md)
- [P235 — CSV por candidato](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.csv)
- [P235 — CSV por arquivo](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-FILES-2026-12-13.csv)
- Arquivo `ring@0.17.14`: 106 membros `archive-only-source-file`, 3.816.220 bytes; `archive_vcs_dirty=true`.
- Arquivo `tracing@0.1.44`: 49 membros `archive-only-source-file`, 9.315.879 bytes; metadata `dirty` não registrado.
