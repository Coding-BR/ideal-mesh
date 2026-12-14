# A00 P348 — rebaseline das diferenças de archives nativos Freenet

Data: 14/12/2026. **Síntese documental de P233/P234/P235/P242; nenhum build script, artefato de candidato ou teste foi executado nesta revisão.**

## Objetivo e escopo

Reconciliar os quatro status `source-content-or-membership-differs` de crates com build scripts no perfil Freenet Linux `.177` citados em P347, incorporando os acompanhamentos posteriores de submódulos e members archive-only. O escopo é `lzma-sys@0.1.20`, `ring@0.17.14`, `tikv-jemalloc-sys@0.6.1+5.3.0-1-ge13ca993e8ccb9ba9847cc330696e02839f328f7` e `zstd-sys@2.0.16+zstd.1.5.7`. Os resultados dos scripts permanecem como P347: todos os quatro `build.rs` coincidem com seus pins.

## Status reavaliado

| Crate | Status agregado original P233 | Evidência de acompanhamento | Estado para o perfil Freenet |
| --- | --- | --- | --- |
| `lzma-sys@0.1.20` | 6 arquivos comuns iguais; 407 apenas no `.crate`, ligados a fonte XZ vendorizada | P234 carregou o submódulo XZ pinado e reproduziu o archive byte a byte | Reconciliação de membros resolvida por P234 |
| `tikv-jemalloc-sys@0.6.1+5.3.0-1-ge13ca993e8ccb9ba9847cc330696e02839f328f7` | 13 arquivos comuns iguais; 466 apenas no `.crate`, ligados a jemalloc vendorizado | P234 carregou o submódulo jemalloc fixado e reproduziu o archive byte a byte | Reconciliação de membros resolvida por P234 |
| `zstd-sys@2.0.16+zstd.1.5.7` | 24 arquivos comuns iguais; 95 apenas no `.crate`, ligados à fonte Zstd | P234 carregou o submódulo Zstd pinado e reproduziu o archive byte a byte | Reconciliação de membros resolvida por P234 |
| `ring@0.17.14` | 282 arquivos comuns iguais; 106 apenas no `.crate`; nenhum arquivo do archive recriado a mais | P235 identifica os 106 membros em `pregenerated/`: 69 `.S`, 17 `.asm`, 17 `.o`, dois `.h` e um `.inc`. P242 encontra o caminho condicional `RING_PREGENERATE_ASM=1` no `build.rs`, o glob `pregenerated/*` no manifest e intervalo de 54,889 s entre o commit e a publicação. | Membros continuam sem reprodução a partir do commit limpo; a geração local/manual é hipótese forte, sem recibo que prove como os bytes publicados foram obtidos |

P233 contou a diferença por comparar o `.crate` a um archive regenerado sem submódulos. P234 confirma que a fonte vendorizada dos três primeiros crates está em submódulos Git fixados; seus archives foram reproduzidos quando esses gitlinks foram carregados. Não se deve continuar descrevendo essas três diferenças como pendências atuais de source/member equivalence.

Para `ring`, os 282 arquivos comuns permaneceram idênticos e os 106 itens adicionais continuam no archive publicado. O caminho de geração visível no `build.rs` e o curto intervalo até a publicação dão suporte à hipótese de que foram preparados antes do empacotamento. Os workflows públicos consultados em P242 não registram `RING_PREGENERATE_ASM=1`, publicação nem um recibo do operador. Portanto, P242 não converte a hipótese em origem comprovada e P235 mantém a não equivalência do conjunto de membros.

## Consequência para P35

No perfil Cargo P217, o input efetivo de `ring` é o `.crate` registrado no lockfile; seu SHA-256 publicado/verificado por P219 é `a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7`. A bancada deve guardar esse archive e os hashes dos membros efetivamente usados. P29/P242 observam que o pacote de registry inclui assembly pré-gerado para Linux x86_64 e evita Perl/NASM nesse caminho; isso não autentica como os `.S`/`.asm`/`.o` adicionais foram preparados.

O recibo P35 deve distinguir dois critérios: compilar com o archive Cargo exato (fixado pelo checksum) e reproduzir integralmente o pacote a partir do commit limpo. O primeiro tem input identificável por hash; o segundo segue sem prova para `ring` até existir uma geração isolada reproduzível ou um recibo público confiável para os 106 arquivos. Nenhum build, geração de assembly, script, teste, instalação ou tráfego ocorreu nesta análise. Gate A00 e aceite do laboratório P35 permanecem pendentes.

## Fontes

- [P233 — comparação inicial de conteúdo](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md).
- [P234 — submódulos Cargo](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md).
- [P235 — membros residuais](A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md).
- [P242 — publicação e `pregenerated/` de ring](A00-P242-RING-0.17.14-PUBLICATION-PATH-2026-12-13.md).
- [P347 — crosswalk dos build scripts Freenet](A00-P347-FREENET-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md).
